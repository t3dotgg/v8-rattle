// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsbranches-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_33e7_633e7, __Cr_unique_ptr_6b22_46b22, __Cr_unique_ptr_7772_77772, __Cr_unique_ptr_ac74_eac74,
    __Cr_unique_ptr_dedc_3dedc, __Cr_unique_ptr_ea6d_9ea6d, make_unique_T_712, unique_ptr_04e7, unique_ptr_135f,
    unique_ptr_1c8a, unique_ptr_1cc0, unique_ptr_275e, unique_ptr_2ede, unique_ptr_37bb, unique_ptr_5c99,
    unique_ptr_655d, unique_ptr_7007, unique_ptr_71d9, unique_ptr_7207, unique_ptr_8039, unique_ptr_9a78,
    unique_ptr_a314, unique_ptr_b422, unique_ptr_b49e, unique_ptr_d5c2, unique_ptr_d8ff, unique_ptr_eaf8,
    unique_ptr_f688,
};
use crate::lib::string::string;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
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
pub struct RunJSBranchesTest_Conditional_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_Conditional_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_Conditional_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_Conditional_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_Conditional_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_Conditional_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_Conditional_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_Conditional_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_Conditional_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_Conditional_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_Conditional_Test_vtable {
        destroy: RunJSBranchesTest_Conditional_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_Conditional_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_Conditional_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_Conditional_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_Conditional_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a) { return a ? 23 : 42; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 42.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 42.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 42.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"x".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSBranchesTest_Conditional_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_Conditional_Test_test_info_() {
    *RunJSBranchesTest_Conditional_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eaf8);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Conditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_eaf8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_Conditional_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_Conditional_Test,
                >::internal_new_8096e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_Conditional_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_LogicalAnd_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_LogicalAnd_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_LogicalAnd_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_LogicalAnd_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_LogicalAnd_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_LogicalAnd_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_LogicalAnd_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_LogicalAnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_LogicalAnd_Test_VTABLE: rt::Const<
    (rt::VTable<RunJSBranchesTest_LogicalAnd_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_LogicalAnd_Test_vtable {
        destroy: RunJSBranchesTest_LogicalAnd_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_LogicalAnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_LogicalAnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_LogicalAnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_LogicalAnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return a && b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 777.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"b".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"b".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_LogicalAnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_LogicalAnd_Test_test_info_() {
    *RunJSBranchesTest_LogicalAnd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c99);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogicalAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_5c99::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_LogicalAnd_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_LogicalAnd_Test,
                >::internal_new_94190(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_LogicalAnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_LogicalOr_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_LogicalOr_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_LogicalOr_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_LogicalOr_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_LogicalOr_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_LogicalOr_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_LogicalOr_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_LogicalOr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_LogicalOr_Test_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTest_LogicalOr_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTest_LogicalOr_Test_vtable {
            destroy: RunJSBranchesTest_LogicalOr_Test::dtor,
            delete: |p0| unsafe {
                RunJSBranchesTest_LogicalOr_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSBranchesTest_LogicalOr_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSBranchesTest_LogicalOr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_LogicalOr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return a || b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 777.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 777.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"b".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_LogicalOr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_LogicalOr_Test_test_info_() {
    *RunJSBranchesTest_LogicalOr_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6b22_46b22);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogicalOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                39,
            ),
            __Cr_unique_ptr_6b22_46b22::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_LogicalOr_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_LogicalOr_Test,
                >::internal_new_898c4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_LogicalOr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_LogicalEffect_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_LogicalEffect_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_LogicalEffect_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_LogicalEffect_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_LogicalEffect_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_LogicalEffect_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_LogicalEffect_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_LogicalEffect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_LogicalEffect_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_LogicalEffect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_LogicalEffect_Test_vtable {
        destroy: RunJSBranchesTest_LogicalEffect_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_LogicalEffect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_LogicalEffect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_LogicalEffect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_LogicalEffect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { a && (b = a); return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 777.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 777.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"a".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"b".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_LogicalEffect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_LogicalEffect_Test_test_info_() {
    *RunJSBranchesTest_LogicalEffect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b49e);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LogicalEffect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_b49e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_LogicalEffect_Test>>(TestFactoryImpl::<
                        RunJSBranchesTest_LogicalEffect_Test,
                    >::internal_new_7be12(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_LogicalEffect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_IfStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_IfStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_IfStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_IfStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_IfStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_IfStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_IfStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_IfStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_IfStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_IfStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_IfStatement_Test_vtable {
        destroy: RunJSBranchesTest_IfStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_IfStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_IfStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_IfStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_IfStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a) { if (a) { return 1; } else { return 2; } })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 999.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"x".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSBranchesTest_IfStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_IfStatement_Test_test_info_() {
    *RunJSBranchesTest_IfStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ac74_eac74);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                65,
            ),
            __Cr_unique_ptr_ac74_eac74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_IfStatement_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_IfStatement_Test,
                >::internal_new_5311a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_IfStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_DoWhileStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_DoWhileStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_DoWhileStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_DoWhileStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_DoWhileStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_DoWhileStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_DoWhileStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_DoWhileStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_DoWhileStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_DoWhileStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_DoWhileStatement_Test_vtable {
        destroy: RunJSBranchesTest_DoWhileStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_DoWhileStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_DoWhileStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_DoWhileStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_DoWhileStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { do { a+=23; } while(a < b) return a; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 24.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 24.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 47.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 25.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"str23".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_DoWhileStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_DoWhileStatement_Test_test_info_() {
    *RunJSBranchesTest_DoWhileStatement_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_655d);
            string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DoWhileStatement".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        77,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    77,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    77,
                ),
                unique_ptr_655d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_DoWhileStatement_Test>>(
                        TestFactoryImpl::<RunJSBranchesTest_DoWhileStatement_Test>::internal_new_02f3d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSBranchesTest_DoWhileStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_WhileStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_WhileStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_WhileStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_WhileStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_WhileStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_WhileStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_WhileStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_WhileStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_WhileStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_WhileStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_WhileStatement_Test_vtable {
        destroy: RunJSBranchesTest_WhileStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_WhileStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_WhileStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_WhileStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_WhileStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { while(a < b) { a+=23; } return a; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 24.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 47.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 25.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_WhileStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_WhileStatement_Test_test_info_() {
    *RunJSBranchesTest_WhileStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_135f);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WhileStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_135f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_WhileStatement_Test>>(TestFactoryImpl::<
                        RunJSBranchesTest_WhileStatement_Test,
                    >::internal_new_4837d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_WhileStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_ForStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_ForStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_ForStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_ForStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_ForStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_ForStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_ForStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_ForStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_ForStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_ForStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_ForStatement_Test_vtable {
        destroy: RunJSBranchesTest_ForStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_ForStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_ForStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_ForStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_ForStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { for (; a < b; a+=23) {} return a; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 24.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 47.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 25.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"str".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_ForStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_ForStatement_Test_test_info_() {
    *RunJSBranchesTest_ForStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a78);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_9a78::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_ForStatement_Test>>(TestFactoryImpl::<
                        RunJSBranchesTest_ForStatement_Test,
                    >::internal_new_c03ac(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_ForStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_ForOfContinueStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_ForOfContinueStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_ForOfContinueStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_ForOfContinueStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_ForOfContinueStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_ForOfContinueStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_ForOfContinueStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_ForOfContinueStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_ForOfContinueStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_ForOfContinueStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_ForOfContinueStatement_Test_vtable {
        destroy: RunJSBranchesTest_ForOfContinueStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_ForOfContinueStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_ForOfContinueStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_ForOfContinueStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_ForOfContinueStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  for (var x of a) {    r += x + '-';    if (b) continue;    r += 'X-';  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function wrap(v) {  var iterable = {};  function next() { return { done:!v.length, value:v.shift() }; };  iterable[Symbol.iterator] = function() { return { next:next }; };  return iterable;}".as_ptr());
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"-".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"wrap([])".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-1-2-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"wrap([1,2])".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-1-X-2-X-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"wrap([1,2])".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
    }
}

pub static RunJSBranchesTest_ForOfContinueStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_ForOfContinueStatement_Test_test_info_() {
    *RunJSBranchesTest_ForOfContinueStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f688);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForOfContinueStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_f688::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_ForOfContinueStatement_Test>>(
                    TestFactoryImpl::<RunJSBranchesTest_ForOfContinueStatement_Test>::internal_new_d3f7d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_ForOfContinueStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_SwitchStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_SwitchStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_SwitchStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_SwitchStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_SwitchStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_SwitchStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_SwitchStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_SwitchStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_SwitchStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_SwitchStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_SwitchStatement_Test_vtable {
        destroy: RunJSBranchesTest_SwitchStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_SwitchStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_SwitchStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_SwitchStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_SwitchStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  switch (a) {    case 'x'    : r += 'X-';    case b + 'b': r += 'B-';    default     : r += 'D-';    case 'y'    : r += 'Y-';  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-X-B-D-Y-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"x".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-B-D-Y-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Bb".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-D-Y-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"z".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"B".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"-Y-".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"y".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"B".as_ptr())),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var c = 0; var o = { toString:function(){return c++} };".as_ptr(),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-D-Y-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"1b".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(T, c"o".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-B-D-Y-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"1b".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(T, c"o".as_ptr())),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-D-Y-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"1b".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(T, c"o".as_ptr())),
        );
    }
}

pub static RunJSBranchesTest_SwitchStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_SwitchStatement_Test_test_info_() {
    *RunJSBranchesTest_SwitchStatement_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1cc0);
            string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SwitchStatement".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        134,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    134,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    134,
                ),
                unique_ptr_1cc0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_SwitchStatement_Test>>(
                        TestFactoryImpl::<RunJSBranchesTest_SwitchStatement_Test>::internal_new_968d6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSBranchesTest_SwitchStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_BlockBreakStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_BlockBreakStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_BlockBreakStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_BlockBreakStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_BlockBreakStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_BlockBreakStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_BlockBreakStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_BlockBreakStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_BlockBreakStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_BlockBreakStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_BlockBreakStatement_Test_vtable {
        destroy: RunJSBranchesTest_BlockBreakStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_BlockBreakStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_BlockBreakStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_BlockBreakStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_BlockBreakStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { L:{ if (a) break L; b=1; } return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7.0)),
        );
    }
}

pub static RunJSBranchesTest_BlockBreakStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_BlockBreakStatement_Test_test_info_() {
    *RunJSBranchesTest_BlockBreakStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c8a);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockBreakStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_1c8a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_BlockBreakStatement_Test>>(
                    TestFactoryImpl::<RunJSBranchesTest_BlockBreakStatement_Test>::internal_new_deb30(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_BlockBreakStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_BlockReturnStatement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_BlockReturnStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_BlockReturnStatement_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_BlockReturnStatement_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_BlockReturnStatement_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_BlockReturnStatement_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_BlockReturnStatement_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_BlockReturnStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_BlockReturnStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_BlockReturnStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_BlockReturnStatement_Test_vtable {
        destroy: RunJSBranchesTest_BlockReturnStatement_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_BlockReturnStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_BlockReturnStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_BlockReturnStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_BlockReturnStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { L:{ if (a) b=1; return b; } })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7.0)),
        );
    }
}

pub static RunJSBranchesTest_BlockReturnStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_BlockReturnStatement_Test_test_info_() {
    *RunJSBranchesTest_BlockReturnStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ea6d_9ea6d);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockReturnStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                167,
            ),
            __Cr_unique_ptr_ea6d_9ea6d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_BlockReturnStatement_Test>>(
                    TestFactoryImpl::<RunJSBranchesTest_BlockReturnStatement_Test>::internal_new_9c0b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_BlockReturnStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedIfConditional_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedIfConditional_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_NestedIfConditional_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_NestedIfConditional_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_NestedIfConditional_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_NestedIfConditional_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_NestedIfConditional_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_NestedIfConditional_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_NestedIfConditional_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_NestedIfConditional_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_NestedIfConditional_Test_vtable {
        destroy: RunJSBranchesTest_NestedIfConditional_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_NestedIfConditional_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_NestedIfConditional_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_NestedIfConditional_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_NestedIfConditional_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { if (a) { b = (b?b:7) + 1; } return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 6.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 5.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunJSBranchesTest_NestedIfConditional_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_NestedIfConditional_Test_test_info_() {
    *RunJSBranchesTest_NestedIfConditional_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_71d9);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedIfConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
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
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_71d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_NestedIfConditional_Test>>(
                    TestFactoryImpl::<RunJSBranchesTest_NestedIfConditional_Test>::internal_new_5448d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_NestedIfConditional_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedIfLogical_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedIfLogical_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_NestedIfLogical_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_NestedIfLogical_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_NestedIfLogical_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_NestedIfLogical_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_NestedIfLogical_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_NestedIfLogical_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_NestedIfLogical_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_NestedIfLogical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_NestedIfLogical_Test_vtable {
        destroy: RunJSBranchesTest_NestedIfLogical_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_NestedIfLogical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_NestedIfLogical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_NestedIfLogical_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_NestedIfLogical_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  if (a || b) { return 1; } else { return 2; }})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
        );
    }
}

pub static RunJSBranchesTest_NestedIfLogical_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_NestedIfLogical_Test_test_info_() {
    *RunJSBranchesTest_NestedIfLogical_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_37bb);
            string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NestedIfLogical".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    184,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    184,
                ),
                unique_ptr_37bb::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_NestedIfLogical_Test>>(
                        TestFactoryImpl::<RunJSBranchesTest_NestedIfLogical_Test>::internal_new_5729e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSBranchesTest_NestedIfLogical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedIfElseFor_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedIfElseFor_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_NestedIfElseFor_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_NestedIfElseFor_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_NestedIfElseFor_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_NestedIfElseFor_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_NestedIfElseFor_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_NestedIfElseFor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_NestedIfElseFor_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_NestedIfElseFor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_NestedIfElseFor_Test_vtable {
        destroy: RunJSBranchesTest_NestedIfElseFor_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_NestedIfElseFor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_NestedIfElseFor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_NestedIfElseFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_NestedIfElseFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {  if (!a) { return b - 3; } else { for (; a < b; a++); }  return a;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 4.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
    }
}

pub static RunJSBranchesTest_NestedIfElseFor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_NestedIfElseFor_Test_test_info_() {
    *RunJSBranchesTest_NestedIfElseFor_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a314);
            string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NestedIfElseFor".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        201,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    201,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    201,
                ),
                unique_ptr_a314::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_NestedIfElseFor_Test>>(
                        TestFactoryImpl::<RunJSBranchesTest_NestedIfElseFor_Test>::internal_new_b7dcc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSBranchesTest_NestedIfElseFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedWhileWhile_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedWhileWhile_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_NestedWhileWhile_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_NestedWhileWhile_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_NestedWhileWhile_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_NestedWhileWhile_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_NestedWhileWhile_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_NestedWhileWhile_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_NestedWhileWhile_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_NestedWhileWhile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_NestedWhileWhile_Test_vtable {
        destroy: RunJSBranchesTest_NestedWhileWhile_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_NestedWhileWhile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_NestedWhileWhile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_NestedWhileWhile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_NestedWhileWhile_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a) {  var i = a; while (false) while(false) return i;  return i;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -1.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 65.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 65.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -1.0)),
        );
    }
}

pub static RunJSBranchesTest_NestedWhileWhile_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_NestedWhileWhile_Test_test_info_() {
    *RunJSBranchesTest_NestedWhileWhile_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_7772_77772);
            string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NestedWhileWhile".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        214,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    214,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                    214,
                ),
                __Cr_unique_ptr_7772_77772::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_NestedWhileWhile_Test>>(
                        TestFactoryImpl::<RunJSBranchesTest_NestedWhileWhile_Test>::internal_new_8f923(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunJSBranchesTest_NestedWhileWhile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedForIf_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedForIf_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_NestedForIf_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_NestedForIf_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_NestedForIf_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_NestedForIf_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_NestedForIf_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_NestedForIf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_NestedForIf_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_NestedForIf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_NestedForIf_Test_vtable {
        destroy: RunJSBranchesTest_NestedForIf_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_NestedForIf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_NestedForIf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_NestedForIf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_NestedForIf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { for (; a > 1; a--) if (b) return 1; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::null(T)),
        );
    }
}

pub static RunJSBranchesTest_NestedForIf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_NestedForIf_Test_test_info_() {
    *RunJSBranchesTest_NestedForIf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_04e7);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedForIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                226,
            ),
            unique_ptr_04e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_NestedForIf_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_NestedForIf_Test,
                >::internal_new_eba6a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_NestedForIf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedForConditional_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_NestedForConditional_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_NestedForConditional_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_NestedForConditional_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_NestedForConditional_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_NestedForConditional_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_NestedForConditional_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_NestedForConditional_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_NestedForConditional_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_NestedForConditional_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_NestedForConditional_Test_vtable {
        destroy: RunJSBranchesTest_NestedForConditional_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_NestedForConditional_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_NestedForConditional_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_NestedForConditional_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_NestedForConditional_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { for (; a > 1; a--) return b ? 1 : 2; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::null(T)),
        );
    }
}

