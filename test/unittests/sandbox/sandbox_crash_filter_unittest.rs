// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-crash-filter-unittest.cc

use crate::lib::memory::{
    UniquePtrSandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest,
    UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest,
    UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::sandbox::sandbox_zero_segment::{ZERO_SEGMENT_BASE_SIZE, ZERO_SEGMENT_PADDING};
use crate::src::sandbox::testing::{SandboxTesting, SandboxTestingMode};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::ExitedWithCode;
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
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{DeathTestImpl, ForkingDeathTest};

/// Verify that the crash filter correctly identifies accesses to unaddressable
/// or non-canonical pointers (e.g., 52-bit addresses on 48-bit systems) as
/// harmless.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest {
    pub base: InternalTestWithIsolate,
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SandboxCrashFilterUnaddressableAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                39,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrSandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest>,
                        UniquePtrSandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest,
                    >(TestFactoryImpl::<
                        SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest,
                    >::new_sandbox_crash_filter_test_sandbox_crash_filter_unaddressable_access_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTestSandboxCrashFilterUnaddressableAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_UNADDRESSABLE_ACCESS_TEST_VTABLE);
        // Verify that the crash filter correctly identifies accesses to unaddressable
        // or non-canonical pointers (e.g., 52-bit addresses on 48-bit systems) as
        // harmless.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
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
    pub base: InternalTestWithIsolate,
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SandboxCrashFilterZeroSegmentBaseAccess".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 52)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 52), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 52), UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest>, UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest>(TestFactoryImpl::<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest>::new_sandbox_crash_filter_test_sandbox_crash_filter_zero_segment_base_access_test())).0) as *mut TestFactoryBase)
    };
}

impl SandboxCrashFilterTestSandboxCrashFilterZeroSegmentBaseAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_BASE_ACCESS_TEST_VTABLE);
        // Verify that the crash filter correctly identifies accesses within the first
        // 4GB of virtual address space (the zero segment base) as harmless.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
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
    pub base: InternalTestWithIsolate,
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SandboxCrashFilterZeroSegmentPaddingAccess".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 68)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 68), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 68), UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest>, UniquePtrSandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest>(TestFactoryImpl::<SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest>::new_sandbox_crash_filter_test_sandbox_crash_filter_zero_segment_padding_access_test())).0) as *mut TestFactoryBase)
    };
}

impl SandboxCrashFilterTestSandboxCrashFilterZeroSegmentPaddingAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SANDBOX_CRASH_FILTER_TEST_SANDBOX_CRASH_FILTER_ZERO_SEGMENT_PADDING_ACCESS_TEST_VTABLE);
        // Verify that the crash filter correctly identifies accesses within the zero
        // segment padding (past 4GB) as harmless. HeapObject confusion in JS and Wasm
        // can lead to any access within ZERO_SEGMENT_PADDING.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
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
