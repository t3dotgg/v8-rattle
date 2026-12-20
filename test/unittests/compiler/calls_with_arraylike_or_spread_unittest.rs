// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Context, Local_Data, Local_FunctionTemplate, Local_Object, Local_ObjectTemplate, Local_Signature,
    Local_Value, MaybeLocal_Function, MaybeLocal_Object, MaybeLocal_Value,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{Number, String_, new_string_type};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{
    NodeObserver, NodeObserver_Observation, ObservableNodeState, node_observer_observation,
};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::copies::base::logging::CmpEQImpl_Value_Value;
use crate::src::flags::flags::v8_flags;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::shared::copies::lib::__functional::function::{__Cr_function_fn_83bf0, __Cr_function_fn_addf3};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_4ad2_712_14ad2, make_unique_13fb, make_unique_38f7, make_unique_6366, make_unique_80b8,
    unique_ptr_833e, unique_ptr_9b6f, unique_ptr_ca2f, unique_ptr_cc83, unique_ptr_f4d2,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CallsWithArrayLikeOrSpreadTest, SuiteApiResolver_CallsWithArrayLikeOrSpreadTest,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_vtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub SetUp: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub TearDown: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub TestBody: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub Setup: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallsWithArrayLikeOrSpreadTest_VTABLE: rt::Const<(rt::VTable<CallsWithArrayLikeOrSpreadTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallsWithArrayLikeOrSpreadTest_vtable {
            destroy: CallsWithArrayLikeOrSpreadTest::dtor,
            delete: |p0| unsafe {
                CallsWithArrayLikeOrSpreadTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CallsWithArrayLikeOrSpreadTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }

    #[inline]
    pub unsafe fn CompileRunWithNodeObserver(
        this: *mut Self,
        js_code: *const string,
        expected_result: i32,
        initial_call_opcode: IrOpcode_Value,
        updated_call_opcode1: IrOpcode_Value,
        updated_call_opcode2: IrOpcode_Value,
    ) {
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        let mut turbo_optimize_apply = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut turbo_optimize_apply, &raw mut (*v8_flags.p()).turbo_optimize_apply, true);
        let _turbo_optimize_apply = rt::guard(&raw mut turbo_optimize_apply);
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        rt::large!(apply_call_observer, ModificationObserver);
        {
            rt::large_temp!(t_1, __Cr_function_fn_addf3);
            rt::large_temp!(t_2, __Cr_function_fn_83bf0);
            __Cr_function_fn_addf3::__Cr_ctor_Lambda_void_Lambda_647_06967(
                t_1.p(),
                CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32 { initial_call_opcode },
            );
            ModificationObserver::ctor(apply_call_observer, t_1.live(), {
                __Cr_function_fn_83bf0::__Cr_ctor_Lambda_void_Lambda_647_528b4(
                    t_2.p(),
                    CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35 {
                        updated_call_opcode1,
                        updated_call_opcode2,
                    },
                );
                t_2.live()
            });
        }
        let _apply_call_observer = rt::guard(apply_call_observer);
        {
            let _scope = rt::scoped(ObserveNodeScope::new(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                apply_call_observer as *mut NodeObserver,
            ));
            let result_value = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, string::c_str(js_code));
            rt::check!(
                Value::IsNumber(Local_Value::op_arrow(&raw const result_value)),
                V8_Fatal,
                c"result_value->IsNumber()"
            );
            let result = Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&raw const result_value),
                TestWithContext::context(this as *const TestWithContext),
            ));
            let _cmp = CmpEQImpl_i32_i32(result, expected_result);
            rt::check!(_cmp, V8_Fatal, c"result == expected_result");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32 {
    pub initial_call_opcode: IrOpcode_Value,
}

impl CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        let _cmp = CmpEQImpl_Value_Value((*this).initial_call_opcode, Node::opcode(node));
        rt::check!(_cmp, V8_Fatal, c"initial_call_opcode == node->opcode()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35 {
    pub updated_call_opcode1: IrOpcode_Value,
    pub updated_call_opcode2: IrOpcode_Value,
}

