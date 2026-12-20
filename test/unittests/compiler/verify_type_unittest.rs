// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/verify-type-unittest.cc

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_83bf0, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_95a4};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_100d3, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::compiler::js_operator::CallRuntimeParametersOf;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{
    NodeObserver, NodeObserver_Observation, ObservableNodeState, node_observer_observation,
};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::turbofan_types::Type;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::objects::Object;
use crate::src::runtime::runtime::Runtime;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContextAndZone;
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
    WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTest_TestVerifyType_Test {
    pub base: WithZoneMixin<TestWithNativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTest_TestVerifyType_Test_vtable {
    pub destroy: unsafe fn(*mut VerifyTypeTest_TestVerifyType_Test),
    pub delete: unsafe fn(*mut VerifyTypeTest_TestVerifyType_Test),
    pub SetUp: unsafe fn(*mut VerifyTypeTest_TestVerifyType_Test),
    pub TearDown: unsafe fn(*mut VerifyTypeTest_TestVerifyType_Test),
    pub TestBody: unsafe fn(*mut VerifyTypeTest_TestVerifyType_Test),
    pub Setup: unsafe fn(*mut VerifyTypeTest_TestVerifyType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VerifyTypeTest_TestVerifyType_Test_VTABLE: rt::Const<(
    rt::VTable<VerifyTypeTest_TestVerifyType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VerifyTypeTest_TestVerifyType_Test_vtable {
        destroy: VerifyTypeTest_TestVerifyType_Test::dtor,
        delete: |p0| unsafe {
            VerifyTypeTest_TestVerifyType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VerifyTypeTest_TestVerifyType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VerifyTypeTest_TestVerifyType_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let source: *const i8 = c"function test(b) {\n  let x = -8;\n  if(b) x = 42;\n  return %ObserveNode(%VerifyType(x));\n}\n\n%PrepareFunctionForOptimization(test);\ntest(false); test(true);\n%OptimizeFunctionOnNextCall(test);\ntest(false);\n".as_ptr();
        let mut js_intrinsic_lowering_happened = false;
        let mut simplified_lowering_happened = false;
        rt::local!(observer, ModificationObserver);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *const Node>);
            rt::temp!(t_2, __Cr_function_fn_83bf0);
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_ctor_Lambda_void_Lambda_647_257dd(
                t_1.p(),
                VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37 { _empty: 0 },
            );
            ModificationObserver::ctor(observer, t_1.live(), {
                __Cr_function_fn_83bf0::__Cr_ctor_Lambda_void_Lambda_647_c2208(
                    t_2.p(),
                    VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42 {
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
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            observer as *mut NodeObserver,
        ));
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source,
        );
        rt::check!(js_intrinsic_lowering_happened, V8_Fatal, c"js_intrinsic_lowering_happened");
        rt::check!(simplified_lowering_happened, V8_Fatal, c"simplified_lowering_happened");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_ctor_68185(this as *mut WithZoneMixin<TestWithNativeContext>);
        *(this as *mut *const rt::Table) =
            &raw const VerifyTypeTest_TestVerifyType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VerifyTypeTest_TestVerifyType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VerifyTypeTest_TestVerifyType_Test_test_info_() {
    *VerifyTypeTest_TestVerifyType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95a4);
        string::ctor_0(t_1.p(), c"VerifyTypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestVerifyType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/verify-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/verify-type-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<WithZoneMixin<TestWithNativeContext>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/verify-type-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_95a4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VerifyTypeTest_TestVerifyType_Test>>(TestFactoryImpl::<
                    VerifyTypeTest_TestVerifyType_Test,
                >::internal_new_fe155(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VerifyTypeTest_TestVerifyType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(this as *mut WithZoneMixin<TestWithNativeContext>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37 {
    pub _empty: u8,
}

impl VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(Node::opcode(node), IrOpcode::kJSCallRuntime);
        rt::check!(_cmp, V8_Fatal, c"node->opcode() == IrOpcode::kJSCallRuntime");
        let _cmp = base_CmpEQImpl_T_T_424_100d3((*CallRuntimeParametersOf(Node::op(node))).id(), Runtime::kVerifyType);
        rt::check!(_cmp, V8_Fatal, c"CallRuntimeParametersOf(node->op()).id() == Runtime::kVerifyType");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42 {
    /// CallRuntime is lowered to VerifyType in JSIntrinsicLowering.
    pub js_intrinsic_lowering_happened: *mut bool,
    pub this_: *mut VerifyTypeTest_TestVerifyType_Test,
    pub simplified_lowering_happened: *mut bool,
}

impl VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        if ObservableNodeState::opcode(old_state) as i32 == IrOpcode::kJSCallRuntime as i32
            && Node::opcode(node) == IrOpcode::kVerifyType
        {
            // CallRuntime is lowered to VerifyType in JSIntrinsicLowering.
            *(*this).js_intrinsic_lowering_happened = true;
            node_observer_observation::kContinue
        } else if ObservableNodeState::opcode(old_state) as i32 == IrOpcode::kVerifyType as i32
            && Node::opcode(node) == IrOpcode::kAssertType
        {
            // VerifyType is lowered to AssertType in SimplifiedLowering.
            // AssertType asserts for the type of its value input.
            let asserted_type =
                *OpParameter::<Type, compiler_OpEqualTo_686cf<Type>, compiler_OpHash_b52b5<Type>>(Node::op(node));
            rt::check!(
                Type::Equals(
                    &raw const asserted_type,
                    Type::Range_f64(
                        -8.0,
                        42.0,
                        WithZoneMixin::<TestWithNativeContext>::zone(
                            (*this).this_ as *mut WithZoneMixin<TestWithNativeContext>
                        )
                    )
                ),
                V8_Fatal,
                c"asserted_type.Equals(Type::Range(-8, 42, zone()))"
            );
            *(*this).simplified_lowering_happened = true;
            node_observer_observation::kStop
        } else if ObservableNodeState::opcode(old_state) as i32 == Node::opcode(node) as i32 {
            node_observer_observation::kContinue
        } else {
            // Every other lowering would be wrong, so fail the test.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }
}
