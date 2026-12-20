// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{Number, String_, new_string_type};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_83bf0, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_833e, unique_ptr_9b6f, unique_ptr_ca2f, unique_ptr_cc83, unique_ptr_f4d2,
};
use crate::lib::string::string;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{
    NodeObserver, NodeObserver_Observation, ObservableNodeState, node_observer_observation,
};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::flags::flags::v8_flags;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CallsWithArrayLikeOrSpreadTest;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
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
pub struct CallsWithArrayLikeOrSpreadTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CallsWithArrayLikeOrSpreadTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn CompileRunWithNodeObserver(
        this: *mut Self,
        js_code: *const string,
        expected_result: i32,
        initial_call_opcode: IrOpcode_Value,
        updated_call_opcode1: IrOpcode_Value,
        updated_call_opcode2: IrOpcode_Value,
    ) {
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        rt::local!(turbo_optimize_apply, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            turbo_optimize_apply,
            &raw mut (*v8_flags.p()).turbo_optimize_apply,
            true,
        );
        let _turbo_optimize_apply = rt::guard(turbo_optimize_apply);
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        rt::local!(apply_call_observer, ModificationObserver);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *const Node>);
            rt::temp!(t_2, __Cr_function_fn_83bf0);
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_ctor_Lambda_void_Lambda_647_06967(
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
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                apply_call_observer as *mut NodeObserver,
            ));
            let result_value = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                string::__Cr_c_str_const_e0295(js_code),
            );
            rt::check!(
                Value::IsNumber(Local::<Value>::op_arrow(&raw const result_value)),
                V8_Fatal,
                c"result_value->IsNumber()"
            );
            let result = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result_value),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(result, expected_result);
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
        let _cmp = base_CmpEQImpl_T_T_424_88ed3((*this).initial_call_opcode, Node::opcode(node));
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
        if (*this).updated_call_opcode1 == Node::opcode(node) {
            node_observer_observation::kContinue
        } else {
            rt::check!(
                (*this).updated_call_opcode2 == Node::opcode(node),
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
            string::ctor_0(t_1.p(), c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  return %ObserveNode(sum_js3.apply(null, [x, y, z]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43);".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                126,
                IrOpcode::kJSCall,
                /* not JSCallWithArrayLike */ IrOpcode::kJSCall,
                IrOpcode::kPhi,
            );
        } // JSCall => Phi when the call is inlined.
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
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_833e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test>,
                >(TestFactoryImpl::<
                    CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithArrayLike_Test,
                >::internal_new_34b97());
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
            string::ctor_0(t_1.p(), c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  const numbers = [x, y, z];  return %ObserveNode(sum_js3(...numbers));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                126,
                IrOpcode::kJSCallWithSpread,
                /* not JSCallWithSpread */ IrOpcode::kJSCall,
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
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_cc83::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test>,
                >(TestFactoryImpl::<
                    CallsWithArrayLikeOrSpreadTest_ReduceJSCallWithSpread_Test,
                >::internal_new_90bb1());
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
            string::ctor_0(t_1.p(), c"function foo_closure() {  return function(a, b, c) {    return a + b + c;  }}const _foo_closure = foo_closure();%PrepareFunctionForOptimization(_foo_closure);function foo(x, y, z) {  return %ObserveNode(foo_closure().apply(null, [x, y, z]));}%PrepareFunctionForOptimization(foo_closure);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo_closure);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                126,
                IrOpcode::kJSCall,
                /* not JSCallWithArrayLike */ IrOpcode::kJSCall,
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
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_f4d2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test>,
                >(TestFactoryImpl::<
                    CallsWithArrayLikeOrSpreadTest_ReduceJSCreateClosure_Test,
                >::internal_new_ee5b8());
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
            string::ctor_0(t_1.p(), c"function sum_js3(a, b, c) {  return this.x + a + b + c;}function foo(x, y ,z) {  return %ObserveNode(sum_js3.bind({x : 42}).apply(null, [ x, y, z ]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::CompileRunWithNodeObserver(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t_1.live(),
                168,
                IrOpcode::kJSCall,
                /* not JSCallWithArrayLike */ IrOpcode::kJSCall,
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
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_ca2f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test>,
                >(TestFactoryImpl::<
                    CallsWithArrayLikeOrSpreadTest_ReduceJSCreateBoundFunction_Test,
                >::internal_new_f370c());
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

pub unsafe fn SumF(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let this_x = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
        Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info)),
            context,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
                isolate,
                c"x".as_ptr() as *const [i8; 2],
                new_string_type::kNormal,
            )),
        ))),
        context,
    ));
    ReturnValue::<Value>::Set_T::<Number>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Number::New_i32(
            isolate,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                context,
            ))
            .wrapping_add(Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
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
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        rt::local!(turbo_optimize_apply, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            turbo_optimize_apply,
            &raw mut (*v8_flags.p()).turbo_optimize_apply,
            true,
        );
        let _turbo_optimize_apply = rt::guard(turbo_optimize_apply);
        let sum = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(SumF),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)))), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"sum".as_ptr())), Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const sum), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)))))), V8_Fatal, c"context() ->Global() ->Set(context(), NewString(\"sum\"), sum->GetFunction(context()).ToLocalChecked()) .FromJust()");
        let fun = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let class_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"the_class_name".as_ptr(),
        );
        FunctionTemplate::SetClassName(Local::<FunctionTemplate>::op_arrow(&raw const fun), class_name);
        let templ1 = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            fun,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const templ1) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"x".as_ptr(),
            Local::<Data>::new_T_373::<Number>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewNumber(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                42.0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const templ1) as *mut Template,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"foo".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(sum),
            None_,
        );
        let instance1 = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ1),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"p".as_ptr()
                    )
                ),
                Local::<Value>::new_T_373::<Object>(instance1)
            )),
            V8_Fatal,
            c"context() ->Global() ->Set(context(), NewString(\"p\"), instance1) .FromJust()"
        );
        rt::local!(js_code, string);
        string::ctor_0(js_code, c"function bar(a, b) { return sum.apply(p, [a, b]); }%PrepareFunctionForOptimization(bar);bar(20, 22);%OptimizeFunctionOnNextCall(bar);bar(20, 22);".as_ptr(), rt::zeroed!(allocator<i8>));
        let _js_code = rt::guard(js_code);
        let result_value = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            string::__Cr_c_str_const_e0295(js_code),
        );
        rt::check!(
            Value::IsNumber(Local::<Value>::op_arrow(&raw const result_value)),
            V8_Fatal,
            c"result_value->IsNumber()"
        );
        let result = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const result_value),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(result, 84);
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
        string::ctor_0(t_1.p(), c"CallsWithArrayLikeOrSpreadTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_CallsWithArrayLikeOrSpreadTest(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_9b6f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test>,
                >(TestFactoryImpl::<
                    CallsWithArrayLikeOrSpreadTest_ReduceCAPICallWithArrayLike_Test,
                >::internal_new_b488d());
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
