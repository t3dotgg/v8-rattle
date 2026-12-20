// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/platform-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest,
    UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest,
    UniquePtrFatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::base::logging::v8_fatal;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_11_VALUE, SOURCE_LOCATION_IMPL_129_VALUE, SOURCE_LOCATION_IMPL_540_VALUE,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest {
    pub base: Test,
}

impl FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let handler = FatalOutOfMemoryHandler::new();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"handler()".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    <basic_string<i8>>::construct(t.p());
                                    FatalOutOfMemoryHandler::call(
                                        &raw const handler,
                                        t.live(),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_11_VALUE.p(),
                                        }),
                                    )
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
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        16,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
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
        rt::temp!(t_4, UniquePtrFatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"FatalOutOfMemoryHandlerDeathTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DefaultHandlerCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrFatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest>,
                >(TestFactoryImplVtable::<
                    FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest,
                >::new_fatal_out_of_memory_handler_death_test_default_handler_crashes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_DEFAULT_HANDLER_CRASHES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTestVtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub set_up: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub tear_down: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub test_body: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub setup:
        unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_DEFAULT_HANDLER_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTestVtable {
        destroy: FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest::destroy,
        delete: |p0| unsafe {
            FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const HEAP_NEEDLE: usize = 0x14;

pub unsafe fn custom_handler_plain(p0: *const basic_string<i8>, p1: usize, p2: *mut HeapBase) {
    custom_handler(p0, rt::same_bytes(p1), p2)
}

pub unsafe fn custom_handler(p1: *const basic_string<i8>, p2: SourceLocation, heap: *mut HeapBase) -> ! {
    if heap == HEAP_NEEDLE as *mut HeapBase {
        rt::fatal!(v8_fatal, c"cust0m h4ndl3r with matching heap");
    }
    rt::fatal!(v8_fatal, c"cust0m h4ndl3r")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest {
    pub base: Test,
}

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut handler = FatalOutOfMemoryHandler::new();
        FatalOutOfMemoryHandler::set_custom_handler(&raw mut handler, Some(custom_handler_plain));
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"handler()".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"cust0m h4ndl3r".as_ptr());
                            t.live()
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
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    <basic_string<i8>>::construct(t.p());
                                    FatalOutOfMemoryHandler::call(
                                        &raw const handler,
                                        t.live(),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_129_VALUE.p(),
                                        }),
                                    )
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
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        36,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_fatal_out_of_memory_handler_death_test_custom_handler_crashes_test_test_info() {
    *FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"FatalOutOfMemoryHandlerDeathTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CustomHandlerCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest>>(TestFactoryImplVtable::<FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest>::new_fatal_out_of_memory_handler_death_test_custom_handler_crashes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTestVtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub set_up: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub tear_down: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub test_body: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub setup:
        unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTestVtable {
        destroy: FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest::destroy,
        delete: |p0| unsafe {
            FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest {
    pub base: Test,
}

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut handler = FatalOutOfMemoryHandler::with_heap(HEAP_NEEDLE as *mut HeapBase);
        FatalOutOfMemoryHandler::set_custom_handler(&raw mut handler, Some(custom_handler_plain));
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"handler()".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"cust0m h4ndl3r with matching heap".as_ptr());
                            t.live()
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
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    <basic_string<i8>>::construct(t.p());
                                    FatalOutOfMemoryHandler::call(
                                        &raw const handler,
                                        t.live(),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_540_VALUE.p(),
                                        }),
                                    )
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
                        c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                        42,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_fatal_out_of_memory_handler_death_test_custom_handler_with_heap_state_test_test_info() {
    *FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"FatalOutOfMemoryHandlerDeathTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CustomHandlerWithHeapState".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/platform-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest>>(TestFactoryImplVtable::<FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest>::new_fatal_out_of_memory_handler_death_test_custom_handler_with_heap_state_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTestVtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub set_up: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub tear_down: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub test_body: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub setup: unsafe fn(
        *mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTestVtable {
        destroy: FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest::destroy,
        delete: |p0| unsafe {
            FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
