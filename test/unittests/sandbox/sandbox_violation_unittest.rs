// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-violation-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrSandboxViolationTestSandboxViolationOnInvalidBytecodeTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::handles::handles::Handle_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::assert_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxViolationTestSandboxViolationOnInvalidBytecodeTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SandboxViolationTestSandboxViolationOnInvalidBytecodeTest, base: TestWithNativeContext);

impl SandboxViolationTestSandboxViolationOnInvalidBytecodeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // We expect the process to abort_with_sandbox_violation when executing
        // invalid bytecode in the interpreter as that can be a symptom of bytecode
        // corruption (or similar), which can allow breaking out of the sandbox.
        //
        // For this test we create a function with valid bytecode, then corrupt it to
        // test that we detect this correctly.
        let script = c"function f() { return 42; }; f(); f".p();
        let func = self.run_js_js_function(script);
        let i_isolate = self.isolate();
        let shared = Handle_2::with_object(func.shared(), i_isolate);
        check!(shared.has_bytecode_array(), c"shared->HasBytecodeArray()");
        let bytecode_array = Handle_2::with_object(shared.get_bytecode_array_isolate(i_isolate), i_isolate);
        let bytecode = Ptr::new(bytecode_array.get_first_bytecode_address() as *mut u8);
        *bytecode.add(0).m() = 0xFF;
        assert_death_if_supported!(
            self.run_js(c"f()".p()),
            c"V8 sandbox violation detected!".p(),
            jump,
            c"RunJS(\"f()\")",
            c"../../test/unittests/sandbox/sandbox-violation-unittest.cc",
            39
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SandboxViolationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SandboxViolationOnInvalidBytecode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 19)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".p(), 19), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-violation-unittest.cc".p(), 19), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSandboxViolationTestSandboxViolationOnInvalidBytecodeTest>(TestFactoryImpl::<SandboxViolationTestSandboxViolationOnInvalidBytecodeTest>::new_sandbox_violation_test_sandbox_violation_on_invalid_bytecode_test())).0).release().cast())
    };
}

impl SandboxViolationTestSandboxViolationOnInvalidBytecodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SANDBOX_VIOLATION_TEST_SANDBOX_VIOLATION_ON_INVALID_BYTECODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: SandboxViolationTestSandboxViolationOnInvalidBytecodeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