impl CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        if (*this).updated_call_opcode1 as i32 == Node::opcode(node) as i32 {
            node_observer_observation::kContinue
        } else {
            rt::check!(
                (*this).updated_call_opcode2 as i32 == Node::opcode(node) as i32,
                V8_Fatal,
                c"updated_call_opcode2 == node->opcode()"
            );
            node_observer_observation::kStop
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_vtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test),
    pub SetUp: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test),
    pub TearDown: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test),
    pub TestBody: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test),
    pub Setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_vtable {
        destroy: CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test::dtor,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::ctor(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  return %ObserveNode(sum_js3.apply(null, [x, y, z]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43);".as_ptr(), rt::zeroed!(allocator_i8));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                126,
                IrOpcode::kJSCall,
                IrOpcode::kJSCall,
                IrOpcode::kPhi,
            );
        }
    }
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_test_info_() {
    *CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_833e);
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSCallWithArrayLike".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_833e::release({
                *t_4.p() = __Cr_make_unique_4ad2_712_14ad2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::dtor(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_vtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test),
    pub SetUp: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test),
    pub TearDown: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test),
    pub TestBody: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test),
    pub Setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_vtable {
        destroy: CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test::dtor,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::ctor(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  const numbers = [x, y, z];  return %ObserveNode(sum_js3(...numbers));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator_i8));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                126,
                IrOpcode::kJSCallWithSpread,
                IrOpcode::kJSCall,
                IrOpcode::kPhi,
            );
        }
    }
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_test_info_() {
    *CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc83);
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSCallWithSpread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_cc83::release({
                *t_4.p() = make_unique_6366();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::dtor(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_vtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test),
    pub SetUp: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test),
    pub TearDown: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test),
    pub TestBody: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test),
    pub Setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_vtable {
        destroy: CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test::dtor,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::ctor(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"function foo_closure() {  return function(a, b, c) {    return a + b + c;  }}const _foo_closure = foo_closure();%PrepareFunctionForOptimization(_foo_closure);function foo(x, y, z) {  return %ObserveNode(foo_closure().apply(null, [x, y, z]));}%PrepareFunctionForOptimization(foo_closure);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo_closure);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator_i8));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                126,
                IrOpcode::kJSCall,
                IrOpcode::kJSCall,
                IrOpcode::kPhi,
            );
        }
    }
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_test_info_() {
    *CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4d2);
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSCreateClosure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_f4d2::release({
                *t_4.p() = make_unique_13fb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::dtor(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_vtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test),
    pub SetUp: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test),
    pub TearDown: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test),
    pub TestBody: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test),
    pub Setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_vtable {
        destroy: CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test::dtor,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::ctor(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"function sum_js3(a, b, c) {  return this.x + a + b + c;}function foo(x, y ,z) {  return %ObserveNode(sum_js3.bind({x : 42}).apply(null, [ x, y, z ]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator_i8));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                168,
                IrOpcode::kJSCall,
                IrOpcode::kJSCall,
                IrOpcode::kPhi,
            );
        }
    }
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_test_info_() {
    *CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca2f);
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSCreateBoundFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_ca2f::release({
                *t_4.p() = make_unique_38f7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::dtor(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

pub unsafe fn SumF(info: *const FunctionCallbackInfo_Value) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let this_x = Maybe_i32::FromJust(&mut Value::Int32Value(
        Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&FunctionCallbackInfo_Value::This(info)),
            context,
            Local_Value::new_String_(String_::NewFromUtf8Literal_2(
                isolate,
                c"x".as_ptr() as *const [i8; 2],
                new_string_type::kNormal,
            )),
        ))),
        context,
    ));
    ReturnValue_Value::Set_Number(
        &mut FunctionCallbackInfo_Value::GetReturnValue(info),
        Number::New_i32(
            isolate,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                context,
            ))
            .wrapping_add(Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                context,
            )))
            .wrapping_add(this_x),
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_vtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test),
    pub SetUp: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test),
    pub TearDown: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test),
    pub TestBody: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test),
    pub Setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_vtable {
        destroy: CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test::dtor,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::ctor(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        let mut turbo_optimize_apply = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut turbo_optimize_apply, &raw mut (*v8_flags.p()).turbo_optimize_apply, true);
        let _turbo_optimize_apply = rt::guard(&raw mut turbo_optimize_apply);
        let sum = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Some(SumF),
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)))), TestWithContext::context(this as *const TestWithContext), Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"sum".as_ptr())), Local_Value::new_Function(MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const sum), TestWithContext::context(this as *const TestWithContext)))))), V8_Fatal, c"context() ->Global() ->Set(context(), NewString(\"sum\"), sum->GetFunction(context()).ToLocalChecked()) .FromJust()");
        let fun = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let class_name = v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"the_class_name".as_ptr());
        FunctionTemplate::SetClassName(Local_FunctionTemplate::op_arrow(&raw const fun), class_name);
        let templ1 = ObjectTemplate::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), fun);
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const templ1) as *mut Template,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            c"x".as_ptr(),
            Local_Data::new_Number(v8_TestWithIsolate::NewNumber(this as *mut v8_TestWithIsolate, 42.0)),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const templ1) as *mut Template,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            c"foo".as_ptr(),
            Local_Data::new_FunctionTemplate(sum),
            None_,
        );
        let instance1 = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ1),
            TestWithContext::context(this as *const TestWithContext),
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"p".as_ptr())),
                Local_Value::new_Object(instance1)
            )),
            V8_Fatal,
            c"context() ->Global() ->Set(context(), NewString(\"p\"), instance1) .FromJust()"
        );
        let mut js_code = rt::room!(string);
        string::ctor_0(&raw mut js_code, c"function bar(a, b) { return sum.apply(p, [a, b]); }%PrepareFunctionForOptimization(bar);bar(20, 22);%OptimizeFunctionOnNextCall(bar);bar(20, 22);".as_ptr(), rt::zeroed!(allocator_i8));
        let _js_code = rt::guard(&raw mut js_code);
        let result_value =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, string::c_str(&raw const js_code));
        rt::check!(
            Value::IsNumber(Local_Value::op_arrow(&raw const result_value)),
            V8_Fatal,
            c"result_value->IsNumber()"
        );
        let result = Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result_value),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let _cmp = CmpEQImpl_i32_i32(result, 84);
        rt::check!(_cmp, V8_Fatal, c"result == 84");
    }
}

pub static CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_test_info_() {
    *CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b6f);
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceCAPICallWithArrayLike".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver_CallsWithArrayLikeOrSpreadTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_9b6f::release({
                *t_4.p() = make_unique_80b8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::dtor(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}
