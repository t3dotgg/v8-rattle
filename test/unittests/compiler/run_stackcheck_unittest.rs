// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-stackcheck-unittest.cc

use crate::lib::memory::{UniquePtrRunStackCheckTestTerminateAtMethodEntryTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStackCheckTestTerminateAtMethodEntryTest {
    pub base: TestWithContext,
}

impl RunStackCheckTestTerminateAtMethodEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function(a,b) { return 23; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call(t, DirectHandle::<Object>::from_handle(FunctionTester::new_number(t, 23.0)));
        StackGuard::request_terminate_execution(Isolate::stack_guard((*t).isolate));
        FunctionTester::check_throws_with_b(
            t,
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
            DirectHandle::<Object>::from_handle(FunctionTester::undefined(t)),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunStackCheckTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TerminateAtMethodEntry".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-stackcheck-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 13)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-stackcheck-unittest.cc".as_ptr(), 13), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-stackcheck-unittest.cc".as_ptr(), 13), UniquePtrRunStackCheckTestTerminateAtMethodEntryTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunStackCheckTestTerminateAtMethodEntryTest>, UniquePtrRunStackCheckTestTerminateAtMethodEntryTest>(TestFactoryImpl::<RunStackCheckTestTerminateAtMethodEntryTest>::new_run_stack_check_test_terminate_at_method_entry_test())).0) as *mut TestFactoryBase)
    };
}

impl RunStackCheckTestTerminateAtMethodEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_STACK_CHECK_TEST_TERMINATE_AT_METHOD_ENTRY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStackCheckTestTerminateAtMethodEntryTestVtable {
    pub destroy: unsafe fn(*mut RunStackCheckTestTerminateAtMethodEntryTest),
    pub delete: unsafe fn(*mut RunStackCheckTestTerminateAtMethodEntryTest),
    pub set_up: unsafe fn(*mut RunStackCheckTestTerminateAtMethodEntryTest),
    pub tear_down: unsafe fn(*mut RunStackCheckTestTerminateAtMethodEntryTest),
    pub test_body: unsafe fn(*mut RunStackCheckTestTerminateAtMethodEntryTest),
    pub setup: unsafe fn(*mut RunStackCheckTestTerminateAtMethodEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_STACK_CHECK_TEST_TERMINATE_AT_METHOD_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunStackCheckTestTerminateAtMethodEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunStackCheckTestTerminateAtMethodEntryTestVtable {
        destroy: RunStackCheckTestTerminateAtMethodEntryTest::destroy,
        delete: |p0| unsafe {
            RunStackCheckTestTerminateAtMethodEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunStackCheckTestTerminateAtMethodEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
