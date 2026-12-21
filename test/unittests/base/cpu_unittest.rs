// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/cpu-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrCPUTestFeatureImplicationsTest, UniquePtrCPUTestRequiredFeaturesTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::cpu::cpu::CPU;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUTestFeatureImplicationsTest {
    pub base: Test,
}

rt::derives!(CPUTestFeatureImplicationsTest, base: Test);

impl CPUTestFeatureImplicationsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(cpu = CPU::construct());
        // ia32 and x64 features
        expect_true!(
            !cpu.has_sse() || cpu.has_mmx(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_sse() || cpu.has_mmx()",
            41
        );
        expect_true!(
            !cpu.has_sse2() || cpu.has_sse(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_sse2() || cpu.has_sse()",
            42
        );
        expect_true!(
            !cpu.has_sse3() || cpu.has_sse2(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_sse3() || cpu.has_sse2()",
            43
        );
        expect_true!(
            !cpu.has_ssse3() || cpu.has_sse3(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_ssse3() || cpu.has_sse3()",
            44
        );
        expect_true!(
            !cpu.has_sse41() || cpu.has_sse3(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_sse41() || cpu.has_sse3()",
            45
        );
        expect_true!(
            !cpu.has_sse42() || cpu.has_sse41(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_sse42() || cpu.has_sse41()",
            46
        );
        expect_true!(
            !cpu.has_avx() || cpu.has_sse2(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_avx() || cpu.has_sse2()",
            47
        );
        expect_true!(
            !cpu.has_fma3() || cpu.has_avx(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_fma3() || cpu.has_avx()",
            48
        );
        expect_true!(
            !cpu.has_avx2() || cpu.has_avx(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_avx2() || cpu.has_avx()",
            49
        );
        expect_true!(
            !cpu.has_avx10_1() || cpu.has_avx2(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_avx10_1() || cpu.has_avx2()",
            50
        );
        // arm features
        expect_true_2!(
            !cpu.has_vfp3_d32() || cpu.has_vfp3(),
            c"../../test/unittests/base/cpu-unittest.cc",
            c"!cpu.has_vfp3_d32() || cpu.has_vfp3()",
            53
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CPUTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FeatureImplications".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/cpu-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    37,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/cpu-unittest.cc".p(), 37),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/cpu-unittest.cc".p(), 37),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCPUTestFeatureImplicationsTest>(
                    TestFactoryImpl::<CPUTestFeatureImplicationsTest>::new_cpu_test_feature_implications_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CPUTestFeatureImplicationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CPU_TEST_FEATURE_IMPLICATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUTestFeatureImplicationsTestVtable {
    pub destroy: unsafe fn(*mut CPUTestFeatureImplicationsTest),
    pub delete: unsafe fn(*mut CPUTestFeatureImplicationsTest),
    pub set_up: unsafe fn(*mut CPUTestFeatureImplicationsTest),
    pub tear_down: unsafe fn(*mut CPUTestFeatureImplicationsTest),
    pub test_body: unsafe fn(*mut CPUTestFeatureImplicationsTest),
    pub setup: unsafe fn(*mut CPUTestFeatureImplicationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPU_TEST_FEATURE_IMPLICATIONS_TEST_VTABLE: rt::Const<(rt::VTable<CPUTestFeatureImplicationsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CPUTestFeatureImplicationsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUTestRequiredFeaturesTest {
    pub base: Test,
}

rt::derives!(CPUTestRequiredFeaturesTest, base: Test);

impl CPUTestRequiredFeaturesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(cpu = CPU::construct());
        expect_true!(cpu.has_fpu(), c"../../test/unittests/base/cpu-unittest.cc", c"cpu.has_fpu()", 70);
        expect_true!(cpu.has_cmov(), c"../../test/unittests/base/cpu-unittest.cc", c"cpu.has_cmov()", 71);
        expect_true!(cpu.has_mmx(), c"../../test/unittests/base/cpu-unittest.cc", c"cpu.has_mmx()", 72);
        expect_true!(cpu.has_sse(), c"../../test/unittests/base/cpu-unittest.cc", c"cpu.has_sse()", 73);
        expect_true_2!(cpu.has_sse2(), c"../../test/unittests/base/cpu-unittest.cc", c"cpu.has_sse2()", 74);
    }
}

pub static CPU_TEST_REQUIRED_FEATURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_cpu_test_required_features_test_test_info() {
    *CPU_TEST_REQUIRED_FEATURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CPUTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RequiredFeatures".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/cpu-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    57,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/cpu-unittest.cc".p(), 57),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/cpu-unittest.cc".p(), 57),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCPUTestRequiredFeaturesTest>(
                    TestFactoryImpl::<CPUTestRequiredFeaturesTest>::new_cpu_test_required_features_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CPUTestRequiredFeaturesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CPU_TEST_REQUIRED_FEATURES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUTestRequiredFeaturesTestVtable {
    pub destroy: unsafe fn(*mut CPUTestRequiredFeaturesTest),
    pub delete: unsafe fn(*mut CPUTestRequiredFeaturesTest),
    pub set_up: unsafe fn(*mut CPUTestRequiredFeaturesTest),
    pub tear_down: unsafe fn(*mut CPUTestRequiredFeaturesTest),
    pub test_body: unsafe fn(*mut CPUTestRequiredFeaturesTest),
    pub setup: unsafe fn(*mut CPUTestRequiredFeaturesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPU_TEST_REQUIRED_FEATURES_TEST_VTABLE: rt::Const<(rt::VTable<CPUTestRequiredFeaturesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CPUTestRequiredFeaturesTestVtable {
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
