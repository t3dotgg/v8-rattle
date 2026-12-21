// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-stackcheck-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrRunStackCheckTestTerminateAtMethodEntryTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::handles::handles::DirectHandle;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunStackCheckTestTerminateAtMethodEntryTest {
    pub base: TestWithContext,
}

rt::derives!(RunStackCheckTestTerminateAtMethodEntryTest, base: TestWithContext);

impl RunStackCheckTestTerminateAtMethodEntryTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a,b) { return 23; })".p(), 0)
        );
        t.check_call(DirectHandle::from_handle(t.new_number(23.0)));
        t.isolate.stack_guard().request_terminate_execution();
        t.check_throws_with_object(DirectHandle::from_handle(t.undefined()), DirectHandle::from_handle(t.undefined()));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunStackCheckTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateAtMethodEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-stackcheck-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 13)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-stackcheck-unittest.cc".p(), 13), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-stackcheck-unittest.cc".p(), 13), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunStackCheckTestTerminateAtMethodEntryTest>(TestFactoryImpl::<RunStackCheckTestTerminateAtMethodEntryTest>::new_run_stack_check_test_terminate_at_method_entry_test())).0).release().cast())
    };
}

impl RunStackCheckTestTerminateAtMethodEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_STACK_CHECK_TEST_TERMINATE_AT_METHOD_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: RunStackCheckTestTerminateAtMethodEntryTestVtable {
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
