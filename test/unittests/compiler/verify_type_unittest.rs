// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/verify-type-unittest.cc

use crate::lib::algorithm::CallWithContext;
use crate::lib::functional::{__policy_storage, function, function_4};
use crate::lib::memory::{UniquePtrVerifyTypeTestTestVerifyTypeTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::type_traits::CallWithArgs;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::compiler::js_operator::call_runtime_parameters_of;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver, NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_function_id;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTestTestVerifyTypeTest {
    pub base: TestWithNativeContextAndZone,
}

impl VerifyTypeTestTestVerifyTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let source: *const i8 = c"function test(b) {\n  let x = -8;\n  if(b) x = 42;\n  return %ObserveNode(%VerifyType(x));\n}\n\n%PrepareFunctionForOptimization(test);\ntest(false); test(true);\n%OptimizeFunctionOnNextCall(test);\ntest(false);\n".as_ptr();
        let mut js_intrinsic_lowering_happened = false;
        let mut simplified_lowering_happened = false;
        rt::local!(observer, ModificationObserver);
        {
            rt::temp!(t, function<*const __policy_storage, *const Node>);
            rt::temp!(t_2, function_4<*const Node, *const ObservableNodeState, i32>);
            function::<*const __policy_storage, *const Node>::construct::<
                VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2,
            >(t.p(), VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2 { _empty: 0 });
            ModificationObserver::construct(observer, t.live(), {
                function_4::<*const Node, *const ObservableNodeState, i32>::construct::<
                    VerifyTypeTestTestVerifyTypeTestTestBodyClosure,
                >(
                    t_2.p(),
                    VerifyTypeTestTestVerifyTypeTestTestBodyClosure {
                        js_intrinsic_lowering_happened: &raw mut js_intrinsic_lowering_happened,
                        this_: this,
                        simplified_lowering_happened: &raw mut simplified_lowering_happened,
                    },
                );
                t_2.live()
            });
        }
        let _observer = rt::guard(observer);
        let _scope = rt::scoped(ObserveNodeScope::new(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            observer as *mut NodeObserver,
        ));
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, source);
        check!(js_intrinsic_lowering_happened, c"js_intrinsic_lowering_happened");
        check!(simplified_lowering_happened, c"simplified_lowering_happened");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"VerifyTypeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TestVerifyType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/verify-type-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                17,
            ))
            .0,
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/verify-type-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/verify-type-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrVerifyTypeTestTestVerifyTypeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<VerifyTypeTestTestVerifyTypeTest>,
                    UniquePtrVerifyTypeTestTestVerifyTypeTest,
                >(
                    TestFactoryImpl::<VerifyTypeTestTestVerifyTypeTest>::new_verify_type_test_test_verify_type_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value(Node::opcode(node), IrOpcodeValue::JSCallRuntime);
        rt::check!(_cmp, v8_fatal, c"node->opcode() == IrOpcode::kJSCallRuntime");
        let _cmp = cmp_eq_impl_function_id((*call_runtime_parameters_of(Node::op(node))).id(), FunctionId::VerifyType);
        rt::check!(_cmp, v8_fatal, c"CallRuntimeParametersOf(node->op()).id() == Runtime::kVerifyType");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTestTestVerifyTypeTestTestBodyClosure {
    /// CallRuntime is lowered to verify_type in JSIntrinsicLowering.
    pub js_intrinsic_lowering_happened: *mut bool,
    pub this_: *mut VerifyTypeTestTestVerifyTypeTest,
    pub simplified_lowering_happened: *mut bool,
}

impl VerifyTypeTestTestVerifyTypeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        if ObservableNodeState::opcode(old_state) as i32 == IrOpcodeValue::JSCallRuntime as i32
            && matches!(Node::opcode(node), IrOpcodeValue::VerifyType)
        {
            // CallRuntime is lowered to verify_type in JSIntrinsicLowering.
            *(*this).js_intrinsic_lowering_happened = true;
            NodeObserverObservation::Continue
        } else if ObservableNodeState::opcode(old_state) as i32 == IrOpcodeValue::VerifyType as i32
            && matches!(Node::opcode(node), IrOpcodeValue::AssertType)
        {
            // verify_type is lowered to assert_type in SimplifiedLowering.
            // assert_type asserts for the type of its value input.
            let asserted_type = *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(Node::op(node));
            check!(
                Type::equals(
                    &raw const asserted_type,
                    Type::range_f64(
                        -8.0,
                        42.0,
                        TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone)
                    )
                ),
                c"asserted_type.Equals(Type::Range(-8, 42, zone()))"
            );
            *(*this).simplified_lowering_happened = true;
            NodeObserverObservation::Stop
        } else if ObservableNodeState::opcode(old_state) as i32 == Node::opcode(node) as i32 {
            NodeObserverObservation::Continue
        } else {
            // Every other lowering would be wrong, so fail the test.
            unreachable!()
        }
    }
}

impl VerifyTypeTestTestVerifyTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(VERIFY_TYPE_TEST_TEST_VERIFY_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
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
    type_info: std::ptr::null(),
    slots: VerifyTypeTestTestVerifyTypeTestVtable {
        destroy: VerifyTypeTestTestVerifyTypeTest::destroy,
        delete: |p0| unsafe {
            VerifyTypeTestTestVerifyTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VerifyTypeTestTestVerifyTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(VerifyTypeTestTestVerifyTypeTestTestBodyClosure_2 as CallWithArgs<*const Node, ()>: call(this: *const Self, node: *const Node) = Self::call);
rt::forward!(VerifyTypeTestTestVerifyTypeTestTestBodyClosure as CallWithContext<*const Node, *const ObservableNodeState, NodeObserverObservation>: call(this: *const Self, node: *const Node, old_state: *const ObservableNodeState) -> NodeObserverObservation = Self::call);
