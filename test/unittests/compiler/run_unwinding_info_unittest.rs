// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-unwinding-info-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrRunUnwindingInfoTestRunUnwindingInfoTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::flags::flags::{FlagList, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_platform_with_default_platform_mixin;
use crate::test_::unittests::test_utils::{IsolateWithContextWrapper, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunUnwindingInfoTestRunUnwindingInfoTest {
    pub base: TestWithPlatform,
}

rt::derives!(RunUnwindingInfoTestRunUnwindingInfoTest, base: TestWithPlatform);

impl RunUnwindingInfoTestRunUnwindingInfoTest {
    pub unsafe fn test_body(&self) {
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.perf_prof_unwinding_info.set(true);
        V8_FLAGS.jit_fuzzing.set(true);
        V8_FLAGS.concurrent_recompilation.set(false);
        FlagList::enforce_flag_implications();
        rt::object!(isolate_wrapper = IsolateWithContextWrapper::construct());
        let i_isolate = isolate_wrapper.isolate();
        rt::local!(
            tester = FunctionTester::construct(
                i_isolate,
                c"(function (x) {\n  function f(x) { return x*x; }\n  return x > 0 ? x+1 : f(x);\n})".p(),
                0
            )
        );
        for _ in 0..500i32 {
            tester.call_with_arg1_object_handle(tester.new_number(-1.0));
        }
        expect_true_2!(
            tester.function.code(IsolateForSandbox::from_isolate(i_isolate)).has_unwinding_info(),
            c"../../test/unittests/compiler/run-unwinding-info-unittest.cc",
            c"tester.function->code(i_isolate)->has_unwinding_info()",
            43
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunUnwindingInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunUnwindingInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".p(), 23), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunUnwindingInfoTestRunUnwindingInfoTest>(TestFactoryImpl::<RunUnwindingInfoTestRunUnwindingInfoTest>::new_run_unwinding_info_test_run_unwinding_info_test())).0).release().cast())
    };
}

impl RunUnwindingInfoTestRunUnwindingInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RUN_UNWINDING_INFO_TEST_RUN_UNWINDING_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunUnwindingInfoTestRunUnwindingInfoTestVtable {
    pub destroy: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub delete: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub set_up: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub tear_down: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub test_body: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub setup: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_UNWINDING_INFO_TEST_RUN_UNWINDING_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunUnwindingInfoTestRunUnwindingInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunUnwindingInfoTestRunUnwindingInfoTestVtable {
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
