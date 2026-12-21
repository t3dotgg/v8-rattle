// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-unittest.cc

use std::ptr;
use crate::include::v8_platform;
use crate::include::v8_internal::{GB, NULL_ADDRESS_STATIC, SANDBOX_GUARD_REGION_SIZE, SANDBOX_SIZE};
use crate::include::v8_platform::PagePermissions;
use crate::lib::memory::{
    UniquePtrSandboxTestContainsTest, UniquePtrSandboxTestInitializationTest,
    UniquePtrSandboxTestInitializationWithSizeTest, UniquePtrSandboxTestPageAllocationTest,
    UniquePtrSandboxTestPartiallyReservedSandboxTest, UniquePtrSandboxTestSandboxNameTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional_2};
use crate::lib::string::{string, strstr};
use crate::lib::vector::vector;
use crate::src::base::platform::platform_linux::SignalSafeMapsParser;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::src::sandbox::sandbox::{SANDBOX_ADDRESS_SPACE_NAME, Sandbox};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sandbox_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_false, expect_false_2, expect_gt_2,
    expect_ne_3, expect_true, expect_true_2, gtest_skip,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{FLAGS_GTEST_RANDOM_SEED, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest {
    pub base: TestWithPlatform,
}

rt::derives!(SandboxTest, base: TestWithPlatform);

impl SandboxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SANDBOX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestVtable {
    pub destroy: unsafe fn(*mut SandboxTest),
    pub delete: unsafe fn(*mut SandboxTest),
    pub set_up: unsafe fn(*mut SandboxTest),
    pub tear_down: unsafe fn(*mut SandboxTest),
    pub test_body: unsafe fn(*mut SandboxTest),
    pub setup: unsafe fn(*mut SandboxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SandboxTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationTest {
    pub base: SandboxTest,
}

rt::derives!(SandboxTestInitializationTest, base: SandboxTest);

impl SandboxTestInitializationTest {
    pub unsafe fn test_body(&self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        expect_false!(
            sandbox.is_initialized(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_initialized()",
            30
        );
        expect_false!(
            sandbox.is_partially_reserved(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_partially_reserved()",
            31
        );
        expect_eq!(
            Ptr::to(&mut sandbox.size()),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"sandbox.size()",
            c"0UL",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            32
        );
        sandbox.initialize(self.platform(), vas.base.base.p());
        expect_true!(
            sandbox.is_initialized(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_initialized()",
            36
        );
        expect_ne_3!(
            Ptr::to(&mut sandbox.base()),
            Ptr::to(&mut 0),
            c"sandbox.base()",
            c"0UL",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            37
        );
        expect_gt_2!(
            Ptr::to(&mut sandbox.size()),
            Ptr::to(&mut 0),
            c"sandbox.size()",
            c"0UL",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            38
        );
        sandbox.tear_down();
        expect_false_2!(
            sandbox.is_initialized(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_initialized()",
            42
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SandboxTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Initialization".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    25,
                ))
                .0,
            ),
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                25,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                25,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSandboxTestInitializationTest>(
                    TestFactoryImpl::<SandboxTestInitializationTest>::new_sandbox_test_initialization_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SandboxTestInitializationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SandboxTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SANDBOX_TEST_INITIALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SandboxTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestInitializationTest),
    pub delete: unsafe fn(*mut SandboxTestInitializationTest),
    pub set_up: unsafe fn(*mut SandboxTestInitializationTest),
    pub tear_down: unsafe fn(*mut SandboxTestInitializationTest),
    pub test_body: unsafe fn(*mut SandboxTestInitializationTest),
    pub setup: unsafe fn(*mut SandboxTestInitializationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_INITIALIZATION_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestInitializationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SandboxTestInitializationTestVtable {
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
pub struct SandboxTestInitializationWithSizeTest {
    pub base: SandboxTest,
}

rt::derives!(SandboxTestInitializationWithSizeTest, base: SandboxTest);

impl SandboxTestInitializationWithSizeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        // This test only works if virtual memory subspaces can be allocated.
        if !vas.can_allocate_subspaces() {
            return;
        }
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        let size = (8 * GB as u64) as usize;
        let use_guard_regions = false;
        sandbox.initialize_with_size(self.platform(), vas.base.base.p(), size, use_guard_regions);
        expect_true!(
            sandbox.is_initialized(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_initialized()",
            55
        );
        expect_false!(
            sandbox.is_partially_reserved(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_partially_reserved()",
            56
        );
        expect_eq!(
            Ptr::to(&mut sandbox.size()),
            size.p(),
            usize,
            usize,
            c"sandbox.size()",
            c"size",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            57
        );
        sandbox.tear_down();
    }
}

pub static SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_initialization_with_size_test_test_info() {
    *SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SandboxTest".p(), rt::zeroed!(allocator<i8>))).0), c"InitializationWithSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/sandbox-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 45)).0), get_type_id_sandbox_test(), SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".p(), 45), SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".p(), 45), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSandboxTestInitializationWithSizeTest>(TestFactoryImpl::<SandboxTestInitializationWithSizeTest>::new_sandbox_test_initialization_with_size_test())).0).release().cast())
    };
}

impl SandboxTestInitializationWithSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SandboxTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SandboxTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestInitializationWithSizeTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub delete: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub set_up: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub tear_down: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub test_body: unsafe fn(*mut SandboxTestInitializationWithSizeTest),
    pub setup: unsafe fn(*mut SandboxTestInitializationWithSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_INITIALIZATION_WITH_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxTestInitializationWithSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SandboxTestInitializationWithSizeTestVtable {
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
pub struct SandboxTestPartiallyReservedSandboxTest {
    pub base: SandboxTest,
}

rt::derives!(SandboxTestPartiallyReservedSandboxTest, base: SandboxTest);

impl SandboxTestPartiallyReservedSandboxTest {
    pub unsafe fn test_body(&self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        // Total size of the sandbox.
        let size = SANDBOX_SIZE;
        // Size of the virtual memory that is actually reserved at the start of the
        // sandbox.
        let reserved_size: usize = 2usize.wrapping_mul(vas.allocation_granularity());
        expect_true!(
            sandbox.initialize_as_partially_reserved_sandbox(self.platform(), vas.base.base.p(), size, reserved_size),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.InitializeAsPartiallyReservedSandbox( platform(), &vas, size, reserved_size)",
            71
        );
        expect_true!(
            sandbox.is_initialized(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_initialized()",
            73
        );
        expect_true!(
            sandbox.is_partially_reserved(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_partially_reserved()",
            74
        );
        expect_ne_3!(
            Ptr::to(&mut sandbox.base()),
            Ptr::to(&mut 0),
            c"sandbox.base()",
            c"0UL",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            75
        );
        expect_eq!(
            Ptr::to(&mut sandbox.size()),
            size.p(),
            usize,
            usize,
            c"sandbox.size()",
            c"size",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            76
        );
        expect_eq!(
            Ptr::to(&mut sandbox.reservation_size()),
            reserved_size.p(),
            usize,
            usize,
            c"sandbox.reservation_size()",
            c"reserved_size",
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            77
        );
        expect_false!(
            sandbox.reservation_contains(sandbox.base().wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(sandbox.base() - 1)",
            79
        );
        expect_true!(
            sandbox.reservation_contains(sandbox.base()),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(sandbox.base())",
            80
        );
        expect_true!(
            sandbox.reservation_contains(sandbox.base().wrapping_add(reserved_size).wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(sandbox.base() + reserved_size - 1)",
            81
        );
        expect_false!(
            sandbox.reservation_contains(sandbox.base().wrapping_add(reserved_size)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(sandbox.base() + reserved_size)",
            82
        );
        sandbox.tear_down();
        expect_false_2!(
            sandbox.is_initialized(),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.is_initialized()",
            86
        );
    }
}

pub static SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_partially_reserved_sandbox_test_test_info() {
    *SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SandboxTest".p(), rt::zeroed!(allocator<i8>))).0), c"PartiallyReservedSandbox".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/sandbox-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_sandbox_test(), SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".p(), 62), SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSandboxTestPartiallyReservedSandboxTest>(TestFactoryImpl::<SandboxTestPartiallyReservedSandboxTest>::new_sandbox_test_partially_reserved_sandbox_test())).0).release().cast())
    };
}

impl SandboxTestPartiallyReservedSandboxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SandboxTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SandboxTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestPartiallyReservedSandboxTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub delete: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub set_up: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub tear_down: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub test_body: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest),
    pub setup: unsafe fn(*mut SandboxTestPartiallyReservedSandboxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_PARTIALLY_RESERVED_SANDBOX_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxTestPartiallyReservedSandboxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SandboxTestPartiallyReservedSandboxTestVtable {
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
pub struct SandboxTestContainsTest {
    pub base: SandboxTest,
}

rt::derives!(SandboxTestContainsTest, base: SandboxTest);

impl SandboxTestContainsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        sandbox.initialize(self.platform(), vas.base.base.p());
        if sandbox.is_partially_reserved() {
            // If we couldn't create a "full" sandbox, this test will fail, so skip it.
            sandbox.tear_down();
            return;
        }
        let base = sandbox.base();
        let size = sandbox.size();
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        expect_true!(
            sandbox.contains(base),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.Contains(base)",
            105
        );
        expect_true!(
            sandbox.contains(base.wrapping_add(size).wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.Contains(base + size - 1)",
            106
        );
        expect_true!(
            sandbox.reservation_contains(base),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base)",
            108
        );
        expect_true!(
            sandbox.reservation_contains(base.wrapping_add(size).wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base + size - 1)",
            109
        );
        for _ in 0..10i32 {
            let offset: usize = rt::rem(rng.next_int64() as usize, size);
            expect_true!(
                sandbox.contains(base.wrapping_add(offset)),
                c"../../test/unittests/sandbox/sandbox-unittest.cc",
                c"sandbox.Contains(base + offset)",
                113
            );
            expect_true_2!(
                sandbox.reservation_contains(base.wrapping_add(offset)),
                c"../../test/unittests/sandbox/sandbox-unittest.cc",
                c"sandbox.ReservationContains(base + offset)",
                114
            );
        }
        expect_false!(
            sandbox.contains(base.wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.Contains(base - 1)",
            117
        );
        expect_false!(
            sandbox.contains(base.wrapping_add(size)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.Contains(base + size)",
            118
        );
        // reservation_contains also takes the guard regions into account.
        expect_true!(
            sandbox.reservation_contains(base.wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base - 1)",
            121
        );
        expect_true!(
            sandbox.reservation_contains(base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base - kSandboxGuardRegionSize)",
            122
        );
        expect_true!(
            sandbox.reservation_contains(base.wrapping_add(size)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base + size)",
            123
        );
        expect_false!(
            sandbox.reservation_contains(base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE).wrapping_sub(1)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base - kSandboxGuardRegionSize - 1)",
            124
        );
        expect_false!(
            sandbox.reservation_contains(base.wrapping_add(size).wrapping_add(SANDBOX_GUARD_REGION_SIZE)),
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"sandbox.ReservationContains(base + size + kSandboxGuardRegionSize)",
            126
        );
        for _ in 0..10i32 {
            let addr = rng.next_int64() as usize;
            if addr < base || addr >= base.wrapping_add(size) {
                expect_false_2!(
                    sandbox.contains(addr),
                    c"../../test/unittests/sandbox/sandbox-unittest.cc",
                    c"sandbox.Contains(addr)",
                    131
                );
            }
            if addr < base.wrapping_sub(SANDBOX_GUARD_REGION_SIZE)
                || addr >= base.wrapping_add(size).wrapping_add(SANDBOX_GUARD_REGION_SIZE)
            {
                expect_false_2!(
                    sandbox.reservation_contains(addr),
                    c"../../test/unittests/sandbox/sandbox-unittest.cc",
                    c"sandbox.ReservationContains(addr)",
                    135
                );
            }
        }
        sandbox.tear_down();
    }
}

pub static SANDBOX_TEST_CONTAINS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_contains_test_test_info() {
    *SANDBOX_TEST_CONTAINS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SandboxTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Contains".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    89,
                ))
                .0,
            ),
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                89,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                89,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSandboxTestContainsTest>(TestFactoryImpl::<
                    SandboxTestContainsTest,
                >::new_sandbox_test_contains_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SandboxTestContainsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SandboxTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SANDBOX_TEST_CONTAINS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SandboxTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestContainsTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestContainsTest),
    pub delete: unsafe fn(*mut SandboxTestContainsTest),
    pub set_up: unsafe fn(*mut SandboxTestContainsTest),
    pub tear_down: unsafe fn(*mut SandboxTestContainsTest),
    pub test_body: unsafe fn(*mut SandboxTestContainsTest),
    pub setup: unsafe fn(*mut SandboxTestContainsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_CONTAINS_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestContainsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SandboxTestContainsTestVtable {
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
pub struct SandboxTestPageAllocationTest {
    pub base: SandboxTest,
}

rt::derives!(SandboxTestPageAllocationTest, base: SandboxTest);

impl SandboxTestPageAllocationTest {
    pub unsafe fn test_body(&self) {
        rt::local!(root_vas = VirtualAddressSpace::construct());
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        sandbox.initialize(self.platform(), root_vas.base.base.p());
        let num_allocations = rt::len(ALLOCATIN_SIZES_IN_PAGES.p()) as i32;
        let vas = sandbox.address_space();
        let allocation_granularity = vas.allocation_granularity();
        rt::scoped!(vector<usize, allocator<usize>>, allocations = vector::<usize, allocator<usize>>::new());
        for i in 0..num_allocations {
            let length =
                allocation_granularity.wrapping_mul(*ALLOCATIN_SIZES_IN_PAGES.p().cast::<usize>().offset(i as isize));
            let alignment = allocation_granularity;
            let ptr = vas.allocate_pages(
                v8_platform::VirtualAddressSpace::NO_HINT,
                length,
                alignment,
                PagePermissions::NoAccess,
            );
            expect_ne_3!(
                ptr.p(),
                NULL_ADDRESS_STATIC.p(),
                c"ptr",
                c"kNullAddress",
                c"../../test/unittests/sandbox/sandbox-unittest.cc",
                158
            );
            expect_true!(
                sandbox.contains(ptr),
                c"../../test/unittests/sandbox/sandbox-unittest.cc",
                c"sandbox.Contains(ptr)",
                159
            );
            allocations.push_back_copy_usize_2(ptr);
        }
        for i in 0..num_allocations {
            let length =
                allocation_granularity.wrapping_mul(*ALLOCATIN_SIZES_IN_PAGES.p().cast::<usize>().offset(i as isize));
            vas.free_pages(*allocations.index_mut(i as usize), length);
        }
        sandbox.tear_down();
    }
}

pub static SANDBOX_TEST_PAGE_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_page_allocation_test_test_info() {
    *SANDBOX_TEST_PAGE_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SandboxTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PageAllocation".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    142,
                ))
                .0,
            ),
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                142,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                142,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSandboxTestPageAllocationTest>(
                    TestFactoryImpl::<SandboxTestPageAllocationTest>::new_sandbox_test_page_allocation_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static ALLOCATIN_SIZES_IN_PAGES: rt::Const<[usize; 9]> = rt::Const::new([1, 1, 2, 3, 5, 8, 13, 21, 34]);

impl SandboxTestPageAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SandboxTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SANDBOX_TEST_PAGE_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SandboxTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestPageAllocationTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub delete: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub set_up: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub tear_down: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub test_body: unsafe fn(*mut SandboxTestPageAllocationTest),
    pub setup: unsafe fn(*mut SandboxTestPageAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_PAGE_ALLOCATION_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestPageAllocationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SandboxTestPageAllocationTestVtable {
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
pub struct SandboxTestSandboxNameTest {
    pub base: SandboxTest,
}

rt::derives!(SandboxTestSandboxNameTest, base: SandboxTest);

impl SandboxTestSandboxNameTest {
    pub unsafe fn test_body(&self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        // This test only works if virtual memory subspaces can be allocated.
        if !vas.can_allocate_subspaces() {
            gtest_skip!(c"../../test/unittests/sandbox/sandbox-unittest.cc", 175);
        }
        rt::scoped!(Sandbox, sandbox = Sandbox::new());
        sandbox.initialize(self.platform(), vas.base.base.p());
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        assert_true!(parser.is_valid(), c"../../test/unittests/sandbox/sandbox-unittest.cc", c"parser.IsValid()", 181);
        // Check if the system supports naming.
        rt::scoped!(unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>>, control_subspace = vas.allocate_subspace(0, vas.allocation_granularity(), vas.allocation_granularity(), PagePermissions::ReadWrite, optional_2::from_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        if !control_subspace
            .dyn_set_name(Ptr::to(&mut rt::scoped(string::with_value(c"test-name".p(), rt::zeroed!(allocator<i8>))).0))
        {
            gtest_skip!(c"../../test/unittests/sandbox/sandbox-unittest.cc", 187);
        }
        // If so, we expect the sandbox mapping to be named.
        let mut found_sandbox_mapping = false;
        loop {
            let entry = parser.next();
            if !entry.to_bool_3() {
                break;
            }
            if !strstr(entry.arrow_mut_memory_region().pathname.p().cast(), *SANDBOX_ADDRESS_SPACE_NAME.p()).is_null() {
                found_sandbox_mapping = true;
                break;
            }
        }
        expect_true!(
            found_sandbox_mapping,
            c"../../test/unittests/sandbox/sandbox-unittest.cc",
            c"found_sandbox_mapping",
            197
        );
        sandbox.tear_down();
    }
}

pub static SANDBOX_TEST_SANDBOX_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sandbox_test_sandbox_name_test_test_info() {
    *SANDBOX_TEST_SANDBOX_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SandboxTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SandboxName".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    172,
                ))
                .0,
            ),
            get_type_id_sandbox_test(),
            SuiteApiResolver::<SandboxTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                172,
            ),
            SuiteApiResolver::<SandboxTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".p(),
                172,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSandboxTestSandboxNameTest>(
                    TestFactoryImpl::<SandboxTestSandboxNameTest>::new_sandbox_test_sandbox_name_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SandboxTestSandboxNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SandboxTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SANDBOX_TEST_SANDBOX_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SandboxTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTestSandboxNameTestVtable {
    pub destroy: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub delete: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub set_up: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub tear_down: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub test_body: unsafe fn(*mut SandboxTestSandboxNameTest),
    pub setup: unsafe fn(*mut SandboxTestSandboxNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_TEST_SANDBOX_NAME_TEST_VTABLE: rt::Const<(rt::VTable<SandboxTestSandboxNameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SandboxTestSandboxNameTestVtable {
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
