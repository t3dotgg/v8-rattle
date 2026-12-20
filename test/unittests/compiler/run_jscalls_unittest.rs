// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jscalls-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_07a6_2fa16ea11eeb07a6, __Cr_unique_ptr_8618_98618, __Cr_unique_ptr_a451_7a451, make_unique_T_712,
    unique_ptr_02f3, unique_ptr_057e, unique_ptr_1c62, unique_ptr_2844, unique_ptr_36ae, unique_ptr_486c,
    unique_ptr_5907, unique_ptr_8e46, unique_ptr_9d9c, unique_ptr_ad5c, unique_ptr_d768, unique_ptr_fd26,
};
use crate::lib::string::string;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_SimpleCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_SimpleCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_SimpleCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_SimpleCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_SimpleCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_SimpleCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_SimpleCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_SimpleCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_SimpleCall_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_SimpleCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_SimpleCall_Test_vtable {
            destroy: RunJSCallsTest_SimpleCall_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_SimpleCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_SimpleCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_SimpleCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_SimpleCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(foo,a) { return foo(a); })".as_ptr(),
            0,
        );
        let foo = FunctionTester::NewFunction(T, c"(function(a) { return a; })".as_ptr());
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(foo),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.1)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(foo),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.1)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(foo),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(foo),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(foo),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Abba".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(foo),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Abba".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_SimpleCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_SimpleCall_Test_test_info_() {
    *RunJSCallsTest_SimpleCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad5c);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_ad5c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_SimpleCall_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_SimpleCall_Test,
                >::internal_new_1b13b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_SimpleCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_SimpleCall2_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_SimpleCall2_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_SimpleCall2_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_SimpleCall2_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_SimpleCall2_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_SimpleCall2_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_SimpleCall2_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_SimpleCall2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_SimpleCall2_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_SimpleCall2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_SimpleCall2_Test_vtable {
            destroy: RunJSCallsTest_SimpleCall2_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_SimpleCall2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_SimpleCall2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_SimpleCall2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_SimpleCall2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(foo,a) { return foo(a); })".as_ptr(),
            0,
        );
        rt::local!(U, FunctionTester);
        FunctionTester::ctor(
            U,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a) { return a; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.1)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.1)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Abba".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Abba".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_SimpleCall2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_SimpleCall2_Test_test_info_() {
    *RunJSCallsTest_SimpleCall2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd26);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleCall2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                28,
            ),
            unique_ptr_fd26::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_SimpleCall2_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_SimpleCall2_Test,
                >::internal_new_7ee76(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_SimpleCall2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ConstCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ConstCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_ConstCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_ConstCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_ConstCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_ConstCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_ConstCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_ConstCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_ConstCall_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_ConstCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_ConstCall_Test_vtable {
            destroy: RunJSCallsTest_ConstCall_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_ConstCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_ConstCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_ConstCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_ConstCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(foo,a) { return foo(a,3); })".as_ptr(),
            0,
        );
        rt::local!(U, FunctionTester);
        FunctionTester::ctor(
            U,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function (a,b) { return a + b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 6.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 6.1)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.1)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"function (a,b) { return a + b; }3".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"Abba3".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Abba".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_ConstCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_ConstCall_Test_test_info_() {
    *RunJSCallsTest_ConstCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d768);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                38,
            ),
            unique_ptr_d768::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_ConstCall_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_ConstCall_Test,
                >::internal_new_0d0c5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_ConstCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ConstCall2_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ConstCall2_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_ConstCall2_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_ConstCall2_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_ConstCall2_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_ConstCall2_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_ConstCall2_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_ConstCall2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_ConstCall2_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_ConstCall2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_ConstCall2_Test_vtable {
            destroy: RunJSCallsTest_ConstCall2_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_ConstCall2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_ConstCall2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_ConstCall2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_ConstCall2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(foo,a) { return foo(a,\"3\"); })".as_ptr(),
            0,
        );
        rt::local!(U, FunctionTester);
        FunctionTester::ctor(
            U,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function (a,b) { return a + b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"33".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"3.13".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.1)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"function (a,b) { return a + b; }3".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"Abba3".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*U).function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Abba".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_ConstCall2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_ConstCall2_Test_test_info_() {
    *RunJSCallsTest_ConstCall2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36ae);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstCall2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_36ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_ConstCall2_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_ConstCall2_Test,
                >::internal_new_ccf23(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_ConstCall2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_PropertyNamedCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_PropertyNamedCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_PropertyNamedCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_PropertyNamedCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_PropertyNamedCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_PropertyNamedCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_PropertyNamedCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_PropertyNamedCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_PropertyNamedCall_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTest_PropertyNamedCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSCallsTest_PropertyNamedCall_Test_vtable {
        destroy: RunJSCallsTest_PropertyNamedCall_Test::dtor,
        delete: |p0| unsafe {
            RunJSCallsTest_PropertyNamedCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSCallsTest_PropertyNamedCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSCallsTest_PropertyNamedCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_PropertyNamedCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return a.foo(b,23); })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(y,z) { return this.x + y + z; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 32.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:foo, x:4 })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"xy23".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:foo, x:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::nan(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:foo, y:0 })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
    }
}

