// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/common/thread-isolation-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRwxMemoryWriteScopeTestClosedByTheOutermostScopeTest, UniquePtrThreadIsolationCatchJitPageOverlapTest,
    UniquePtrThreadIsolationCatchOOBJitAllocationTest, UniquePtrThreadIsolationFreeRangeTest,
    UniquePtrThreadIsolationInvalidFreeRangeTest, UniquePtrThreadIsolationJitAllocationTest,
    UniquePtrThreadIsolationMergeJitPagesTest, UniquePtrThreadIsolationReuseJitPageTest,
    UniquePtrThreadIsolationTryLookupStartOfJitAllocationAtTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT_STATIC, nullopt_t, optional_2};
use crate::lib::string::string;
use crate::src::common::code_memory_access::{
    JitAllocationType, RwxMemoryWriteScope, RwxMemoryWriteScopeForTesting, ThreadIsolation, WritableFreeSpace,
    WritableJitPage,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false, expect_false_2,
    expect_true, expect_true_2, gtest_skip,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn initialize_thread_isolation() {
    // We don't provide a pkey allocator for the tests in this file, so we need to
    // disable the force_memory_protection_keys flag.
    V8_FLAGS.force_memory_protection_keys.set(false);
    ThreadIsolation::initialize(Ptr::null());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationReuseJitPageTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationReuseJitPageTest, base: Test);

impl ThreadIsolationReuseJitPageTest {
    pub unsafe fn test_body(&self) {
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

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReuseJitPage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    21,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationReuseJitPageTest>(
                    TestFactoryImpl::<ThreadIsolationReuseJitPageTest>::new_thread_isolation_reuse_jit_page_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadIsolationReuseJitPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_REUSE_JIT_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationReuseJitPageTestVtable {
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
pub struct ThreadIsolationCatchJitPageOverlapTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationCatchJitPageOverlapTest, base: Test);

impl ThreadIsolationCatchJitPageOverlapTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(
                        c"{ ThreadIsolation::RegisterJitPage(address1 + size - 1, 1); }".p(),
                        t,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        47,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                ThreadIsolation::register_jit_page(address1 + size - 1, 1);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        47,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        ThreadIsolation::unregister_jit_page(address1, size);
    }
}

pub static THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_catch_jit_page_overlap_test_test_info() {
    *THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0), c"CatchJitPageOverlap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 40)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 40), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 40), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationCatchJitPageOverlapTest>(TestFactoryImpl::<ThreadIsolationCatchJitPageOverlapTest>::new_thread_isolation_catch_jit_page_overlap_test())).0).release().cast())
    };
}

impl ThreadIsolationCatchJitPageOverlapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_CATCH_JIT_PAGE_OVERLAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationCatchJitPageOverlapTestVtable {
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
pub struct ThreadIsolationJitAllocationTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationJitAllocationTest, base: Test);

impl ThreadIsolationJitAllocationTest {
    pub unsafe fn test_body(&self) {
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

pub static THREAD_ISOLATION_JIT_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_jit_allocation_test_test_info() {
    *THREAD_ISOLATION_JIT_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0),
            c"JitAllocation".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    51,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                51,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                51,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationJitAllocationTest>(
                    TestFactoryImpl::<ThreadIsolationJitAllocationTest>::new_thread_isolation_jit_allocation_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadIsolationJitAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_JIT_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationJitAllocationTestVtable {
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
pub struct ThreadIsolationCatchOOBJitAllocationTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationCatchOOBJitAllocationTest, base: Test);

impl ThreadIsolationCatchOOBJitAllocationTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ ThreadIsolation::RegisterJitAllocationForTesting( address1 + size, 1, JitAllocationType::kInstructionStream); }".p(), t, c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 87, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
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
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        87,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        ThreadIsolation::unregister_jit_page(address1, size);
    }
}

pub static THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_catch_oob_jit_allocation_test_test_info() {
    *THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0), c"CatchOOBJitAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 76), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationCatchOOBJitAllocationTest>(TestFactoryImpl::<ThreadIsolationCatchOOBJitAllocationTest>::new_thread_isolation_catch_oob_jit_allocation_test())).0).release().cast())
    };
}

impl ThreadIsolationCatchOOBJitAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_CATCH_OOB_JIT_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationCatchOOBJitAllocationTestVtable {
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
pub struct ThreadIsolationMergeJitPagesTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationMergeJitPagesTest, base: Test);

