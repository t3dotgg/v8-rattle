// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/platform-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e99c_4e99c, make_unique_T_712, unique_ptr_5e6d, unique_ptr_6845, unique_ptr_DeathTest,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_26e27, __Cr_source_location___impl_value_49c08,
    __Cr_source_location___impl_value_e0b8f,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test),
    pub SetUp: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test),
    pub TearDown: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test),
    pub TestBody: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test),
    pub Setup: unsafe fn(
        *mut FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_vtable {
        destroy: FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test::dtor,
        delete: |p0| unsafe {
            FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let handler = FatalOutOfMemoryHandler::new();
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"handler()".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        16,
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
                                    rt::temp!(t_2, basic_string<i8>);
                                    <basic_string<i8>>::ctor(t_2.p());
                                    FatalOutOfMemoryHandler::call(
                                        &raw const handler,
                                        t_2.live(),
                                        SourceLocation::Current(source_location {
                                            __ptr_: __Cr_source_location___impl_value_26e27.p(),
                                        }),
                                    )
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        16,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
            break;
        }
    }
}

pub static FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_test_info_() {
    *FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e6d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FatalOutOfMemoryHandlerDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefaultHandlerCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_5e6d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test>,
                >(TestFactoryImpl::<
                    FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test,
                >::internal_new_ee764());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FatalOutOfMemoryHandlerDeathTest_DefaultHandlerCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const kHeapNeedle: usize = 0x14;

pub unsafe fn CustomHandler_plain(p0: *const basic_string<i8>, p1: usize, p2: *mut HeapBase) {
    CustomHandler(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn CustomHandler(p1: *const basic_string<i8>, p2: SourceLocation, heap: *mut HeapBase) -> ! {
    if heap == kHeapNeedle as *mut HeapBase {
        rt::fatal!(V8_Fatal, c"cust0m h4ndl3r with matching heap");
    }
    rt::fatal!(V8_Fatal, c"cust0m h4ndl3r")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test),
    pub SetUp: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test),
    pub TearDown: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test),
    pub TestBody: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test),
    pub Setup: unsafe fn(
        *mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_vtable {
        destroy: FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test::dtor,
        delete: |p0| unsafe {
            FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut handler = FatalOutOfMemoryHandler::new();
        FatalOutOfMemoryHandler::SetCustomHandler(&raw mut handler, Some(CustomHandler_plain));
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"handler()".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"cust0m h4ndl3r".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        36,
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
                                    rt::temp!(t_2, basic_string<i8>);
                                    <basic_string<i8>>::ctor(t_2.p());
                                    FatalOutOfMemoryHandler::call(
                                        &raw const handler,
                                        t_2.live(),
                                        SourceLocation::Current(source_location {
                                            __ptr_: __Cr_source_location___impl_value_49c08.p(),
                                        }),
                                    )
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        36,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
            break;
        }
    }
}

pub static FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_test_info_() {
    *FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6845);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FatalOutOfMemoryHandlerDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CustomHandlerCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_6845::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test>,
                >(TestFactoryImpl::<
                    FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test,
                >::internal_new_d5da5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FatalOutOfMemoryHandlerDeathTest_CustomHandlerCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_vtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test),
    pub SetUp: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test),
    pub TearDown: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test),
    pub TestBody: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test),
    pub Setup: unsafe fn(
        *mut FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_vtable {
        destroy: FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test::dtor,
        delete: |p0| unsafe {
            FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut handler = FatalOutOfMemoryHandler::new_HeapBase_ptr(kHeapNeedle as *mut HeapBase);
        FatalOutOfMemoryHandler::SetCustomHandler(&raw mut handler, Some(CustomHandler_plain));
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"handler()".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"cust0m h4ndl3r with matching heap".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        42,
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
                                    rt::temp!(t_2, basic_string<i8>);
                                    <basic_string<i8>>::ctor(t_2.p());
                                    FatalOutOfMemoryHandler::call(
                                        &raw const handler,
                                        t_2.live(),
                                        SourceLocation::Current(source_location {
                                            __ptr_: __Cr_source_location___impl_value_e0b8f.p(),
                                        }),
                                    )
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        42,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
            break;
        }
    }
}

pub static FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_test_info_() {
    *FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e99c_4e99c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FatalOutOfMemoryHandlerDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CustomHandlerWithHeapState".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                39,
            ),
            __Cr_unique_ptr_e99c_4e99c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test>,
                >(TestFactoryImpl::<
                    FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test,
                >::internal_new_4593f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FatalOutOfMemoryHandlerDeathTest_CustomHandlerWithHeapState_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