pub static RunJSCallsTest_PropertyNamedCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_PropertyNamedCall_Test_test_info_() {
    *RunJSCallsTest_PropertyNamedCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e46);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyNamedCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                60,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                60,
            ),
            unique_ptr_8e46::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_PropertyNamedCall_Test>>(TestFactoryImpl::<
                        RunJSCallsTest_PropertyNamedCall_Test,
                    >::internal_new_76384(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_PropertyNamedCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_PropertyKeyedCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_PropertyKeyedCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_PropertyKeyedCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_PropertyKeyedCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_PropertyKeyedCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_PropertyKeyedCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_PropertyKeyedCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_PropertyKeyedCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_PropertyKeyedCall_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTest_PropertyKeyedCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSCallsTest_PropertyKeyedCall_Test_vtable {
        destroy: RunJSCallsTest_PropertyKeyedCall_Test::dtor,
        delete: |p0| unsafe {
            RunJSCallsTest_PropertyKeyedCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSCallsTest_PropertyKeyedCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSCallsTest_PropertyKeyedCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_PropertyKeyedCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { var f = 'foo'; return a[f](b,23); })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(y,z) { return this.x + y + z; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 32.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:foo, x:4 })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"xy23".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:foo, x:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::nan(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:foo, y:0 })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
    }
}

pub static RunJSCallsTest_PropertyKeyedCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_PropertyKeyedCall_Test_test_info_() {
    *RunJSCallsTest_PropertyKeyedCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5907);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertyKeyedCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_5907::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_PropertyKeyedCall_Test>>(TestFactoryImpl::<
                        RunJSCallsTest_PropertyKeyedCall_Test,
                    >::internal_new_12c56(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_PropertyKeyedCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_GlobalCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_GlobalCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_GlobalCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_GlobalCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_GlobalCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_GlobalCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_GlobalCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_GlobalCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_GlobalCall_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_GlobalCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_GlobalCall_Test_vtable {
            destroy: RunJSCallsTest_GlobalCall_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_GlobalCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_GlobalCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_GlobalCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_GlobalCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return foo(a,b); })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(a,b) { return a + b + this.c; }".as_ptr(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var c = 23;".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 32.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"xy23".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"x".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::nan(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
    }
}

