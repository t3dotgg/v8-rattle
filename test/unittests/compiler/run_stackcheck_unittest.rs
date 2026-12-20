// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-stackcheck-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_4041};
use crate::lib::string::string;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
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
pub struct RunStackCheckTest_TerminateAtMethodEntry_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStackCheckTest_TerminateAtMethodEntry_Test_vtable {
    pub destroy: unsafe fn(*mut RunStackCheckTest_TerminateAtMethodEntry_Test),
    pub delete: unsafe fn(*mut RunStackCheckTest_TerminateAtMethodEntry_Test),
    pub SetUp: unsafe fn(*mut RunStackCheckTest_TerminateAtMethodEntry_Test),
    pub TearDown: unsafe fn(*mut RunStackCheckTest_TerminateAtMethodEntry_Test),
    pub TestBody: unsafe fn(*mut RunStackCheckTest_TerminateAtMethodEntry_Test),
    pub Setup: unsafe fn(*mut RunStackCheckTest_TerminateAtMethodEntry_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunStackCheckTest_TerminateAtMethodEntry_Test_VTABLE: rt::Const<(
    rt::VTable<RunStackCheckTest_TerminateAtMethodEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunStackCheckTest_TerminateAtMethodEntry_Test_vtable {
        destroy: RunStackCheckTest_TerminateAtMethodEntry_Test::dtor,
        delete: |p0| unsafe {
            RunStackCheckTest_TerminateAtMethodEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunStackCheckTest_TerminateAtMethodEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunStackCheckTest_TerminateAtMethodEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunStackCheckTest_TerminateAtMethodEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { return 23; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
        );
        StackGuard::RequestTerminateExecution(Isolate::stack_guard((*T).isolate));
        FunctionTester::CheckThrows_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
    }
}

pub static RunStackCheckTest_TerminateAtMethodEntry_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunStackCheckTest_TerminateAtMethodEntry_Test_test_info_() {
    *RunStackCheckTest_TerminateAtMethodEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4041);
        string::ctor_0(t_1.p(), c"RunStackCheckTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateAtMethodEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-stackcheck-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-stackcheck-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-stackcheck-unittest.cc".as_ptr(),
                13,
            ),
            unique_ptr_4041::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunStackCheckTest_TerminateAtMethodEntry_Test>>(
                    TestFactoryImpl::<RunStackCheckTest_TerminateAtMethodEntry_Test>::internal_new_14bec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunStackCheckTest_TerminateAtMethodEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
