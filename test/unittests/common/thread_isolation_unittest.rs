// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/common/thread-isolation-unittest.cc

use crate::include::v8_platform::ThreadIsolatedAllocator;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrThreadIsolationCatchJitPageOverlapTest,
    UniquePtrThreadIsolationCatchOOBJitAllocationTest, UniquePtrThreadIsolationFreeRangeTest,
    UniquePtrThreadIsolationInvalidFreeRangeTest, UniquePtrThreadIsolationJitAllocationTest,
    UniquePtrThreadIsolationMergeJitPagesTest, UniquePtrThreadIsolationReuseJitPageTest,
    UniquePtrThreadIsolationTryLookupStartOfJitAllocationAtTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT_STATIC, nullopt_t, optional};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableFreeSpace, WritableJitPage};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

pub unsafe fn initialize_thread_isolation() {
    // We don't provide a pkey allocator for the tests in this file, so we need to
    // disable the force_memory_protection_keys flag.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).force_memory_protection_keys, false);
    ThreadIsolation::initialize(std::ptr::null_mut::<ThreadIsolatedAllocator>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationReuseJitPageTest {
    pub base: Test,
}

impl ThreadIsolationReuseJitPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        let address2 = address1 + size;
        ThreadIsolation::register_jit_page(address2, size);
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::register_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address2, size);
        ThreadIsolation::register_jit_page(address1, 2 * size);
        ThreadIsolation::unregister_jit_page(address1, 2 * size);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationReuseJitPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReuseJitPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrThreadIsolationReuseJitPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationReuseJitPageTest>>(
                    TestFactoryImplVtable::<ThreadIsolationReuseJitPageTest>::new_thread_isolation_reuse_jit_page_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationReuseJitPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREAD_ISOLATION_REUSE_JIT_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationReuseJitPageTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationReuseJitPageTest),
    pub delete: unsafe fn(*mut ThreadIsolationReuseJitPageTest),
    pub set_up: unsafe fn(*mut ThreadIsolationReuseJitPageTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationReuseJitPageTest),
    pub test_body: unsafe fn(*mut ThreadIsolationReuseJitPageTest),
    pub setup: unsafe fn(*mut ThreadIsolationReuseJitPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_REUSE_JIT_PAGE_TEST_VTABLE: rt::Const<
    (rt::VTable<ThreadIsolationReuseJitPageTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationReuseJitPageTestVtable {
        destroy: ThreadIsolationReuseJitPageTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationReuseJitPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationReuseJitPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationCatchJitPageOverlapTest {
    pub base: Test,
}

impl ThreadIsolationCatchJitPageOverlapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ ThreadIsolation::RegisterJitPage(address1 + size - 1, 1); }".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        46,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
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
                                ThreadIsolation::register_jit_page(address1 + size - 1, 1);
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        46,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        ThreadIsolation::unregister_jit_page(address1, size);
    }
}

pub static THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_catch_jit_page_overlap_test_test_info() {
    *THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationCatchJitPageOverlapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CatchJitPageOverlap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrThreadIsolationCatchJitPageOverlapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationCatchJitPageOverlapTest>>(TestFactoryImplVtable::<ThreadIsolationCatchJitPageOverlapTest>::new_thread_isolation_catch_jit_page_overlap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationCatchJitPageOverlapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationCatchJitPageOverlapTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationCatchJitPageOverlapTest),
    pub delete: unsafe fn(*mut ThreadIsolationCatchJitPageOverlapTest),
    pub set_up: unsafe fn(*mut ThreadIsolationCatchJitPageOverlapTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationCatchJitPageOverlapTest),
    pub test_body: unsafe fn(*mut ThreadIsolationCatchJitPageOverlapTest),
    pub setup: unsafe fn(*mut ThreadIsolationCatchJitPageOverlapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolationCatchJitPageOverlapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationCatchJitPageOverlapTestVtable {
        destroy: ThreadIsolationCatchJitPageOverlapTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationCatchJitPageOverlapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationCatchJitPageOverlapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationJitAllocationTest {
    pub base: Test,
}

impl ThreadIsolationJitAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        let address2 = address1 + size;
        ThreadIsolation::register_jit_page(address2, size);
        ThreadIsolation::register_jit_allocation_for_testing(
            address2 + size - 1,
            1,
            JitAllocationType::InstructionStream,
        );
        ThreadIsolation::register_jit_allocation_for_testing(address1, 1, JitAllocationType::InstructionStream);
        // An allocation spanning two pages.
        ThreadIsolation::register_jit_allocation_for_testing(address2 - 1, 2, JitAllocationType::InstructionStream);
        ThreadIsolation::unregister_jit_page(address1, size);
        // The spanning allocation should've been released, try to reuse the memory.
        ThreadIsolation::register_jit_allocation_for_testing(address2, 1, JitAllocationType::InstructionStream);
        ThreadIsolation::unregister_jit_page(address2, size);
    }
}

pub static THREAD_ISOLATION_JIT_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_jit_allocation_test_test_info() {
    *THREAD_ISOLATION_JIT_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationJitAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JitAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrThreadIsolationJitAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationJitAllocationTest>>(
                    TestFactoryImplVtable::<ThreadIsolationJitAllocationTest>::new_thread_isolation_jit_allocation_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationJitAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREAD_ISOLATION_JIT_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationJitAllocationTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationJitAllocationTest),
    pub delete: unsafe fn(*mut ThreadIsolationJitAllocationTest),
    pub set_up: unsafe fn(*mut ThreadIsolationJitAllocationTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationJitAllocationTest),
    pub test_body: unsafe fn(*mut ThreadIsolationJitAllocationTest),
    pub setup: unsafe fn(*mut ThreadIsolationJitAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_JIT_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolationJitAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationJitAllocationTestVtable {
        destroy: ThreadIsolationJitAllocationTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationJitAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationJitAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationCatchOOBJitAllocationTest {
    pub base: Test,
}

impl ThreadIsolationCatchOOBJitAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ ThreadIsolation::RegisterJitAllocationForTesting( address1 + size, 1, JitAllocationType::kInstructionStream); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(), 86, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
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
                                ThreadIsolation::register_jit_allocation_for_testing(
                                    address1 + size,
                                    1,
                                    JitAllocationType::InstructionStream,
                                );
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        86,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        ThreadIsolation::unregister_jit_page(address1, size);
    }
}

pub static THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_catch_oob_jit_allocation_test_test_info() {
    *THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationCatchOOBJitAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CatchOOBJitAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                75,
            ),
            UniquePtrThreadIsolationCatchOOBJitAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationCatchOOBJitAllocationTest>>(TestFactoryImplVtable::<ThreadIsolationCatchOOBJitAllocationTest>::new_thread_isolation_catch_oob_jit_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationCatchOOBJitAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationCatchOOBJitAllocationTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationCatchOOBJitAllocationTest),
    pub delete: unsafe fn(*mut ThreadIsolationCatchOOBJitAllocationTest),
    pub set_up: unsafe fn(*mut ThreadIsolationCatchOOBJitAllocationTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationCatchOOBJitAllocationTest),
    pub test_body: unsafe fn(*mut ThreadIsolationCatchOOBJitAllocationTest),
    pub setup: unsafe fn(*mut ThreadIsolationCatchOOBJitAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolationCatchOOBJitAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationCatchOOBJitAllocationTestVtable {
        destroy: ThreadIsolationCatchOOBJitAllocationTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationCatchOOBJitAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationCatchOOBJitAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationMergeJitPagesTest {
    pub base: Test,
}

impl ThreadIsolationMergeJitPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        let address2 = address1 + size;
        let address3 = address2 + size;
        ThreadIsolation::register_jit_page(address2, size);
        ThreadIsolation::register_jit_page(address1, size);
        ThreadIsolation::register_jit_page(address3, size);
        ThreadIsolation::register_jit_allocation_for_testing(address1, 3 * size, JitAllocationType::InstructionStream);
        ThreadIsolation::unregister_jit_allocation_for_testing(address1, 3 * size);
        // Test merge in both directions
        ThreadIsolation::unregister_jit_page(address2, size);
        ThreadIsolation::register_jit_page(address2, size);
        ThreadIsolation::register_jit_allocation_for_testing(address1, 3 * size, JitAllocationType::InstructionStream);
        ThreadIsolation::unregister_jit_allocation_for_testing(address1, 3 * size);
        ThreadIsolation::unregister_jit_page(address2, size);
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address3, size);
    }
}

pub static THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_merge_jit_pages_test_test_info() {
    *THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationMergeJitPagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeJitPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrThreadIsolationMergeJitPagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationMergeJitPagesTest>>(TestFactoryImplVtable::<ThreadIsolationMergeJitPagesTest>::new_thread_isolation_merge_jit_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationMergeJitPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationMergeJitPagesTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationMergeJitPagesTest),
    pub delete: unsafe fn(*mut ThreadIsolationMergeJitPagesTest),
    pub set_up: unsafe fn(*mut ThreadIsolationMergeJitPagesTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationMergeJitPagesTest),
    pub test_body: unsafe fn(*mut ThreadIsolationMergeJitPagesTest),
    pub setup: unsafe fn(*mut ThreadIsolationMergeJitPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolationMergeJitPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationMergeJitPagesTestVtable {
        destroy: ThreadIsolationMergeJitPagesTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationMergeJitPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationMergeJitPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationFreeRangeTest {
    pub base: Test,
}

impl ThreadIsolationFreeRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        let address2 = address1 + size;
        let address3 = address2 + size;
        ThreadIsolation::register_jit_page(address1, size);
        ThreadIsolation::register_jit_page(address2, size);
        ThreadIsolation::register_jit_page(address3, size);
        ThreadIsolation::register_jit_allocation_for_testing(address2 - 1, 1, JitAllocationType::InstructionStream);
        ThreadIsolation::register_jit_allocation_for_testing(address2, 1, JitAllocationType::InstructionStream);
        ThreadIsolation::register_jit_allocation_for_testing(
            address2 + 1,
            size - 2,
            JitAllocationType::InstructionStream,
        );
        ThreadIsolation::register_jit_allocation_for_testing(address3 - 1, 1, JitAllocationType::InstructionStream);
        ThreadIsolation::register_jit_allocation_for_testing(address3, 1, JitAllocationType::InstructionStream);
        {
            rt::object!(jit_page = WritableJitPage::construct(address2, size));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            143,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableJitPage::free_range(&raw mut t, jit_page, address2, 0);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            145,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableJitPage::free_range(&raw mut t, jit_page, address2, size);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            147,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Freeing an already free range should not crash.
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableJitPage::free_range(&raw mut t, jit_page, address2, size);
            }
        }
        {
            rt::object!(jit_page = WritableJitPage::construct(address1, size));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            153,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableJitPage::free_range(&raw mut t, jit_page, address1, size);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            155,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::object!(jit_page = WritableJitPage::construct(address3, size));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            159,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableJitPage::free_range(&raw mut t, jit_page, address3, size);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            161,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address2, size);
        ThreadIsolation::unregister_jit_page(address3, size);
    }
}

pub static THREAD_ISOLATION_FREE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_free_range_test_test_info() {
    *THREAD_ISOLATION_FREE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationFreeRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrThreadIsolationFreeRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationFreeRangeTest>>(
                    TestFactoryImplVtable::<ThreadIsolationFreeRangeTest>::new_thread_isolation_free_range_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationFreeRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREAD_ISOLATION_FREE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationFreeRangeTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationFreeRangeTest),
    pub delete: unsafe fn(*mut ThreadIsolationFreeRangeTest),
    pub set_up: unsafe fn(*mut ThreadIsolationFreeRangeTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationFreeRangeTest),
    pub test_body: unsafe fn(*mut ThreadIsolationFreeRangeTest),
    pub setup: unsafe fn(*mut ThreadIsolationFreeRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_FREE_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<ThreadIsolationFreeRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadIsolationFreeRangeTestVtable {
            destroy: ThreadIsolationFreeRangeTest::destroy,
            delete: |p0| unsafe {
                ThreadIsolationFreeRangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ThreadIsolationFreeRangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationInvalidFreeRangeTest {
    pub base: Test,
}

impl ThreadIsolationInvalidFreeRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        ThreadIsolation::register_jit_allocation_for_testing(address1, 2, JitAllocationType::InstructionStream);
        {
            rt::object!(jit_page = WritableJitPage::construct(address1, size));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WritableJitPage::empty(jit_page)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            181,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // We should die when trying to partially free an allocation.
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"{ jit_page.FreeRange(address1, 1); }".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                                t.live()
                            },
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            183,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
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
                                    {
                                        let mut t = rt::room!(WritableFreeSpace);
                                        WritableJitPage::free_range(&raw mut t, jit_page, address1, 1);
                                    }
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
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            183,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
                break;
            }
            {
                let mut t = rt::room!(WritableFreeSpace);
                WritableJitPage::free_range(&raw mut t, jit_page, address1, 2);
            }
        }
        ThreadIsolation::unregister_jit_page(address1, size);
    }
}

pub static THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_invalid_free_range_test_test_info() {
    *THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationInvalidFreeRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidFreeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                169,
            ),
            UniquePtrThreadIsolationInvalidFreeRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationInvalidFreeRangeTest>>(TestFactoryImplVtable::<ThreadIsolationInvalidFreeRangeTest>::new_thread_isolation_invalid_free_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationInvalidFreeRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationInvalidFreeRangeTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationInvalidFreeRangeTest),
    pub delete: unsafe fn(*mut ThreadIsolationInvalidFreeRangeTest),
    pub set_up: unsafe fn(*mut ThreadIsolationInvalidFreeRangeTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationInvalidFreeRangeTest),
    pub test_body: unsafe fn(*mut ThreadIsolationInvalidFreeRangeTest),
    pub setup: unsafe fn(*mut ThreadIsolationInvalidFreeRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolationInvalidFreeRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationInvalidFreeRangeTestVtable {
        destroy: ThreadIsolationInvalidFreeRangeTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationInvalidFreeRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationInvalidFreeRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationTryLookupStartOfJitAllocationAtTest {
    pub base: Test,
}

impl ThreadIsolationTryLookupStartOfJitAllocationAtTest {
    pub unsafe fn test_body(this: *mut Self) {
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        let address2 = address1 + 2 * size;
        ThreadIsolation::register_jit_page(address1, size);
        ThreadIsolation::register_jit_page(address2, size);
        let alloc1 = address1 + 0x100;
        let alloc1_size: usize = 0x80;
        ThreadIsolation::register_jit_allocation_for_testing(alloc1, alloc1_size, JitAllocationType::InstructionStream);
        let alloc2 = address2 + 0x200;
        let alloc2_size: usize = 0x40;
        ThreadIsolation::register_jit_allocation_for_testing(alloc2, alloc2_size, JitAllocationType::InstructionStream);
        let wasm_alloc = address1 + 0x300;
        let wasm_alloc_size: usize = 0x60;
        ThreadIsolation::register_jit_allocation_for_testing(wasm_alloc, wasm_alloc_size, JitAllocationType::WasmCode);
        // Outside any JIT page.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1 - 1, JitAllocationType::kInstructionStream)".as_ptr(), c"std::nullopt".as_ptr(), &ThreadIsolation::try_lookup_start_of_jit_allocation_at(address1 - 1, JitAllocationType::InstructionStream), NULLOPT_STATIC.p());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1 + size, JitAllocationType::kInstructionStream)".as_ptr(), c"std::nullopt".as_ptr(), &ThreadIsolation::try_lookup_start_of_jit_allocation_at(address1 + size, JitAllocationType::InstructionStream), NULLOPT_STATIC.p());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Inside JIT page 1, outside alloc1.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::try_lookup_start_of_jit_allocation_at(address1, JitAllocationType::InstructionStream),
                NULLOPT_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 - 1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                    alloc1.wrapping_sub(1),
                    JitAllocationType::InstructionStream,
                ),
                NULLOPT_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + alloc1_size, JitAllocationType::kInstructionStream)".as_ptr(), c"std::nullopt".as_ptr(), &ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1.wrapping_add(alloc1_size), JitAllocationType::InstructionStream), NULLOPT_STATIC.p());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Inside alloc1.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"alloc1".as_ptr(),
                &ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1, JitAllocationType::InstructionStream),
                &raw const alloc1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + 1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"alloc1".as_ptr(),
                &ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                    alloc1.wrapping_add(1),
                    JitAllocationType::InstructionStream,
                ),
                &raw const alloc1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + alloc1_size - 1, JitAllocationType::kInstructionStream)".as_ptr(), c"alloc1".as_ptr(), &ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1.wrapping_add(alloc1_size).wrapping_sub(1), JitAllocationType::InstructionStream), &raw const alloc1);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::StartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)".as_ptr(),
                c"alloc1".as_ptr(),
                &ThreadIsolation::start_of_jit_allocation_at(alloc1, JitAllocationType::InstructionStream),
                &raw const alloc1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Looking for InstructionStream skips Wasm allocations.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( wasm_alloc, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                    wasm_alloc,
                    JitAllocationType::InstructionStream,
                ),
                NULLOPT_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<optional<usize>, nullopt_t>(
                &raw mut gtest_ar,
                c"ThreadIsolation::StartOfJitAllocationAt( wasm_alloc, JitAllocationType::kInstructionStream)".as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::start_of_jit_allocation_at(wasm_alloc, JitAllocationType::InstructionStream),
                NULLOPT_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Explicit type lookup succeeds for matching type.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( wasm_alloc, JitAllocationType::kWasmCode)".as_ptr(),
                c"wasm_alloc".as_ptr(),
                &ThreadIsolation::try_lookup_start_of_jit_allocation_at(wasm_alloc, JitAllocationType::WasmCode),
                &raw const wasm_alloc,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::StartOfJitAllocationAt( wasm_alloc, JitAllocationType::kWasmCode)".as_ptr(),
                c"wasm_alloc".as_ptr(),
                &ThreadIsolation::start_of_jit_allocation_at(wasm_alloc, JitAllocationType::WasmCode),
                &raw const wasm_alloc,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // While page 1 is locked (e.g., on the interrupted thread), looking up on
        // page 1 returns std::nullopt instead of deadlocking, while looking up on
        // page 2 still succeeds.
        {
            rt::object!(locked_page1 = WritableJitPage::construct(address1, size));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<optional<usize>, nullopt_t>(
                    &raw mut gtest_ar,
                    c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)"
                        .as_ptr(),
                    c"std::nullopt".as_ptr(),
                    &ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                        alloc1,
                        JitAllocationType::InstructionStream,
                    ),
                    NULLOPT_STATIC.p(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            271,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_usize(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc2 + 10, JitAllocationType::kInstructionStream)".as_ptr(), c"alloc2".as_ptr(), &ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc2.wrapping_add(10), JitAllocationType::InstructionStream), &raw const alloc2);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            274,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        ThreadIsolation::unregister_jit_allocation_for_testing(wasm_alloc, wasm_alloc_size);
        ThreadIsolation::unregister_jit_allocation_for_testing(alloc1, alloc1_size);
        ThreadIsolation::unregister_jit_allocation_for_testing(alloc2, alloc2_size);
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address2, size);
    }
}

