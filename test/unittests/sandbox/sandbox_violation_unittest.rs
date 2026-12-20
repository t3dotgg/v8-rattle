// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-violation-unittest.cc

use crate::lib::memory::{
    UniquePtrSandboxViolationTestSandboxViolationOnInvalidBytecodeTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxViolationTestSandboxViolationOnInvalidBytecodeTest {
    pub base: TestWithNativeContext,
}

impl SandboxViolationTestSandboxViolationOnInvalidBytecodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // We expect the process to abort_with_sandbox_violation when executing
        // invalid bytecode in the interpreter as that can be a symptom of bytecode
        // corruption (or similar), which can allow breaking out of the sandbox.
        //
        // For this test we create a function with valid bytecode, then corrupt it to
        // test that we detect this correctly.
        let script: *const i8 = c"function f() { return 42; }; f(); f".as_ptr();
        let func = TestWithNativeContext::run_js_js_function(this as *mut TestWithNativeContext, script);
        let i_isolate = TestWithNativeContext::isolate(this as *const TestWithNativeContext);
        let shared = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(func.arrow().arrow()), i_isolate);
        check!(SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow()), c"shared->HasBytecodeArray()");
        let bytecode_array = Handle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow(), i_isolate),
            i_isolate,
        );
        let bytecode = BytecodeArray::get_first_bytecode_address(bytecode_array.arrow().arrow()) as *mut u8;
        *bytecode.add(0) = 0xFF;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"RunJS(\"f()\")".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"V8 sandbox violation detected!".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"f()".as_ptr());
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(),
                        39,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SandboxViolationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SandboxViolationOnInvalidBytecode".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 19)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(), 19), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".as_ptr(), 19), UniquePtrSandboxViolationTestSandboxViolationOnInvalidBytecodeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SandboxViolationTestSandboxViolationOnInvalidBytecodeTest>, UniquePtrSandboxViolationTestSandboxViolationOnInvalidBytecodeTest>(TestFactoryImpl::<SandboxViolationTestSandboxViolationOnInvalidBytecodeTest>::new_sandbox_violation_test_sandbox_violation_on_invalid_bytecode_test())).0) as *mut TestFactoryBase)
    };
}

impl SandboxViolationTestSandboxViolationOnInvalidBytecodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            rt::table!(SANDBOX_VIOLATION_TEST_SANDBOX_VIOLATION_ON_INVALID_BYTECODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxViolationTestSandboxViolationOnInvalidBytecodeTestVtable {
    pub destroy: unsafe fn(*mut SandboxViolationTestSandboxViolationOnInvalidBytecodeTest),
    pub delete: unsafe fn(*mut SandboxViolationTestSandboxViolationOnInvalidBytecodeTest),
    pub set_up: unsafe fn(*mut SandboxViolationTestSandboxViolationOnInvalidBytecodeTest),
    pub tear_down: unsafe fn(*mut SandboxViolationTestSandboxViolationOnInvalidBytecodeTest),
    pub test_body: unsafe fn(*mut SandboxViolationTestSandboxViolationOnInvalidBytecodeTest),
    pub setup:
        unsafe fn(*mut SandboxViolationTestSandboxViolationOnInvalidBytecodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_VIOLATION_TEST_SANDBOX_VIOLATION_ON_INVALID_BYTECODE_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxViolationTestSandboxViolationOnInvalidBytecodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxViolationTestSandboxViolationOnInvalidBytecodeTestVtable {
        destroy: SandboxViolationTestSandboxViolationOnInvalidBytecodeTest::destroy,
        delete: |p0| unsafe {
            SandboxViolationTestSandboxViolationOnInvalidBytecodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SandboxViolationTestSandboxViolationOnInvalidBytecodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
