// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-unwinding-info-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_74fc};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::flags::flags::{FlagList, FlagValue, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithPlatform;
use crate::test_::unittests::test_utils::{IsolateWithContextWrapper, WithDefaultPlatformMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunUnwindingInfoTest_RunUnwindingInfo_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunUnwindingInfoTest_RunUnwindingInfo_Test_vtable {
    pub destroy: unsafe fn(*mut RunUnwindingInfoTest_RunUnwindingInfo_Test),
    pub delete: unsafe fn(*mut RunUnwindingInfoTest_RunUnwindingInfo_Test),
    pub SetUp: unsafe fn(*mut RunUnwindingInfoTest_RunUnwindingInfo_Test),
    pub TearDown: unsafe fn(*mut RunUnwindingInfoTest_RunUnwindingInfo_Test),
    pub TestBody: unsafe fn(*mut RunUnwindingInfoTest_RunUnwindingInfo_Test),
    pub Setup: unsafe fn(*mut RunUnwindingInfoTest_RunUnwindingInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunUnwindingInfoTest_RunUnwindingInfo_Test_VTABLE: rt::Const<(
    rt::VTable<RunUnwindingInfoTest_RunUnwindingInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunUnwindingInfoTest_RunUnwindingInfo_Test_vtable {
        destroy: RunUnwindingInfoTest_RunUnwindingInfo_Test::dtor,
        delete: |p0| unsafe {
            RunUnwindingInfoTest_RunUnwindingInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunUnwindingInfoTest_RunUnwindingInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunUnwindingInfoTest_RunUnwindingInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const RunUnwindingInfoTest_RunUnwindingInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).perf_prof_unwinding_info, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).jit_fuzzing, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_recompilation, false);
        FlagList::EnforceFlagImplications();
        rt::local!(isolate_wrapper, IsolateWithContextWrapper);
        IsolateWithContextWrapper::ctor(isolate_wrapper);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let i_isolate = IsolateWithContextWrapper::isolate(isolate_wrapper);
        rt::local!(tester, FunctionTester);
        FunctionTester::ctor(
            tester,
            i_isolate,
            c"(function (x) {\n  function f(x) { return x*x; }\n  return x > 0 ? x+1 : f(x);\n})".as_ptr(),
            0,
        );
        for _ in 0..500i32 {
            FunctionTester::Call_Handle_Object(tester, FunctionTester::NewNumber(tester, -1.0));
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Code::has_unwinding_info(
                    JSFunction::code(
                        (*tester).function.internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(i_isolate),
                    )
                    .op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tester.function->code(i_isolate)->has_unwinding_info()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static RunUnwindingInfoTest_RunUnwindingInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunUnwindingInfoTest_RunUnwindingInfo_Test_test_info_() {
    *RunUnwindingInfoTest_RunUnwindingInfo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_74fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunUnwindingInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunUnwindingInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_74fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunUnwindingInfoTest_RunUnwindingInfo_Test>>(
                    TestFactoryImpl::<RunUnwindingInfoTest_RunUnwindingInfo_Test>::internal_new_023fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunUnwindingInfoTest_RunUnwindingInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}
