// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-crash-filter-unittest.cc

use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrSandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest,
    UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest,
    UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::sandbox::sandbox_zero_segment::{ZERO_SEGMENT_BASE_SIZE, ZERO_SEGMENT_PADDING};
use crate::src::sandbox::testing::{SandboxTesting, SandboxTestingMode};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::ExitedWithCode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{DeathTestImpl, ForkingDeathTest};

/// Verify that the crash filter correctly identifies accesses to unaddressable
/// or non-canonical pointers (e.g., 52-bit addresses on 48-bit systems) as
/// harmless.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Trigger fault
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ SandboxTesting::Enable(SandboxTesting::Mode::kForTesting); volatile char* p = reinterpret_cast<volatile char*>(1ULL << 62); char c = *p; (void)c; }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"Caught harmless memory access violation".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 47, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if {
                                let mut t = rt::room!(ExitedWithCode);
                                !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedWithCode::call(
                                        {
                                            ExitedWithCode::construct(&raw mut t, 0);
                                            &raw mut t
                                        },
                                        ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest),
                                    ),
                                )
                            } {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                SandboxTesting::enable(SandboxTestingMode::ForTesting);
                                let p = (1u64 << 62) as usize as *mut i8;
                                rt::load_volatile(p);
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
                        c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                        47,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SandboxCrashFilterUnaddressableAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrSandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest>>(TestFactoryImplVtable::<SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest>::new_sandbox_crash_filter_test_sandbox_crash_filter_unaddressable_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_UNADDRESSABLE_ACCESS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Verify that the crash filter correctly identifies accesses to unaddressable
        // or non-canonical pointers (e.g., 52-bit addresses on 48-bit systems) as
        // harmless.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTestVtable {
    pub destroy: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest),
    pub delete: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest),
    pub set_up: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest),
    pub tear_down: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest),
    pub test_body: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest),
    pub setup: unsafe fn(
        *mut SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_UNADDRESSABLE_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTestVtable {
        destroy: SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest::destroy,
        delete: |p0| unsafe {
            SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Verify that the crash filter correctly identifies accesses within the first
/// 4GB of virtual address space (the zero segment base) as harmless.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ SandboxTesting::Enable(SandboxTesting::Mode::kForTesting); volatile char* p = reinterpret_cast<volatile char*>(0x10000); char c = *p; (void)c; }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"Caught harmless memory access violation \\(first 4GB of virtual address space\\)".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 62, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if {
                                let mut t = rt::room!(ExitedWithCode);
                                !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedWithCode::call(
                                        {
                                            ExitedWithCode::construct(&raw mut t, 0);
                                            &raw mut t
                                        },
                                        ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest),
                                    ),
                                )
                            } {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                SandboxTesting::enable(SandboxTestingMode::ForTesting);
                                let p = 0x10000usize as *mut i8;
                                rt::load_volatile(p);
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
                        c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                        62,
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

pub static SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_BASE_ACCESS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_sandbox_crash_filter_test_sandbox_crash_filter_zero_segment_base_access_test_test_info() {
    *SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_BASE_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SandboxCrashFilterZeroSegmentBaseAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest>>(TestFactoryImplVtable::<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest>::new_sandbox_crash_filter_test_sandbox_crash_filter_zero_segment_base_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_BASE_ACCESS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Verify that the crash filter correctly identifies accesses within the first
        // 4GB of virtual address space (the zero segment base) as harmless.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTestVtable {
    pub destroy: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest),
    pub delete: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest),
    pub set_up: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest),
    pub tear_down: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest),
    pub test_body: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest),
    pub setup: unsafe fn(
        *mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_BASE_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTestVtable {
        destroy: SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest::destroy,
        delete: |p0| unsafe {
            SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Verify that the crash filter correctly identifies accesses within the zero
/// segment padding (past 4GB) as harmless. HeapObject confusion in JS and Wasm
/// can lead to any access within ZERO_SEGMENT_PADDING.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ SandboxTesting::Enable(SandboxTesting::Mode::kForTesting); volatile char* p = reinterpret_cast<volatile char*>( kZeroSegmentBaseSize + kZeroSegmentPadding - 1); char c = *p; (void)c; }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"Caught harmless memory access violation \\(first 4GB of virtual address space\\)".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 79, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if {
                                let mut t = rt::room!(ExitedWithCode);
                                !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedWithCode::call(
                                        {
                                            ExitedWithCode::construct(&raw mut t, 0);
                                            &raw mut t
                                        },
                                        ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest),
                                    ),
                                )
                            } {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                SandboxTesting::enable(SandboxTestingMode::ForTesting);
                                let p = (ZERO_SEGMENT_BASE_SIZE + ZERO_SEGMENT_PADDING - 1) as *mut i8;
                                rt::load_volatile(p);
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
                        c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                        79,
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

pub static SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_PADDING_ACCESS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_sandbox_crash_filter_test_sandbox_crash_filter_zero_segment_padding_access_test_test_info() {
    *SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_PADDING_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SandboxCrashFilterZeroSegmentPaddingAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest>>(TestFactoryImplVtable::<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest>::new_sandbox_crash_filter_test_sandbox_crash_filter_zero_segment_padding_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_PADDING_ACCESS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Verify that the crash filter correctly identifies accesses within the zero
        // segment padding (past 4GB) as harmless. HeapObject confusion in JS and Wasm
        // can lead to any access within ZERO_SEGMENT_PADDING.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTestVtable {
    pub destroy: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest),
    pub delete: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest),
    pub set_up: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest),
    pub tear_down: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest),
    pub test_body: unsafe fn(*mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest),
    pub setup: unsafe fn(
        *mut SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_PADDING_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTestVtable {
        destroy: SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest::destroy,
        delete: |p0| unsafe {
            SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