pub static RunJSBranchesTest_NestedForConditional_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_NestedForConditional_Test_test_info_() {
    *RunJSBranchesTest_NestedForConditional_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b422);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedForConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_b422::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_NestedForConditional_Test>>(
                    TestFactoryImpl::<RunJSBranchesTest_NestedForConditional_Test>::internal_new_306c8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_NestedForConditional_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_IfTrue_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_IfTrue_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_IfTrue_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_IfTrue_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_IfTrue_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_IfTrue_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_IfTrue_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_IfTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_IfTrue_Test_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTest_IfTrue_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTest_IfTrue_Test_vtable {
            destroy: RunJSBranchesTest_IfTrue_Test::dtor,
            delete: |p0| unsafe {
                RunJSBranchesTest_IfTrue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSBranchesTest_IfTrue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSBranchesTest_IfTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_IfTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { if (true) return a; return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 55.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 55.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 11.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 666.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 666.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -444.0)),
        );
    }
}

pub static RunJSBranchesTest_IfTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_IfTrue_Test_test_info_() {
    *RunJSBranchesTest_IfTrue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_33e7_633e7);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                244,
            ),
            __Cr_unique_ptr_33e7_633e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_IfTrue_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_IfTrue_Test,
                >::internal_new_43b9a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_IfTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_TernaryTrue_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_TernaryTrue_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_TernaryTrue_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_TernaryTrue_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_TernaryTrue_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_TernaryTrue_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_TernaryTrue_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_TernaryTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_TernaryTrue_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_TernaryTrue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_TernaryTrue_Test_vtable {
        destroy: RunJSBranchesTest_TernaryTrue_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_TernaryTrue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_TernaryTrue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_TernaryTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_TernaryTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return true ? a : b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 77.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 77.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 11.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 111.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 111.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -444.0)),
        );
    }
}

