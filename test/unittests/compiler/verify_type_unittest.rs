// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/verify-type-unittest.cc

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_4};
use crate::lib::memory::{UniquePtrVerifyTypeTestTestVerifyTypeTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::compiler::js_operator::call_runtime_parameters_of;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use crate::src::compiler::turbofan_types::Type;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTestTestVerifyTypeTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(VerifyTypeTestTestVerifyTypeTest, base: TestWithNativeContextAndZone);

impl VerifyTypeTestTestVerifyTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let source = c"function test(b) {\n  let x = -8;\n  if(b) x = 42;\n  return %ObserveNode(%VerifyType(x));\n}\n\n%PrepareFunctionForOptimization(test);\ntest(false); test(true);\n%OptimizeFunctionOnNextCall(test);\ntest(false);\n".p();
        let mut js_intrinsic_lowering_happened = false;
        let mut simplified_lowering_happened = false;
        rt::object!(
            observer = ModificationObserver::construct(
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *const Node>>(rt::function!(
                        |node: Ptr<Node>| {
                            let _cmp = matches!(node.opcode(), IrOpcodeValue::JSCallRuntime);
                            rt::check!(_cmp, v8_fatal, c"node->opcode() == IrOpcode::kJSCallRuntime");
                            let _cmp = matches!(call_runtime_parameters_of(node.op()).id(), FunctionId::VerifyType);
                            rt::check!(
                                _cmp,
                                v8_fatal,
                                c"CallRuntimeParametersOf(node->op()).id() == Runtime::kVerifyType"
                            );
                        }
                    ))
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped::<function_4<*const Node, *const ObservableNodeState, i32>>(rt::function!({
                        let js_intrinsic_lowering_happened = js_intrinsic_lowering_happened.p();
                        let simplified_lowering_happened = simplified_lowering_happened.p();
                        move |node: Ptr<Node>, old_state: Ptr<ObservableNodeState>| {
                            if old_state.opcode() as i32 == IrOpcodeValue::JSCallRuntime as i32
                                && matches!(node.opcode(), IrOpcodeValue::VerifyType)
                            {
                                // CallRuntime is lowered to verify_type in JSIntrinsicLowering.
                                *js_intrinsic_lowering_happened.m() = true;
                                NodeObserverObservation::Continue
                            } else if old_state.opcode() as i32 == IrOpcodeValue::VerifyType as i32
                                && matches!(node.opcode(), IrOpcodeValue::AssertType)
                            {
                                // verify_type is lowered to assert_type in SimplifiedLowering.
                                // assert_type asserts for the type of its value input.
                                let asserted_type = *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(node.op());
                                check!(
                                    asserted_type.equals(Type::range_f64(-8.0, 42.0, self.zone())),
                                    c"asserted_type.Equals(Type::Range(-8, 42, zone()))"
                                );
                                *simplified_lowering_happened.m() = true;
                                NodeObserverObservation::Stop
                            } else if old_state.opcode() as i32 == node.opcode() as i32 {
                                NodeObserverObservation::Continue
                            } else {
                                // Every other lowering would be wrong, so fail the test.
                                unreachable!()
                            }
                        }
                    }))
                    .0
                )
            )
        );
        let _scope = rt::scoped(ObserveNodeScope::new(TestWithIsolate::i_isolate(self), observer.cast()));
        TestWithNativeContext::run_js(self, source);
        check!(js_intrinsic_lowering_happened, c"js_intrinsic_lowering_happened");
        check!(simplified_lowering_happened, c"simplified_lowering_happened");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VerifyTypeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestVerifyType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/verify-type-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/verify-type-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/verify-type-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVerifyTypeTestTestVerifyTypeTest>(
                    TestFactoryImpl::<VerifyTypeTestTestVerifyTypeTest>::new_verify_type_test_test_verify_type_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VerifyTypeTestTestVerifyTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VERIFY_TYPE_TEST_TEST_VERIFY_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTestTestVerifyTypeTestVtable {
    pub destroy: unsafe fn(*mut VerifyTypeTestTestVerifyTypeTest),
    pub delete: unsafe fn(*mut VerifyTypeTestTestVerifyTypeTest),
    pub set_up: unsafe fn(*mut VerifyTypeTestTestVerifyTypeTest),
    pub tear_down: unsafe fn(*mut VerifyTypeTestTestVerifyTypeTest),
    pub test_body: unsafe fn(*mut VerifyTypeTestTestVerifyTypeTest),
    pub setup: unsafe fn(*mut VerifyTypeTestTestVerifyTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VERIFY_TYPE_TEST_TEST_VERIFY_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<VerifyTypeTestTestVerifyTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VerifyTypeTestTestVerifyTypeTestVtable {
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