pub static THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_isolation_try_lookup_start_of_jit_allocation_at_test_test_info() {
    *THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadIsolationTryLookupStartOfJitAllocationAtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryLookupStartOfJitAllocationAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                190,
            ),
            UniquePtrThreadIsolationTryLookupStartOfJitAllocationAtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadIsolationTryLookupStartOfJitAllocationAtTest>>(TestFactoryImplVtable::<ThreadIsolationTryLookupStartOfJitAllocationAtTest>::new_thread_isolation_try_lookup_start_of_jit_allocation_at_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolationTryLookupStartOfJitAllocationAtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationTryLookupStartOfJitAllocationAtTestVtable {
    pub destroy: unsafe fn(*mut ThreadIsolationTryLookupStartOfJitAllocationAtTest),
    pub delete: unsafe fn(*mut ThreadIsolationTryLookupStartOfJitAllocationAtTest),
    pub set_up: unsafe fn(*mut ThreadIsolationTryLookupStartOfJitAllocationAtTest),
    pub tear_down: unsafe fn(*mut ThreadIsolationTryLookupStartOfJitAllocationAtTest),
    pub test_body: unsafe fn(*mut ThreadIsolationTryLookupStartOfJitAllocationAtTest),
    pub setup: unsafe fn(*mut ThreadIsolationTryLookupStartOfJitAllocationAtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolationTryLookupStartOfJitAllocationAtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolationTryLookupStartOfJitAllocationAtTestVtable {
        destroy: ThreadIsolationTryLookupStartOfJitAllocationAtTest::destroy,
        delete: |p0| unsafe {
            ThreadIsolationTryLookupStartOfJitAllocationAtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadIsolationTryLookupStartOfJitAllocationAtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