pub static RunJSBranchesTest_TernaryTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_TernaryTrue_Test_test_info_() {
    *RunJSBranchesTest_TernaryTrue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dedc_3dedc);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TernaryTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                252,
            ),
            __Cr_unique_ptr_dedc_3dedc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_TernaryTrue_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_TernaryTrue_Test,
                >::internal_new_c8e68(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_TernaryTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_IfFalse_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_IfFalse_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_IfFalse_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_IfFalse_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_IfFalse_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_IfFalse_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_IfFalse_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_IfFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_IfFalse_Test_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTest_IfFalse_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTest_IfFalse_Test_vtable {
            destroy: RunJSBranchesTest_IfFalse_Test::dtor,
            delete: |p0| unsafe {
                RunJSBranchesTest_IfFalse_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSBranchesTest_IfFalse_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSBranchesTest_IfFalse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_IfFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { if (false) return a; return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 11.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 22.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 11.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -555.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 333.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -555.0)),
        );
    }
}

pub static RunJSBranchesTest_IfFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_IfFalse_Test_test_info_() {
    *RunJSBranchesTest_IfFalse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7207);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                259,
            ),
            unique_ptr_7207::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_IfFalse_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_IfFalse_Test,
                >::internal_new_acf21(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_IfFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_TernaryFalse_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_TernaryFalse_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_TernaryFalse_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_TernaryFalse_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_TernaryFalse_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_TernaryFalse_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_TernaryFalse_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_TernaryFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_TernaryFalse_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_TernaryFalse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_TernaryFalse_Test_vtable {
        destroy: RunJSBranchesTest_TernaryFalse_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_TernaryFalse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_TernaryFalse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_TernaryFalse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_TernaryFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return false ? a : b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 99.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 33.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 99.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -99.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -33.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -99.0)),
        );
    }
}

