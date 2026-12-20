// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-deopt-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::String_;
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_3014, unique_ptr_67b2, unique_ptr_8970, unique_ptr_bdd8, unique_ptr_efd3,
};
use crate::lib::string::string;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RunDeoptTest;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn IsOptimized(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(
        it,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate,
    );
    let frame = JavaScriptStackFrameIterator::frame(it);
    ReturnValue::<Value>::Set_bool(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        JavaScriptFrame::is_turbofan(frame),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_vtable {
    pub destroy: unsafe fn(*mut RunDeoptTest),
    pub delete: unsafe fn(*mut RunDeoptTest),
    pub SetUp: unsafe fn(*mut RunDeoptTest),
    pub TearDown: unsafe fn(*mut RunDeoptTest),
    pub TestBody: unsafe fn(*mut RunDeoptTest),
    pub Setup: unsafe fn(*mut RunDeoptTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunDeoptTest_VTABLE: rt::Const<(rt::VTable<RunDeoptTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTest_vtable {
        destroy: RunDeoptTest::dtor,
        delete: |p0| unsafe {
            RunDeoptTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunDeoptTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const RunDeoptTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn InstallIsOptimizedHelper(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        let context = crate::include::v8_isolate::Isolate::GetCurrentContext(isolate);
        let t = FunctionTemplate::New(
            isolate,
            Some(IsOptimized),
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
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))), context, Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"IsOptimized".as_ptr())), Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const t), context))))), V8_Fatal, c"context->Global() ->Set(context, NewString(\"IsOptimized\"), t->GetFunction(context).ToLocalChecked()) .FromJust()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptSimple_Test {
    pub base: RunDeoptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptSimple_Test_vtable {
    pub destroy: unsafe fn(*mut RunDeoptTest_DeoptSimple_Test),
    pub delete: unsafe fn(*mut RunDeoptTest_DeoptSimple_Test),
    pub SetUp: unsafe fn(*mut RunDeoptTest_DeoptSimple_Test),
    pub TearDown: unsafe fn(*mut RunDeoptTest_DeoptSimple_Test),
    pub TestBody: unsafe fn(*mut RunDeoptTest_DeoptSimple_Test),
    pub Setup: unsafe fn(*mut RunDeoptTest_DeoptSimple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunDeoptTest_DeoptSimple_Test_VTABLE: rt::Const<(rt::VTable<RunDeoptTest_DeoptSimple_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunDeoptTest_DeoptSimple_Test_vtable {
            destroy: RunDeoptTest_DeoptSimple_Test::dtor,
            delete: |p0| unsafe {
                RunDeoptTest_DeoptSimple_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunDeoptTest_DeoptSimple_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunDeoptTest_DeoptSimple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunDeoptTest::ctor(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RunDeoptTest_DeoptSimple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(T, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"(function f(a) {  var b = 1;  if (!IsOptimized()) return 0;  %DeoptimizeFunction(f);  if (IsOptimized()) return 0;  return a + b;})".as_ptr(), 0);
        RunDeoptTest::InstallIsOptimizedHelper(
            this as *mut RunDeoptTest,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(
                T, 2.0,
            )),
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(
                T, 1.0,
            )),
        );
    }
}

pub static RunDeoptTest_DeoptSimple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunDeoptTest_DeoptSimple_Test_test_info_() {
    *RunDeoptTest_DeoptSimple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efd3);
        string::ctor_0(t_1.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_RunDeoptTest(),
            SuiteApiResolver::<RunDeoptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<RunDeoptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_efd3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunDeoptTest_DeoptSimple_Test>>(TestFactoryImpl::<
                    RunDeoptTest_DeoptSimple_Test,
                >::internal_new_9a811(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTest_DeoptSimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunDeoptTest::dtor(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptSimpleInExpr_Test {
    pub base: RunDeoptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptSimpleInExpr_Test_vtable {
    pub destroy: unsafe fn(*mut RunDeoptTest_DeoptSimpleInExpr_Test),
    pub delete: unsafe fn(*mut RunDeoptTest_DeoptSimpleInExpr_Test),
    pub SetUp: unsafe fn(*mut RunDeoptTest_DeoptSimpleInExpr_Test),
    pub TearDown: unsafe fn(*mut RunDeoptTest_DeoptSimpleInExpr_Test),
    pub TestBody: unsafe fn(*mut RunDeoptTest_DeoptSimpleInExpr_Test),
    pub Setup: unsafe fn(*mut RunDeoptTest_DeoptSimpleInExpr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunDeoptTest_DeoptSimpleInExpr_Test_VTABLE: rt::Const<(
    rt::VTable<RunDeoptTest_DeoptSimpleInExpr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTest_DeoptSimpleInExpr_Test_vtable {
        destroy: RunDeoptTest_DeoptSimpleInExpr_Test::dtor,
        delete: |p0| unsafe {
            RunDeoptTest_DeoptSimpleInExpr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunDeoptTest_DeoptSimpleInExpr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunDeoptTest_DeoptSimpleInExpr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunDeoptTest::ctor(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RunDeoptTest_DeoptSimpleInExpr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(T, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"(function f(a) {  var b = 1;  var c = 2;  if (!IsOptimized()) return 0;  var d = b + (%DeoptimizeFunction(f), c);  if (IsOptimized()) return 0;  return d + a;})".as_ptr(), 0);
        RunDeoptTest::InstallIsOptimizedHelper(
            this as *mut RunDeoptTest,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(
                T, 6.0,
            )),
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(
                T, 3.0,
            )),
        );
    }
}

pub static RunDeoptTest_DeoptSimpleInExpr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunDeoptTest_DeoptSimpleInExpr_Test_test_info_() {
    *RunDeoptTest_DeoptSimpleInExpr_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3014);
        string::ctor_0(t_1.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptSimpleInExpr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_RunDeoptTest(),
            SuiteApiResolver::<RunDeoptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<RunDeoptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_3014::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunDeoptTest_DeoptSimpleInExpr_Test>>(TestFactoryImpl::<
                        RunDeoptTest_DeoptSimpleInExpr_Test,
                    >::internal_new_8585a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTest_DeoptSimpleInExpr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunDeoptTest::dtor(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptExceptionHandlerCatch_Test {
    pub base: RunDeoptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptExceptionHandlerCatch_Test_vtable {
    pub destroy: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerCatch_Test),
    pub delete: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerCatch_Test),
    pub SetUp: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerCatch_Test),
    pub TearDown: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerCatch_Test),
    pub TestBody: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerCatch_Test),
    pub Setup: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerCatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunDeoptTest_DeoptExceptionHandlerCatch_Test_VTABLE: rt::Const<(
    rt::VTable<RunDeoptTest_DeoptExceptionHandlerCatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTest_DeoptExceptionHandlerCatch_Test_vtable {
        destroy: RunDeoptTest_DeoptExceptionHandlerCatch_Test::dtor,
        delete: |p0| unsafe {
            RunDeoptTest_DeoptExceptionHandlerCatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunDeoptTest_DeoptExceptionHandlerCatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunDeoptTest_DeoptExceptionHandlerCatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunDeoptTest::ctor(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RunDeoptTest_DeoptExceptionHandlerCatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(T, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"(function f() {  var is_opt = IsOptimized;  try {    DeoptAndThrow(f);  } catch (e) {    return is_opt();  }})".as_ptr(), 0);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function DeoptAndThrow(f) { %DeoptimizeFunction(f); throw 0; }".as_ptr(),
        );
        RunDeoptTest::InstallIsOptimizedHelper(
            this as *mut RunDeoptTest,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(
                FunctionTester::false_value(T),
            ),
        );
    }
}

pub static RunDeoptTest_DeoptExceptionHandlerCatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunDeoptTest_DeoptExceptionHandlerCatch_Test_test_info_() {
    *RunDeoptTest_DeoptExceptionHandlerCatch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67b2);
        string::ctor_0(t_1.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptExceptionHandlerCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTypeId_RunDeoptTest(),
            SuiteApiResolver::<RunDeoptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<RunDeoptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                68,
            ),
            unique_ptr_67b2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunDeoptTest_DeoptExceptionHandlerCatch_Test>>(
                    TestFactoryImpl::<RunDeoptTest_DeoptExceptionHandlerCatch_Test>::internal_new_1cc9d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTest_DeoptExceptionHandlerCatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunDeoptTest::dtor(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptExceptionHandlerFinally_Test {
    pub base: RunDeoptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptExceptionHandlerFinally_Test_vtable {
    pub destroy: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerFinally_Test),
    pub delete: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerFinally_Test),
    pub SetUp: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerFinally_Test),
    pub TearDown: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerFinally_Test),
    pub TestBody: unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerFinally_Test),
    pub Setup:
        unsafe fn(*mut RunDeoptTest_DeoptExceptionHandlerFinally_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunDeoptTest_DeoptExceptionHandlerFinally_Test_VTABLE: rt::Const<(
    rt::VTable<RunDeoptTest_DeoptExceptionHandlerFinally_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTest_DeoptExceptionHandlerFinally_Test_vtable {
        destroy: RunDeoptTest_DeoptExceptionHandlerFinally_Test::dtor,
        delete: |p0| unsafe {
            RunDeoptTest_DeoptExceptionHandlerFinally_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunDeoptTest_DeoptExceptionHandlerFinally_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunDeoptTest_DeoptExceptionHandlerFinally_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunDeoptTest::ctor(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RunDeoptTest_DeoptExceptionHandlerFinally_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(T, WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), c"(function f() {  var is_opt = IsOptimized;  try {    DeoptAndThrow(f);  } finally {    return is_opt();  }})".as_ptr(), 0);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function DeoptAndThrow(f) { %DeoptimizeFunction(f); throw 0; }".as_ptr(),
        );
        RunDeoptTest::InstallIsOptimizedHelper(
            this as *mut RunDeoptTest,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(
                FunctionTester::false_value(T),
            ),
        );
    }
}

pub static RunDeoptTest_DeoptExceptionHandlerFinally_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunDeoptTest_DeoptExceptionHandlerFinally_Test_test_info_() {
    *RunDeoptTest_DeoptExceptionHandlerFinally_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bdd8);
        string::ctor_0(t_1.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptExceptionHandlerFinally".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            GetTypeId_RunDeoptTest(),
            SuiteApiResolver::<RunDeoptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<RunDeoptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_bdd8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunDeoptTest_DeoptExceptionHandlerFinally_Test>>(
                    TestFactoryImpl::<RunDeoptTest_DeoptExceptionHandlerFinally_Test>::internal_new_89259(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTest_DeoptExceptionHandlerFinally_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunDeoptTest::dtor(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptTrivial_Test {
    pub base: RunDeoptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest_DeoptTrivial_Test_vtable {
    pub destroy: unsafe fn(*mut RunDeoptTest_DeoptTrivial_Test),
    pub delete: unsafe fn(*mut RunDeoptTest_DeoptTrivial_Test),
    pub SetUp: unsafe fn(*mut RunDeoptTest_DeoptTrivial_Test),
    pub TearDown: unsafe fn(*mut RunDeoptTest_DeoptTrivial_Test),
    pub TestBody: unsafe fn(*mut RunDeoptTest_DeoptTrivial_Test),
    pub Setup: unsafe fn(*mut RunDeoptTest_DeoptTrivial_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunDeoptTest_DeoptTrivial_Test_VTABLE: rt::Const<(rt::VTable<RunDeoptTest_DeoptTrivial_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunDeoptTest_DeoptTrivial_Test_vtable {
            destroy: RunDeoptTest_DeoptTrivial_Test::dtor,
            delete: |p0| unsafe {
                RunDeoptTest_DeoptTrivial_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunDeoptTest_DeoptTrivial_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunDeoptTest_DeoptTrivial_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunDeoptTest::ctor(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RunDeoptTest_DeoptTrivial_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function foo() {  %DeoptimizeFunction(foo);  return 1;})".as_ptr(),
            0,
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(
                T, 1.0,
            )),
        );
    }
}

pub static RunDeoptTest_DeoptTrivial_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunDeoptTest_DeoptTrivial_Test_test_info_() {
    *RunDeoptTest_DeoptTrivial_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8970);
        string::ctor_0(t_1.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptTrivial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTypeId_RunDeoptTest(),
            SuiteApiResolver::<RunDeoptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<RunDeoptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_8970::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunDeoptTest_DeoptTrivial_Test>>(TestFactoryImpl::<
                    RunDeoptTest_DeoptTrivial_Test,
                >::internal_new_2ed2d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTest_DeoptTrivial_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunDeoptTest::dtor(this as *mut RunDeoptTest); }
}