pub static RunJSCallsTest_GlobalCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_GlobalCall_Test_test_info_() {
    *RunJSCallsTest_GlobalCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_07a6_2fa16ea11eeb07a6);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                83,
            ),
            __Cr_unique_ptr_07a6_2fa16ea11eeb07a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_GlobalCall_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_GlobalCall_Test,
                >::internal_new_d96a7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_GlobalCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_LookupCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_LookupCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_LookupCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_LookupCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_LookupCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_LookupCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_LookupCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_LookupCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_LookupCall_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_LookupCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_LookupCall_Test_vtable {
            destroy: RunJSCallsTest_LookupCall_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_LookupCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_LookupCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_LookupCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_LookupCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { with (a) { return foo(a,b); } })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f1(a,b) { return a.val + b; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:f1, val:2 })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"xy".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:f1, val:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function f2(a,b) { return this.val + b; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 9.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:f2, val:4 })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"xy".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({ foo:f2, val:'x' })".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_LookupCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_LookupCall_Test_test_info_() {
    *RunJSCallsTest_LookupCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a451_7a451);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                93,
            ),
            __Cr_unique_ptr_a451_7a451::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_LookupCall_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_LookupCall_Test,
                >::internal_new_8a593(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_LookupCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_MismatchCallTooFew_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_MismatchCallTooFew_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_MismatchCallTooFew_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_MismatchCallTooFew_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_MismatchCallTooFew_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_MismatchCallTooFew_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_MismatchCallTooFew_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_MismatchCallTooFew_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_MismatchCallTooFew_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTest_MismatchCallTooFew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSCallsTest_MismatchCallTooFew_Test_vtable {
        destroy: RunJSCallsTest_MismatchCallTooFew_Test::dtor,
        delete: |p0| unsafe {
            RunJSCallsTest_MismatchCallTooFew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSCallsTest_MismatchCallTooFew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSCallsTest_MismatchCallTooFew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_MismatchCallTooFew_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return foo(a,b); })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(a,b,c) { return a + b + c; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::nan(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::nan(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.2)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.3)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"abundefined".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"b".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_MismatchCallTooFew_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_MismatchCallTooFew_Test_test_info_() {
    *RunJSCallsTest_MismatchCallTooFew_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2844);
            string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MismatchCallTooFew".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        110,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    110,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    110,
                ),
                unique_ptr_2844::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_MismatchCallTooFew_Test>>(
                        TestFactoryImpl::<RunJSCallsTest_MismatchCallTooFew_Test>::internal_new_c2f71(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSCallsTest_MismatchCallTooFew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_MismatchCallTooMany_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_MismatchCallTooMany_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_MismatchCallTooMany_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_MismatchCallTooMany_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_MismatchCallTooMany_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_MismatchCallTooMany_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_MismatchCallTooMany_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_MismatchCallTooMany_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_MismatchCallTooMany_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTest_MismatchCallTooMany_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSCallsTest_MismatchCallTooMany_Test_vtable {
        destroy: RunJSCallsTest_MismatchCallTooMany_Test::dtor,
        delete: |p0| unsafe {
            RunJSCallsTest_MismatchCallTooMany_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSCallsTest_MismatchCallTooMany_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSCallsTest_MismatchCallTooMany_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_MismatchCallTooMany_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return foo(a,b); })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(a) { return a; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 42.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.2)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.2)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.3)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"b".as_ptr())),
        );
    }
}

pub static RunJSCallsTest_MismatchCallTooMany_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_MismatchCallTooMany_Test_test_info_() {
    *RunJSCallsTest_MismatchCallTooMany_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_057e);
            string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MismatchCallTooMany".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        119,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    119,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                    119,
                ),
                unique_ptr_057e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_MismatchCallTooMany_Test>>(
                        TestFactoryImpl::<RunJSCallsTest_MismatchCallTooMany_Test>::internal_new_56897(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSCallsTest_MismatchCallTooMany_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ConstructorCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ConstructorCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_ConstructorCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_ConstructorCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_ConstructorCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_ConstructorCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_ConstructorCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_ConstructorCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_ConstructorCall_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTest_ConstructorCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSCallsTest_ConstructorCall_Test_vtable {
        destroy: RunJSCallsTest_ConstructorCall_Test::dtor,
        delete: |p0| unsafe {
            RunJSCallsTest_ConstructorCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSCallsTest_ConstructorCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSCallsTest_ConstructorCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_ConstructorCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return new foo(a,b).value; })".as_ptr(),
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(a,b) { return { value: a + b + this.c }; }".as_ptr(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"foo.prototype.c = 23;".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 32.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"xy23".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"x".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::nan(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
        );
    }
}