pub static RunJSBranchesTest_TernaryFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_TernaryFalse_Test_test_info_() {
    *RunJSBranchesTest_TernaryFalse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8039);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TernaryFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_8039::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_TernaryFalse_Test>>(TestFactoryImpl::<
                        RunJSBranchesTest_TernaryFalse_Test,
                    >::internal_new_d4577(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_TernaryFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_WhileTrue_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_WhileTrue_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_WhileTrue_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_WhileTrue_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_WhileTrue_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_WhileTrue_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_WhileTrue_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_WhileTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_WhileTrue_Test_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTest_WhileTrue_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTest_WhileTrue_Test_vtable {
            destroy: RunJSBranchesTest_WhileTrue_Test::dtor,
            delete: |p0| unsafe {
                RunJSBranchesTest_WhileTrue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSBranchesTest_WhileTrue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSBranchesTest_WhileTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_WhileTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { while (true) return a; return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 551.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 551.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 111.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 661.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 661.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -444.0)),
        );
    }
}

pub static RunJSBranchesTest_WhileTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_WhileTrue_Test_test_info_() {
    *RunJSBranchesTest_WhileTrue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ede);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WhileTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_2ede::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_WhileTrue_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_WhileTrue_Test,
                >::internal_new_bc759(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_WhileTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_WhileFalse_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_WhileFalse_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_WhileFalse_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_WhileFalse_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_WhileFalse_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_WhileFalse_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_WhileFalse_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_WhileFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_WhileFalse_Test_VTABLE: rt::Const<
    (rt::VTable<RunJSBranchesTest_WhileFalse_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_WhileFalse_Test_vtable {
        destroy: RunJSBranchesTest_WhileFalse_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_WhileFalse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_WhileFalse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_WhileFalse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_WhileFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { while (false) return a; return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 115.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 551.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 115.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -445.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 661.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -445.0)),
        );
    }
}