impl ThreadIsolationMergeJitPagesTest {
    pub unsafe fn test_body(&self) {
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

pub static THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_merge_jit_pages_test_test_info() {
    *THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0),
            c"MergeJitPages".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    91,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                91,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                91,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationMergeJitPagesTest>(
                    TestFactoryImpl::<ThreadIsolationMergeJitPagesTest>::new_thread_isolation_merge_jit_pages_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadIsolationMergeJitPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_MERGE_JIT_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationMergeJitPagesTestVtable {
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
pub struct ThreadIsolationFreeRangeTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationFreeRangeTest, base: Test);

impl ThreadIsolationFreeRangeTest {
    pub unsafe fn test_body(&self) {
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
            expect_false!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                144
            );
            {
                rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address2, 0));
            }
            expect_false!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                146
            );
            {
                rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address2, size));
            }
            expect_true!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                148
            );
            // Freeing an already free range should not crash.
            rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address2, size));
        }
        {
            rt::object!(jit_page = WritableJitPage::construct(address1, size));
            expect_false!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                154
            );
            {
                rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address1, size));
            }
            expect_true_2!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                156
            );
        }
        {
            rt::object!(jit_page = WritableJitPage::construct(address3, size));
            expect_false!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                160
            );
            {
                rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address3, size));
            }
            expect_true_2!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                162
            );
        }
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address2, size);
        ThreadIsolation::unregister_jit_page(address3, size);
    }
}

pub static THREAD_ISOLATION_FREE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_free_range_test_test_info() {
    *THREAD_ISOLATION_FREE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0),
            c"FreeRange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    120,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                120,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                120,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationFreeRangeTest>(
                    TestFactoryImpl::<ThreadIsolationFreeRangeTest>::new_thread_isolation_free_range_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadIsolationFreeRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_FREE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadIsolationFreeRangeTestVtable {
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
pub struct ThreadIsolationInvalidFreeRangeTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationInvalidFreeRangeTest, base: Test);

impl ThreadIsolationInvalidFreeRangeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        initialize_thread_isolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::register_jit_page(address1, size);
        ThreadIsolation::register_jit_allocation_for_testing(address1, 2, JitAllocationType::InstructionStream);
        {
            rt::object!(jit_page = WritableJitPage::construct(address1, size));
            expect_false!(
                jit_page.empty(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"jit_page.Empty()",
                182
            );
            // We should die when trying to partially free an allocation.
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = Ptr::<DeathTest>::null();
                    if {
                        rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                        !DeathTest::create(
                            c"{ jit_page.FreeRange(address1, 1); }".p(),
                            t,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                            184,
                            gtest_dt.p(),
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr =
                            rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                        match gtest_dt.assume_role() {
                            TestRole::OVERSEE_TEST => {
                                if !gtest_dt
                                    .cast::<DeathTestImpl>()
                                    .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                                {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address1, 1));
                                }
                                gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                            }
                        }
                    }
                } else {
                    jump = 0;
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                            184,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                break;
            }
            rt::local!(WritableFreeSpace, mut t = jit_page.free_range(address1, 2));
        }
        ThreadIsolation::unregister_jit_page(address1, size);
    }
}

pub static THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_isolation_invalid_free_range_test_test_info() {
    *THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidFreeRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 170), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationInvalidFreeRangeTest>(TestFactoryImpl::<ThreadIsolationInvalidFreeRangeTest>::new_thread_isolation_invalid_free_range_test())).0).release().cast())
    };
}

impl ThreadIsolationInvalidFreeRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_INVALID_FREE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationInvalidFreeRangeTestVtable {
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
pub struct ThreadIsolationTryLookupStartOfJitAllocationAtTest {
    pub base: Test,
}

rt::derives!(ThreadIsolationTryLookupStartOfJitAllocationAtTest, base: Test);

impl ThreadIsolationTryLookupStartOfJitAllocationAtTest {
    pub unsafe fn test_body(&self) {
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
        expect_eq!(
            Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                address1 - 1,
                JitAllocationType::InstructionStream
            )),
            NULLOPT_STATIC.p(),
            optional_2<usize>,
            nullopt_t,
            c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1 - 1, JitAllocationType::kInstructionStream)",
            c"std::nullopt",
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            218
        );
        expect_eq!(Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(address1 + size, JitAllocationType::InstructionStream)), NULLOPT_STATIC.p(), optional_2<usize>, nullopt_t, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1 + size, JitAllocationType::kInstructionStream)", c"std::nullopt", c"../../test/unittests/common/thread-isolation-unittest.cc", 221);
        // Inside JIT page 1, outside alloc1.
        expect_eq!(
            Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                address1,
                JitAllocationType::InstructionStream
            )),
            NULLOPT_STATIC.p(),
            optional_2<usize>,
            nullopt_t,
            c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1, JitAllocationType::kInstructionStream)",
            c"std::nullopt",
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            226
        );
        expect_eq!(
            Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                alloc1.wrapping_sub(1),
                JitAllocationType::InstructionStream
            )),
            NULLOPT_STATIC.p(),
            optional_2<usize>,
            nullopt_t,
            c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 - 1, JitAllocationType::kInstructionStream)",
            c"std::nullopt",
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            229
        );
        expect_eq!(Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1.wrapping_add(alloc1_size), JitAllocationType::InstructionStream)), NULLOPT_STATIC.p(), optional_2<usize>, nullopt_t, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + alloc1_size, JitAllocationType::kInstructionStream)", c"std::nullopt", c"../../test/unittests/common/thread-isolation-unittest.cc", 232);
        // Inside alloc1.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)".p(), c"alloc1".p(), Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1, JitAllocationType::InstructionStream)), alloc1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        237,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + 1, JitAllocationType::kInstructionStream)".p(), c"alloc1".p(), Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1.wrapping_add(1), JitAllocationType::InstructionStream)), alloc1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        240,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + alloc1_size - 1, JitAllocationType::kInstructionStream)".p(), c"alloc1".p(), Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc1.wrapping_add(alloc1_size).wrapping_sub(1), JitAllocationType::InstructionStream)), alloc1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        244,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::StartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)".p(), c"alloc1".p(), Ptr::to(&mut ThreadIsolation::start_of_jit_allocation_at(alloc1, JitAllocationType::InstructionStream)), alloc1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        247,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Looking for InstructionStream skips Wasm allocations.
        expect_eq!(
            Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                wasm_alloc,
                JitAllocationType::InstructionStream
            )),
            NULLOPT_STATIC.p(),
            optional_2<usize>,
            nullopt_t,
            c"ThreadIsolation::TryLookupStartOfJitAllocationAt( wasm_alloc, JitAllocationType::kInstructionStream)",
            c"std::nullopt",
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            252
        );
        expect_eq!(
            Ptr::to(&mut ThreadIsolation::start_of_jit_allocation_at(wasm_alloc, JitAllocationType::InstructionStream)),
            NULLOPT_STATIC.p(),
            optional_2<usize>,
            nullopt_t,
            c"ThreadIsolation::StartOfJitAllocationAt( wasm_alloc, JitAllocationType::kInstructionStream)",
            c"std::nullopt",
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            255
        );
        // Explicit type lookup succeeds for matching type.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::TryLookupStartOfJitAllocationAt( wasm_alloc, JitAllocationType::kWasmCode)".p(), c"wasm_alloc".p(), Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(wasm_alloc, JitAllocationType::WasmCode)), wasm_alloc.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        260,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::StartOfJitAllocationAt( wasm_alloc, JitAllocationType::kWasmCode)".p(), c"wasm_alloc".p(), Ptr::to(&mut ThreadIsolation::start_of_jit_allocation_at(wasm_alloc, JitAllocationType::WasmCode)), wasm_alloc.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        263,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // While page 1 is locked (e.g., on the interrupted thread), looking up on
        // page 1 returns std::nullopt instead of deadlocking, while looking up on
        // page 2 still succeeds.
        {
            rt::object!(locked_page1 = WritableJitPage::construct(address1, size));
            expect_eq!(
                Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(
                    alloc1,
                    JitAllocationType::InstructionStream
                )),
                NULLOPT_STATIC.p(),
                optional_2<usize>,
                nullopt_t,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)",
                c"std::nullopt",
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                272
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_usize(c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc2 + 10, JitAllocationType::kInstructionStream)".p(), c"alloc2".p(), Ptr::to(&mut ThreadIsolation::try_lookup_start_of_jit_allocation_at(alloc2.wrapping_add(10), JitAllocationType::InstructionStream)), alloc2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".p(),
                        275,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        ThreadIsolation::unregister_jit_allocation_for_testing(wasm_alloc, wasm_alloc_size);
        ThreadIsolation::unregister_jit_allocation_for_testing(alloc1, alloc1_size);
        ThreadIsolation::unregister_jit_allocation_for_testing(alloc2, alloc2_size);
        ThreadIsolation::unregister_jit_page(address1, size);
        ThreadIsolation::unregister_jit_page(address2, size);
    }
}

