// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-violation-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_42cc, unique_ptr_DeathTest};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test),
    pub delete: unsafe fn(*mut SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test),
    pub SetUp: unsafe fn(*mut SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test),
    pub TearDown: unsafe fn(*mut SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test),
    pub TestBody: unsafe fn(*mut SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test),
    pub Setup: unsafe fn(
        *mut SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_VTABLE: rt::Const<(
    rt::VTable<SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_vtable {
        destroy: SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test::dtor,
        delete: |p0| unsafe {
            SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // We expect the process to abort_with_sandbox_violation when executing
        // invalid bytecode in the interpreter as that can be a symptom of bytecode
        // corruption (or similar), which can allow breaking out of the sandbox.
        //
        // For this test we create a function with valid bytecode, then corrupt it to
        // test that we detect this correctly.
        let script: *const i8 = c"function f() { return 42; }; f(); f".as_ptr();
        let func = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let i_isolate = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>);
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(func.internal_op_arrow_const_e867b().op_arrow()),
            i_isolate,
        );
        rt::check!(
            SharedFunctionInfo::HasBytecodeArray(shared.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"shared->HasBytecodeArray()"
        );
        let bytecode_array = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared.internal_op_arrow_const_e867b().op_arrow(), i_isolate),
            i_isolate,
        );
        let bytecode = BytecodeArray::GetFirstBytecodeAddress(bytecode_array.internal_op_arrow_const_e867b().op_arrow())
            as *mut u8;
        *bytecode.add(0) = 0xFF;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"RunJS(\"f()\")".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"V8 sandbox violation detected!".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(),
                        39,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
                                    Object,
                                    WithDefaultPlatformMixin<Test>,
                                    0,
                                >(
                                    this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                                    c"f()".as_ptr(),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(),
                        39,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_test_info_() {
    *SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_42cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxViolationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SandboxViolationOnInvalidBytecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(),
                19,
            ),
            unique_ptr_42cc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test>,
                >(TestFactoryImpl::<
                    SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test,
                >::internal_new_9f9b2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxViolationTest_SandboxViolationOnInvalidBytecode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