pub static RunJSCallsTest_ConstructorCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_ConstructorCall_Test_test_info_() {
    *RunJSCallsTest_ConstructorCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8618_98618);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructorCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                128,
            ),
            __Cr_unique_ptr_8618_98618::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_ConstructorCall_Test>>(TestFactoryImpl::<
                        RunJSCallsTest_ConstructorCall_Test,
                    >::internal_new_5bb89(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_ConstructorCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_RuntimeCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_RuntimeCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_RuntimeCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_RuntimeCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_RuntimeCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_RuntimeCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_RuntimeCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_RuntimeCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_RuntimeCall_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_RuntimeCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_RuntimeCall_Test_vtable {
            destroy: RunJSCallsTest_RuntimeCall_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_RuntimeCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_RuntimeCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_RuntimeCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_RuntimeCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a) { return %IsJSReceiver(a); })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.2)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"({})".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"([])".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSCallsTest_RuntimeCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_RuntimeCall_Test_test_info_() {
    *RunJSCallsTest_RuntimeCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_02f3);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RuntimeCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_02f3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_RuntimeCall_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_RuntimeCall_Test,
                >::internal_new_0f4b3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_RuntimeCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_EvalCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_EvalCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_EvalCall_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_EvalCall_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_EvalCall_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_EvalCall_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_EvalCall_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_EvalCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_EvalCall_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_EvalCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_EvalCall_Test_vtable {
            destroy: RunJSCallsTest_EvalCall_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_EvalCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_EvalCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_EvalCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const RunJSCallsTest_EvalCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return eval(a); })".as_ptr(),
            0,
        );
        let g = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
                Context::global_proxy(
                    JSFunction::context((*T).function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
            ),
            (*T).isolate,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"17 + 6".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"'Y'; a".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"'Y'; a".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"b-val".as_ptr(),
            )),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"b-val".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"'Y'; b".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"b-val".as_ptr(),
            )),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::new_T_669::<JSObject>(g),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"this".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::new_T_669::<JSObject>(g),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"'use strict'; this".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"eval = function(x) { return x; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"17 + 6".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"17 + 6".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"eval = function(x) { return this; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::new_T_669::<JSObject>(g),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"17 + 6".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"eval = function(x) { 'use strict'; return this; }".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"17 + 6".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSCallsTest_EvalCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_EvalCall_Test_test_info_() {
    *RunJSCallsTest_EvalCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_486c);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EvalCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                153,
            ),
            unique_ptr_486c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_EvalCall_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_EvalCall_Test,
                >::internal_new_ca334(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_EvalCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ReceiverPatching_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_ReceiverPatching_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_ReceiverPatching_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_ReceiverPatching_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_ReceiverPatching_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_ReceiverPatching_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_ReceiverPatching_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_ReceiverPatching_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_ReceiverPatching_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSCallsTest_ReceiverPatching_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSCallsTest_ReceiverPatching_Test_vtable {
        destroy: RunJSCallsTest_ReceiverPatching_Test::dtor,
        delete: |p0| unsafe {
            RunJSCallsTest_ReceiverPatching_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSCallsTest_ReceiverPatching_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSCallsTest_ReceiverPatching_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSCallsTest_ReceiverPatching_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(turbofan): Note that this test only checks that the function prologue
        // patches an undefined receiver to the global receiver. If this starts to
        // fail once we fix the calling protocol, just remove this test.
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a) { return this; })".as_ptr(),
            0,
        );
        let g = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
                Context::global_proxy(
                    JSFunction::context((*T).function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
            ),
            (*T).isolate,
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<Object>::new_T_669::<JSObject>(g),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSCallsTest_ReceiverPatching_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_ReceiverPatching_Test_test_info_() {
    *RunJSCallsTest_ReceiverPatching_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d9c);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReceiverPatching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_9d9c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_ReceiverPatching_Test>>(TestFactoryImpl::<
                        RunJSCallsTest_ReceiverPatching_Test,
                    >::internal_new_ca20e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_ReceiverPatching_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_CallEval_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSCallsTest_CallEval_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSCallsTest_CallEval_Test),
    pub delete: unsafe fn(*mut RunJSCallsTest_CallEval_Test),
    pub SetUp: unsafe fn(*mut RunJSCallsTest_CallEval_Test),
    pub TearDown: unsafe fn(*mut RunJSCallsTest_CallEval_Test),
    pub TestBody: unsafe fn(*mut RunJSCallsTest_CallEval_Test),
    pub Setup: unsafe fn(*mut RunJSCallsTest_CallEval_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSCallsTest_CallEval_Test_VTABLE: rt::Const<(rt::VTable<RunJSCallsTest_CallEval_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSCallsTest_CallEval_Test_vtable {
            destroy: RunJSCallsTest_CallEval_Test::dtor,
            delete: |p0| unsafe {
                RunJSCallsTest_CallEval_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSCallsTest_CallEval_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSCallsTest_CallEval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const RunJSCallsTest_CallEval_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"var x = 42;(function () {function bar() { return eval('x') };return bar;})();".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 42.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"x".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSCallsTest_CallEval_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSCallsTest_CallEval_Test_test_info_() {
    *RunJSCallsTest_CallEval_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c62);
        string::ctor_0(t_1.p(), c"RunJSCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jscalls-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_1c62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSCallsTest_CallEval_Test>>(TestFactoryImpl::<
                    RunJSCallsTest_CallEval_Test,
                >::internal_new_0d57c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSCallsTest_CallEval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
