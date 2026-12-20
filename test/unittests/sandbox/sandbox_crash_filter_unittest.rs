// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-crash-filter-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_f4e6_bf4e6, make_unique_T_712, unique_ptr_329d, unique_ptr_5c39, unique_ptr_DeathTest,
};
use crate::lib::string::string;
use crate::src::sandbox::sandbox_zero_segment::{kZeroSegmentBaseSize, kZeroSegmentPadding};
use crate::src::sandbox::testing::{SandboxTesting, sandbox_testing_mode};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::ExitedWithCode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{DeathTestImpl, ForkingDeathTest};

/// Verify that the crash filter correctly identifies accesses to unaddressable
/// or non-canonical pointers (e.g., 52-bit addresses on 48-bit systems) as
/// harmless.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test),
    pub delete: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test),
    pub SetUp: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test),
    pub TearDown: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test),
    pub TestBody: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test),
    pub Setup: unsafe fn(
        *mut SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_VTABLE: rt::Const<(
    rt::VTable<SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_vtable {
        destroy: SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test::dtor,
        delete: |p0| unsafe {
            SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Verify that the crash filter correctly identifies accesses to unaddressable
        // or non-canonical pointers (e.g., 52-bit addresses on 48-bit systems) as
        // harmless.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                // Trigger fault
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ SandboxTesting::Enable(SandboxTesting::Mode::kForTesting); volatile char* p = reinterpret_cast<volatile char*>(1ULL << 62); char c = *p; (void)c; }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"Caught harmless memory access violation".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 47, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if {
                                let mut t_2 = rt::room!(ExitedWithCode);
                                !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedWithCode::call(
                                        {
                                            ExitedWithCode::ctor(&raw mut t_2, 0);
                                            &raw mut t_2
                                        },
                                        ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest),
                                    ),
                                )
                            } {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                SandboxTesting::Enable(sandbox_testing_mode::kForTesting);
                                let p = (1u64 << 62) as usize as *mut i8;
                                rt::load_volatile(p);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                        47,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_test_info_() {
    *SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_329d);
        string::ctor_0(t_1.p(), c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SandboxCrashFilterUnaddressableAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_329d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test>,
                >(TestFactoryImpl::<
                    SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test,
                >::internal_new_16ce5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTest_SandboxCrashFilterUnaddressableAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Verify that the crash filter correctly identifies accesses within the first
/// 4GB of virtual address space (the zero segment base) as harmless.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test),
    pub delete: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test),
    pub SetUp: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test),
    pub TearDown: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test),
    pub TestBody: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test),
    pub Setup: unsafe fn(
        *mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_VTABLE: rt::Const<(
    rt::VTable<SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_vtable {
        destroy: SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test::dtor,
        delete: |p0| unsafe {
            SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Verify that the crash filter correctly identifies accesses within the first
        // 4GB of virtual address space (the zero segment base) as harmless.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ SandboxTesting::Enable(SandboxTesting::Mode::kForTesting); volatile char* p = reinterpret_cast<volatile char*>(0x10000); char c = *p; (void)c; }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"Caught harmless memory access violation \\(first 4GB of virtual address space\\)".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 62, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if {
                                let mut t_2 = rt::room!(ExitedWithCode);
                                !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedWithCode::call(
                                        {
                                            ExitedWithCode::ctor(&raw mut t_2, 0);
                                            &raw mut t_2
                                        },
                                        ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest),
                                    ),
                                )
                            } {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                SandboxTesting::Enable(sandbox_testing_mode::kForTesting);
                                let p = 0x10000usize as *mut i8;
                                rt::load_volatile(p);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                        62,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_test_info_() {
    *SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c39);
        string::ctor_0(t_1.p(), c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SandboxCrashFilterZeroSegmentBaseAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_5c39::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test>,
                >(TestFactoryImpl::<
                    SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test,
                >::internal_new_65d96());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentBaseAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Verify that the crash filter correctly identifies accesses within the zero
/// segment padding (past 4GB) as harmless. HeapObject confusion in JS and Wasm
/// can lead to any access within kZeroSegmentPadding.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test),
    pub delete: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test),
    pub SetUp: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test),
    pub TearDown: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test),
    pub TestBody: unsafe fn(*mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test),
    pub Setup: unsafe fn(
        *mut SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_VTABLE: rt::Const<(
    rt::VTable<SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_vtable {
        destroy: SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test::dtor,
        delete: |p0| unsafe {
            SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Verify that the crash filter correctly identifies accesses within the zero
        // segment padding (past 4GB) as harmless. HeapObject confusion in JS and Wasm
        // can lead to any access within kZeroSegmentPadding.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ SandboxTesting::Enable(SandboxTesting::Mode::kForTesting); volatile char* p = reinterpret_cast<volatile char*>( kZeroSegmentBaseSize + kZeroSegmentPadding - 1); char c = *p; (void)c; }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"Caught harmless memory access violation \\(first 4GB of virtual address space\\)".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(), 79, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if {
                                let mut t_2 = rt::room!(ExitedWithCode);
                                !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedWithCode::call(
                                        {
                                            ExitedWithCode::ctor(&raw mut t_2, 0);
                                            &raw mut t_2
                                        },
                                        ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest),
                                    ),
                                )
                            } {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                SandboxTesting::Enable(sandbox_testing_mode::kForTesting);
                                let p = (kZeroSegmentBaseSize + kZeroSegmentPadding - 1) as *mut i8;
                                rt::load_volatile(p);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                        79,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_test_info_() {
    *SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f4e6_bf4e6);
        string::ctor_0(t_1.p(), c"SandboxCrashFilterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SandboxCrashFilterZeroSegmentPaddingAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-crash-filter-unittest.cc".as_ptr(),
                68,
            ),
            __Cr_unique_ptr_f4e6_bf4e6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test>,
                >(TestFactoryImpl::<
                    SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test,
                >::internal_new_556bd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxCrashFilterTest_SandboxCrashFilterZeroSegmentPaddingAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