pub static RunJSBranchesTest_WhileFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_WhileFalse_Test_test_info_() {
    *RunJSBranchesTest_WhileFalse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7007);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WhileFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                282,
            ),
            unique_ptr_7007::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_WhileFalse_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_WhileFalse_Test,
                >::internal_new_f4b80(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_WhileFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_DoWhileTrue_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_DoWhileTrue_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_DoWhileTrue_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_DoWhileTrue_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_DoWhileTrue_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_DoWhileTrue_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_DoWhileTrue_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_DoWhileTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_DoWhileTrue_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_DoWhileTrue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_DoWhileTrue_Test_vtable {
        destroy: RunJSBranchesTest_DoWhileTrue_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_DoWhileTrue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_DoWhileTrue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_DoWhileTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_DoWhileTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { do { return a; } while (true); return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7551.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7551.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7111.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7661.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 7661.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -7444.0)),
        );
    }
}

pub static RunJSBranchesTest_DoWhileTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_DoWhileTrue_Test_test_info_() {
    *RunJSBranchesTest_DoWhileTrue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8ff);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoWhileTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_d8ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_DoWhileTrue_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_DoWhileTrue_Test,
                >::internal_new_71e54(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_DoWhileTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_DoWhileFalse_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_DoWhileFalse_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_DoWhileFalse_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_DoWhileFalse_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_DoWhileFalse_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_DoWhileFalse_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_DoWhileFalse_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_DoWhileFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_DoWhileFalse_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSBranchesTest_DoWhileFalse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSBranchesTest_DoWhileFalse_Test_vtable {
        destroy: RunJSBranchesTest_DoWhileFalse_Test::dtor,
        delete: |p0| unsafe {
            RunJSBranchesTest_DoWhileFalse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSBranchesTest_DoWhileFalse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSBranchesTest_DoWhileFalse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_DoWhileFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { do { ; } while (false); return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8115.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8551.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8115.0)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -8445.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8661.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, -8445.0)),
        );
    }
}

