// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/common/thread-isolation-unittest.cc

use crate::include::v8_platform::ThreadIsolatedAllocator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_125a_b125a, __Cr_unique_ptr_abfc_8abfc, make_unique_T_712, unique_ptr_1801, unique_ptr_1f12,
    unique_ptr_4570, unique_ptr_7d30, unique_ptr_DeathTest, unique_ptr_a2ff, unique_ptr_f3aa,
};
use crate::lib::__optional::nullopt_t::nullopt_;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::common::code_memory_access::{
    ThreadIsolation, WritableFreeSpace, WritableJitPage, thread_isolation_jit_allocation_type,
};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub unsafe fn InitializeThreadIsolation() {
    // We don't provide a pkey allocator for the tests in this file, so we need to
    // disable the force_memory_protection_keys flag.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).force_memory_protection_keys, false);
    ThreadIsolation::Initialize(std::ptr::null_mut::<ThreadIsolatedAllocator>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_ReuseJitPage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_ReuseJitPage_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_ReuseJitPage_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_ReuseJitPage_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_ReuseJitPage_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_ReuseJitPage_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_ReuseJitPage_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_ReuseJitPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_ReuseJitPage_Test_VTABLE: rt::Const<
    (rt::VTable<ThreadIsolation_ReuseJitPage_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_ReuseJitPage_Test_vtable {
        destroy: ThreadIsolation_ReuseJitPage_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_ReuseJitPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_ReuseJitPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_ReuseJitPage_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::RegisterJitPage(address1, size);
        let address2 = address1.wrapping_add(size);
        ThreadIsolation::RegisterJitPage(address2, size);
        ThreadIsolation::UnregisterJitPage(address1, size);
        ThreadIsolation::RegisterJitPage(address1, size);
        ThreadIsolation::UnregisterJitPage(address1, size);
        ThreadIsolation::UnregisterJitPage(address2, size);
        ThreadIsolation::RegisterJitPage(address1, 2usize.wrapping_mul(size));
        ThreadIsolation::UnregisterJitPage(address1, 2usize.wrapping_mul(size));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_ReuseJitPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_ReuseJitPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_ReuseJitPage_Test_test_info_() {
    *ThreadIsolation_ReuseJitPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReuseJitPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_a2ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_ReuseJitPage_Test>>(TestFactoryImpl::<
                    ThreadIsolation_ReuseJitPage_Test,
                >::internal_new_2f019(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_ReuseJitPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_CatchJitPageOverlap_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_CatchJitPageOverlap_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_CatchJitPageOverlap_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_CatchJitPageOverlap_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_CatchJitPageOverlap_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_CatchJitPageOverlap_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_CatchJitPageOverlap_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_CatchJitPageOverlap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_CatchJitPageOverlap_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolation_CatchJitPageOverlap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_CatchJitPageOverlap_Test_vtable {
        destroy: ThreadIsolation_CatchJitPageOverlap_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_CatchJitPageOverlap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_CatchJitPageOverlap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_CatchJitPageOverlap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::RegisterJitPage(address1, size);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ ThreadIsolation::RegisterJitPage(address1 + size - 1, 1); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                ThreadIsolation::RegisterJitPage(address1.wrapping_add(size).wrapping_sub(1), 1);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        46,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
        ThreadIsolation::UnregisterJitPage(address1, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_CatchJitPageOverlap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_CatchJitPageOverlap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_CatchJitPageOverlap_Test_test_info_() {
    *ThreadIsolation_CatchJitPageOverlap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7d30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchJitPageOverlap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_7d30::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_CatchJitPageOverlap_Test>>(
                    TestFactoryImpl::<ThreadIsolation_CatchJitPageOverlap_Test>::internal_new_5f4f44a0ebde3dfb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_CatchJitPageOverlap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_JitAllocation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_JitAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_JitAllocation_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_JitAllocation_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_JitAllocation_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_JitAllocation_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_JitAllocation_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_JitAllocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_JitAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolation_JitAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_JitAllocation_Test_vtable {
        destroy: ThreadIsolation_JitAllocation_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_JitAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_JitAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_JitAllocation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::RegisterJitPage(address1, size);
        let address2 = address1.wrapping_add(size);
        ThreadIsolation::RegisterJitPage(address2, size);
        ThreadIsolation::RegisterJitAllocationForTesting(
            address2.wrapping_add(size).wrapping_sub(1),
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::RegisterJitAllocationForTesting(
            address1,
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        // An allocation spanning two pages.
        ThreadIsolation::RegisterJitAllocationForTesting(
            address2.wrapping_sub(1),
            2,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::UnregisterJitPage(address1, size);
        // The spanning allocation should've been released, try to reuse the memory.
        ThreadIsolation::RegisterJitAllocationForTesting(
            address2,
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::UnregisterJitPage(address2, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_JitAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_JitAllocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_JitAllocation_Test_test_info_() {
    *ThreadIsolation_JitAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_125a_b125a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JitAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                50,
            ),
            __Cr_unique_ptr_125a_b125a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_JitAllocation_Test>>(TestFactoryImpl::<
                    ThreadIsolation_JitAllocation_Test,
                >::internal_new_1a7ca(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_JitAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_CatchOOBJitAllocation_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_CatchOOBJitAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_CatchOOBJitAllocation_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_CatchOOBJitAllocation_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_CatchOOBJitAllocation_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_CatchOOBJitAllocation_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_CatchOOBJitAllocation_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_CatchOOBJitAllocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_CatchOOBJitAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolation_CatchOOBJitAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_CatchOOBJitAllocation_Test_vtable {
        destroy: ThreadIsolation_CatchOOBJitAllocation_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_CatchOOBJitAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_CatchOOBJitAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_CatchOOBJitAllocation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::RegisterJitPage(address1, size);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ ThreadIsolation::RegisterJitAllocationForTesting( address1 + size, 1, JitAllocationType::kInstructionStream); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(), 86, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                ThreadIsolation::RegisterJitAllocationForTesting(
                                    address1.wrapping_add(size),
                                    1,
                                    thread_isolation_jit_allocation_type::kInstructionStream,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        86,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
        ThreadIsolation::UnregisterJitPage(address1, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_CatchOOBJitAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_CatchOOBJitAllocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_CatchOOBJitAllocation_Test_test_info_() {
    *ThreadIsolation_CatchOOBJitAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_abfc_8abfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchOOBJitAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                75,
            ),
            __Cr_unique_ptr_abfc_8abfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_CatchOOBJitAllocation_Test>>(
                    TestFactoryImpl::<ThreadIsolation_CatchOOBJitAllocation_Test>::internal_new_8073e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_CatchOOBJitAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_MergeJitPages_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_MergeJitPages_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_MergeJitPages_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_MergeJitPages_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_MergeJitPages_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_MergeJitPages_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_MergeJitPages_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_MergeJitPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_MergeJitPages_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolation_MergeJitPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_MergeJitPages_Test_vtable {
        destroy: ThreadIsolation_MergeJitPages_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_MergeJitPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_MergeJitPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_MergeJitPages_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        let address2 = address1.wrapping_add(size);
        let address3 = address2.wrapping_add(size);
        ThreadIsolation::RegisterJitPage(address2, size);
        ThreadIsolation::RegisterJitPage(address1, size);
        ThreadIsolation::RegisterJitPage(address3, size);
        ThreadIsolation::RegisterJitAllocationForTesting(
            address1,
            3usize.wrapping_mul(size),
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::UnregisterJitAllocationForTesting(address1, 3usize.wrapping_mul(size));
        // Test merge in both directions
        ThreadIsolation::UnregisterJitPage(address2, size);
        ThreadIsolation::RegisterJitPage(address2, size);
        ThreadIsolation::RegisterJitAllocationForTesting(
            address1,
            3usize.wrapping_mul(size),
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::UnregisterJitAllocationForTesting(address1, 3usize.wrapping_mul(size));
        ThreadIsolation::UnregisterJitPage(address2, size);
        ThreadIsolation::UnregisterJitPage(address1, size);
        ThreadIsolation::UnregisterJitPage(address3, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_MergeJitPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_MergeJitPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_MergeJitPages_Test_test_info_() {
    *ThreadIsolation_MergeJitPages_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1801);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeJitPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_1801::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_MergeJitPages_Test>>(TestFactoryImpl::<
                    ThreadIsolation_MergeJitPages_Test,
                >::internal_new_4e518(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_MergeJitPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_FreeRange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_FreeRange_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_FreeRange_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_FreeRange_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_FreeRange_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_FreeRange_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_FreeRange_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_FreeRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_FreeRange_Test_VTABLE: rt::Const<(rt::VTable<ThreadIsolation_FreeRange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadIsolation_FreeRange_Test_vtable {
            destroy: ThreadIsolation_FreeRange_Test::dtor,
            delete: |p0| unsafe {
                ThreadIsolation_FreeRange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ThreadIsolation_FreeRange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadIsolation_FreeRange_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        let address2 = address1.wrapping_add(size);
        let address3 = address2.wrapping_add(size);
        ThreadIsolation::RegisterJitPage(address1, size);
        ThreadIsolation::RegisterJitPage(address2, size);
        ThreadIsolation::RegisterJitPage(address3, size);
        ThreadIsolation::RegisterJitAllocationForTesting(
            address2.wrapping_sub(1),
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::RegisterJitAllocationForTesting(
            address2,
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::RegisterJitAllocationForTesting(
            address2.wrapping_add(1),
            size.wrapping_sub(2),
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::RegisterJitAllocationForTesting(
            address3.wrapping_sub(1),
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        ThreadIsolation::RegisterJitAllocationForTesting(
            address3,
            1,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        {
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(jit_page, address2, size);
            let _jit_page = rt::guard(jit_page);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            143,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut t_5 = rt::room!(WritableFreeSpace);
                WritableJitPage::FreeRange(&raw mut t_5, jit_page, address2, 0);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_9, basic_string<i8>);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            145,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_9.live()
                            }),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            {
                let mut t_10 = rt::room!(WritableFreeSpace);
                WritableJitPage::FreeRange(&raw mut t_10, jit_page, address2, size);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            147,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            // Freeing an already free range should not crash.
            {
                let mut t_15 = rt::room!(WritableFreeSpace);
                WritableJitPage::FreeRange(&raw mut t_15, jit_page, address2, size);
            }
        }
        {
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(jit_page, address1, size);
            let _jit_page_2 = rt::guard(jit_page);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_19, basic_string<i8>);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            153,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_19.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_19.live()
                            }),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut t_20 = rt::room!(WritableFreeSpace);
                WritableJitPage::FreeRange(&raw mut t_20, jit_page, address1, size);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, basic_string<i8>);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            155,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
        }
        {
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(jit_page, address3, size);
            let _jit_page_3 = rt::guard(jit_page);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            159,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut t_29 = rt::room!(WritableFreeSpace);
                WritableJitPage::FreeRange(&raw mut t_29, jit_page, address3, size);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_33, basic_string<i8>);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            161,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_33.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_33.live()
                            }),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
        }
        ThreadIsolation::UnregisterJitPage(address1, size);
        ThreadIsolation::UnregisterJitPage(address2, size);
        ThreadIsolation::UnregisterJitPage(address3, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_FreeRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_FreeRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_FreeRange_Test_test_info_() {
    *ThreadIsolation_FreeRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f3aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_f3aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_FreeRange_Test>>(TestFactoryImpl::<
                    ThreadIsolation_FreeRange_Test,
                >::internal_new_45af0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_FreeRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_InvalidFreeRange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_InvalidFreeRange_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_InvalidFreeRange_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_InvalidFreeRange_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_InvalidFreeRange_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_InvalidFreeRange_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_InvalidFreeRange_Test),
    pub Setup: unsafe fn(*mut ThreadIsolation_InvalidFreeRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_InvalidFreeRange_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolation_InvalidFreeRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_InvalidFreeRange_Test_vtable {
        destroy: ThreadIsolation_InvalidFreeRange_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_InvalidFreeRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_InvalidFreeRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_InvalidFreeRange_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        ThreadIsolation::RegisterJitPage(address1, size);
        ThreadIsolation::RegisterJitAllocationForTesting(
            address1,
            2,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        {
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(jit_page, address1, size);
            let _jit_page = rt::guard(jit_page);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WritableJitPage::Empty(jit_page)),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            181,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"jit_page.Empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            // We should die when trying to partially free an allocation.
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_5, Matcher_string_ref);
                        !DeathTest::Create(
                            c"{ jit_page.FreeRange(address1, 1); }".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                                t_5.live()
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
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    {
                                        let mut t_6 = rt::room!(WritableFreeSpace);
                                        WritableJitPage::FreeRange(&raw mut t_6, jit_page, address1, 1);
                                    }
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            183,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
                break;
            }
            {
                let mut t_10 = rt::room!(WritableFreeSpace);
                WritableJitPage::FreeRange(&raw mut t_10, jit_page, address1, 2);
            }
        }
        ThreadIsolation::UnregisterJitPage(address1, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadIsolation_InvalidFreeRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_InvalidFreeRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_InvalidFreeRange_Test_test_info_() {
    *ThreadIsolation_InvalidFreeRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidFreeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_1f12::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ThreadIsolation_InvalidFreeRange_Test>>(TestFactoryImpl::<
                        ThreadIsolation_InvalidFreeRange_Test,
                    >::internal_new_a7971(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_InvalidFreeRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_TryLookupStartOfJitAllocationAt_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolation_TryLookupStartOfJitAllocationAt_Test),
    pub delete: unsafe fn(*mut ThreadIsolation_TryLookupStartOfJitAllocationAt_Test),
    pub SetUp: unsafe fn(*mut ThreadIsolation_TryLookupStartOfJitAllocationAt_Test),
    pub TearDown: unsafe fn(*mut ThreadIsolation_TryLookupStartOfJitAllocationAt_Test),
    pub TestBody: unsafe fn(*mut ThreadIsolation_TryLookupStartOfJitAllocationAt_Test),
    pub Setup:
        unsafe fn(*mut ThreadIsolation_TryLookupStartOfJitAllocationAt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_vtable {
        destroy: ThreadIsolation_TryLookupStartOfJitAllocationAt_Test::dtor,
        delete: |p0| unsafe {
            ThreadIsolation_TryLookupStartOfJitAllocationAt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadIsolation_TryLookupStartOfJitAllocationAt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadIsolation_TryLookupStartOfJitAllocationAt_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        InitializeThreadIsolation();
        let address1: usize = 0x4100000;
        let size: usize = 0x1000;
        let address2 = address1.wrapping_add(2usize.wrapping_mul(size));
        ThreadIsolation::RegisterJitPage(address1, size);
        ThreadIsolation::RegisterJitPage(address2, size);
        let alloc1 = address1.wrapping_add(0x100);
        let alloc1_size: usize = 0x80;
        ThreadIsolation::RegisterJitAllocationForTesting(
            alloc1,
            alloc1_size,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        let alloc2 = address2.wrapping_add(0x200);
        let alloc2_size: usize = 0x40;
        ThreadIsolation::RegisterJitAllocationForTesting(
            alloc2,
            alloc2_size,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        let wasm_alloc = address1.wrapping_add(0x300);
        let wasm_alloc_size: usize = 0x60;
        ThreadIsolation::RegisterJitAllocationForTesting(
            wasm_alloc,
            wasm_alloc_size,
            thread_isolation_jit_allocation_type::kWasmCode,
        );
        // Outside any JIT page.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1 - 1, JitAllocationType::kInstructionStream)".as_ptr(), c"std::nullopt".as_ptr(), &ThreadIsolation::TryLookupStartOfJitAllocationAt(address1.wrapping_sub(1), thread_isolation_jit_allocation_type::kInstructionStream), nullopt_.p());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1 + size, JitAllocationType::kInstructionStream)".as_ptr(), c"std::nullopt".as_ptr(), &ThreadIsolation::TryLookupStartOfJitAllocationAt(address1.wrapping_add(size), thread_isolation_jit_allocation_type::kInstructionStream), nullopt_.p());
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Inside JIT page 1, outside alloc1.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( address1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                    address1,
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                nullopt_.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 - 1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                    alloc1.wrapping_sub(1),
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                nullopt_.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + alloc1_size, JitAllocationType::kInstructionStream)".as_ptr(), c"std::nullopt".as_ptr(), &ThreadIsolation::TryLookupStartOfJitAllocationAt(alloc1.wrapping_add(alloc1_size), thread_isolation_jit_allocation_type::kInstructionStream), nullopt_.p());
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Inside alloc1.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"alloc1".as_ptr(),
                &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                    alloc1,
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                &raw const alloc1,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + 1, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"alloc1".as_ptr(),
                &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                    alloc1.wrapping_add(1),
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                &raw const alloc1,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1 + alloc1_size - 1, JitAllocationType::kInstructionStream)".as_ptr(), c"alloc1".as_ptr(), &ThreadIsolation::TryLookupStartOfJitAllocationAt(alloc1.wrapping_add(alloc1_size).wrapping_sub(1), thread_isolation_jit_allocation_type::kInstructionStream), &raw const alloc1);
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::StartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)".as_ptr(),
                c"alloc1".as_ptr(),
                &ThreadIsolation::StartOfJitAllocationAt(
                    alloc1,
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                &raw const alloc1,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Looking for kInstructionStream skips Wasm allocations.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( wasm_alloc, JitAllocationType::kInstructionStream)"
                    .as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                    wasm_alloc,
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                nullopt_.p(),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_nullopt_t(
                &raw mut gtest_ar,
                c"ThreadIsolation::StartOfJitAllocationAt( wasm_alloc, JitAllocationType::kInstructionStream)".as_ptr(),
                c"std::nullopt".as_ptr(),
                &ThreadIsolation::StartOfJitAllocationAt(
                    wasm_alloc,
                    thread_isolation_jit_allocation_type::kInstructionStream,
                ),
                nullopt_.p(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        // Explicit type lookup succeeds for matching type.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::TryLookupStartOfJitAllocationAt( wasm_alloc, JitAllocationType::kWasmCode)".as_ptr(),
                c"wasm_alloc".as_ptr(),
                &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                    wasm_alloc,
                    thread_isolation_jit_allocation_type::kWasmCode,
                ),
                &raw const wasm_alloc,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_usize_usize(
                &raw mut gtest_ar,
                c"ThreadIsolation::StartOfJitAllocationAt( wasm_alloc, JitAllocationType::kWasmCode)".as_ptr(),
                c"wasm_alloc".as_ptr(),
                &ThreadIsolation::StartOfJitAllocationAt(wasm_alloc, thread_isolation_jit_allocation_type::kWasmCode),
                &raw const wasm_alloc,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        // While page 1 is locked (e.g., on the interrupted thread), looking up on
        // page 1 returns std::nullopt instead of deadlocking, while looking up on
        // page 2 still succeeds.
        {
            rt::local!(locked_page1, WritableJitPage);
            WritableJitPage::ctor(locked_page1, address1, size);
            let _locked_page1 = rt::guard(locked_page1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_optional_usize_nullopt_t(
                    &raw mut gtest_ar,
                    c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc1, JitAllocationType::kInstructionStream)"
                        .as_ptr(),
                    c"std::nullopt".as_ptr(),
                    &ThreadIsolation::TryLookupStartOfJitAllocationAt(
                        alloc1,
                        thread_isolation_jit_allocation_type::kInstructionStream,
                    ),
                    nullopt_.p(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            271,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_optional_usize_usize(&raw mut gtest_ar, c"ThreadIsolation::TryLookupStartOfJitAllocationAt( alloc2 + 10, JitAllocationType::kInstructionStream)".as_ptr(), c"alloc2".as_ptr(), &ThreadIsolation::TryLookupStartOfJitAllocationAt(alloc2.wrapping_add(10), thread_isolation_jit_allocation_type::kInstructionStream), &raw const alloc2);
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                            274,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        ThreadIsolation::UnregisterJitAllocationForTesting(wasm_alloc, wasm_alloc_size);
        ThreadIsolation::UnregisterJitAllocationForTesting(alloc1, alloc1_size);
        ThreadIsolation::UnregisterJitAllocationForTesting(alloc2, alloc2_size);
        ThreadIsolation::UnregisterJitPage(address1, size);
        ThreadIsolation::UnregisterJitPage(address2, size);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_test_info_() {
    *ThreadIsolation_TryLookupStartOfJitAllocationAt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4570);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadIsolation".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryLookupStartOfJitAllocationAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/thread-isolation-unittest.cc".as_ptr(),
                190,
            ),
            unique_ptr_4570::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadIsolation_TryLookupStartOfJitAllocationAt_Test>>(
                    TestFactoryImpl::<ThreadIsolation_TryLookupStartOfJitAllocationAt_Test>::internal_new_648d4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadIsolation_TryLookupStartOfJitAllocationAt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