pub static THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_isolation_try_lookup_start_of_jit_allocation_at_test_test_info() {
    *THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadIsolation".p(), rt::zeroed!(allocator<i8>))).0), c"TryLookupStartOfJitAllocationAt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 191), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadIsolationTryLookupStartOfJitAllocationAtTest>(TestFactoryImpl::<ThreadIsolationTryLookupStartOfJitAllocationAtTest>::new_thread_isolation_try_lookup_start_of_jit_allocation_at_test())).0).release().cast())
    };
}

impl ThreadIsolationTryLookupStartOfJitAllocationAtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_ISOLATION_TRY_LOOKUP_START_OF_JIT_ALLOCATION_AT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadIsolationTryLookupStartOfJitAllocationAtTestVtable {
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
pub struct RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest, base: InternalTestWithIsolate);

impl RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest {
    pub unsafe fn test_body(&self) {
        if !ThreadIsolation::pkey_is_available() {
            gtest_skip!(c"../../test/unittests/common/thread-isolation-unittest.cc", 291);
        }
        expect_false!(
            RwxMemoryWriteScope::is_pku_writable(),
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            c"RwxMemoryWriteScope::IsPKUWritable()",
            292
        );
        {
            rt::object!(outer = RwxMemoryWriteScopeForTesting::construct());
            expect_true!(
                RwxMemoryWriteScope::is_pku_writable(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"RwxMemoryWriteScope::IsPKUWritable()",
                295
            );
            {
                rt::object!(inner = RwxMemoryWriteScopeForTesting::construct());
                expect_true_2!(
                    RwxMemoryWriteScope::is_pku_writable(),
                    c"../../test/unittests/common/thread-isolation-unittest.cc",
                    c"RwxMemoryWriteScope::IsPKUWritable()",
                    298
                );
            }
            expect_true_2!(
                RwxMemoryWriteScope::is_pku_writable(),
                c"../../test/unittests/common/thread-isolation-unittest.cc",
                c"RwxMemoryWriteScope::IsPKUWritable()",
                300
            );
        }
        expect_false_2!(
            RwxMemoryWriteScope::is_pku_writable(),
            c"../../test/unittests/common/thread-isolation-unittest.cc",
            c"RwxMemoryWriteScope::IsPKUWritable()",
            302
        );
    }
}

pub static RWX_MEMORY_WRITE_SCOPE_TEST_CLOSED_BY_THE_OUTERMOST_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_rwx_memory_write_scope_test_closed_by_the_outermost_scope_test_test_info() {
    *RWX_MEMORY_WRITE_SCOPE_TEST_CLOSED_BY_THE_OUTERMOST_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RwxMemoryWriteScopeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClosedByTheOutermostScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 290)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 290), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/common/thread-isolation-unittest.cc".p(), 290), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRwxMemoryWriteScopeTestClosedByTheOutermostScopeTest>(TestFactoryImpl::<RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest>::new_rwx_memory_write_scope_test_closed_by_the_outermost_scope_test())).0).release().cast())
    };
}

impl RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RWX_MEMORY_WRITE_SCOPE_TEST_CLOSED_BY_THE_OUTERMOST_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScopeTestClosedByTheOutermostScopeTestVtable {
    pub destroy: unsafe fn(*mut RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest),
    pub delete: unsafe fn(*mut RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest),
    pub set_up: unsafe fn(*mut RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest),
    pub tear_down: unsafe fn(*mut RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest),
    pub test_body: unsafe fn(*mut RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest),
    pub setup:
        unsafe fn(*mut RwxMemoryWriteScopeTestClosedByTheOutermostScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RWX_MEMORY_WRITE_SCOPE_TEST_CLOSED_BY_THE_OUTERMOST_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RwxMemoryWriteScopeTestClosedByTheOutermostScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RwxMemoryWriteScopeTestClosedByTheOutermostScopeTestVtable {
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