pub static RunJSBranchesTest_DoWhileFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_DoWhileFalse_Test_test_info_() {
    *RunJSBranchesTest_DoWhileFalse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_275e);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoWhileFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    299,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                299,
            ),
            unique_ptr_275e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_DoWhileFalse_Test>>(TestFactoryImpl::<
                        RunJSBranchesTest_DoWhileFalse_Test,
                    >::internal_new_e03c1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_DoWhileFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_EmptyFor_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSBranchesTest_EmptyFor_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSBranchesTest_EmptyFor_Test),
    pub delete: unsafe fn(*mut RunJSBranchesTest_EmptyFor_Test),
    pub SetUp: unsafe fn(*mut RunJSBranchesTest_EmptyFor_Test),
    pub TearDown: unsafe fn(*mut RunJSBranchesTest_EmptyFor_Test),
    pub TestBody: unsafe fn(*mut RunJSBranchesTest_EmptyFor_Test),
    pub Setup: unsafe fn(*mut RunJSBranchesTest_EmptyFor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSBranchesTest_EmptyFor_Test_VTABLE: rt::Const<(rt::VTable<RunJSBranchesTest_EmptyFor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSBranchesTest_EmptyFor_Test_vtable {
            destroy: RunJSBranchesTest_EmptyFor_Test::dtor,
            delete: |p0| unsafe {
                RunJSBranchesTest_EmptyFor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSBranchesTest_EmptyFor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSBranchesTest_EmptyFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSBranchesTest_EmptyFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { if (a) for(;;) ; return b; })".as_ptr(),
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8126.1)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 8126.1)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1123.1)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 0.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1123.1)),
        );
    }
}

pub static RunJSBranchesTest_EmptyFor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSBranchesTest_EmptyFor_Test_test_info_() {
    *RunJSBranchesTest_EmptyFor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5c2);
        string::ctor_0(t_1.p(), c"RunJSBranchesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    308,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsbranches-unittest.cc".as_ptr(),
                308,
            ),
            unique_ptr_d5c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSBranchesTest_EmptyFor_Test>>(TestFactoryImpl::<
                    RunJSBranchesTest_EmptyFor_Test,
                >::internal_new_ad1c2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSBranchesTest_EmptyFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
