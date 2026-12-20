// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/page-memory-unittest.cc

use crate::include::v8_platform;
use crate::lib::memory::{
    UniquePtrMemoryRegionTestConstructTest, UniquePtrMemoryRegionTestContainsAddressTest,
    UniquePtrMemoryRegionTestContainsMemoryRegionTest,
    UniquePtrPageBackendDeathTestDestructingBackendDestroysPageMemoryTest,
    UniquePtrPageBackendDeathTestReservationIsFreedTest, UniquePtrPageBackendPoolTestAddTakeTest,
    UniquePtrPageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest,
    UniquePtrPageBackendPoolTestConstructorEmptyTest, UniquePtrPageBackendPoolTestPoolMemoryAccountingTest,
    UniquePtrPageBackendTestAllocateLargeTest, UniquePtrPageBackendTestAllocateNormalUsesPoolTest,
    UniquePtrPageBackendTestLookupLargeTest, UniquePtrPageBackendTestLookupNormalTest,
    UniquePtrPageBackendTreeTestAddLargeLookupRemoveTest, UniquePtrPageBackendTreeTestAddLookupRemoveMultipleTest,
    UniquePtrPageBackendTreeTestAddNormalLookupRemoveTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::macros::round_up_usize;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE;
use crate::src::heap::cppgc_internal::page_memory::{
    MemoryRegion, NormalPageMemoryPool, PageBackend, PageMemoryRegion, PageMemoryRegionTree,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3, cmp_helper_ne_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestConstructTest {
    pub base: Test,
}

impl MemoryRegionTestConstructTest {
    pub unsafe fn test_body(this: *mut Self) {
        let size: usize = 17;
        rt::local!(dummy, [u8; 17]);
        let region = MemoryRegion::new(dummy as *mut u8, size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[u8; 17], *mut u8>(
                &raw mut gtest_ar,
                c"dummy".as_ptr(),
                c"region.base()".as_ptr(),
                dummy,
                &region.base(),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"region.size()".as_ptr(),
                &raw const size,
                &region.size(),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"dummy + kSize".as_ptr(),
                c"region.end()".as_ptr(),
                &(dummy as *mut u8).add(size),
                &region.end(),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemoryRegionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Construct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                16,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrMemoryRegionTestConstructTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemoryRegionTestConstructTest>,
                    UniquePtrMemoryRegionTestConstructTest,
                >(
                    TestFactoryImpl::<MemoryRegionTestConstructTest>::new_memory_region_test_construct_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemoryRegionTestConstructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MEMORY_REGION_TEST_CONSTRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestConstructTestVtable {
    pub destroy: unsafe fn(*mut MemoryRegionTestConstructTest),
    pub delete: unsafe fn(*mut MemoryRegionTestConstructTest),
    pub set_up: unsafe fn(*mut MemoryRegionTestConstructTest),
    pub tear_down: unsafe fn(*mut MemoryRegionTestConstructTest),
    pub test_body: unsafe fn(*mut MemoryRegionTestConstructTest),
    pub setup: unsafe fn(*mut MemoryRegionTestConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REGION_TEST_CONSTRUCT_TEST_VTABLE: rt::Const<(rt::VTable<MemoryRegionTestConstructTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryRegionTestConstructTestVtable {
            destroy: MemoryRegionTestConstructTest::destroy,
            delete: |p0| unsafe {
                MemoryRegionTestConstructTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemoryRegionTestConstructTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn at_offset(base: *mut u8, offset: isize) -> *mut u8 {
    (base as usize as isize).wrapping_add(offset) as usize as *mut u8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestContainsAddressTest {
    pub base: Test,
}

impl MemoryRegionTestContainsAddressTest {
    pub unsafe fn test_body(this: *mut Self) {
        let size: usize = 7;
        rt::local!(dummy, [u8; 7]);
        let region = MemoryRegion::new(dummy as *mut u8, size);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains(at_offset(dummy as *mut u8, -1))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        37,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(AtOffset(dummy, -1))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains(dummy as *const u8)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        38,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(dummy)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains((dummy as *mut u8).add(size).sub(1))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        39,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(dummy + kSize - 1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        region.contains(at_offset(dummy as *mut u8, size as isize))
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        40,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(AtOffset(dummy, kSize))".as_ptr(),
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
    }
}

pub static MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_region_test_contains_address_test_test_info() {
    *MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryRegionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ContainsAddress".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 33)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 33), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 33), UniquePtrMemoryRegionTestContainsAddressTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryRegionTestContainsAddressTest>, UniquePtrMemoryRegionTestContainsAddressTest>(TestFactoryImpl::<MemoryRegionTestContainsAddressTest>::new_memory_region_test_contains_address_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryRegionTestContainsAddressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestContainsAddressTestVtable {
    pub destroy: unsafe fn(*mut MemoryRegionTestContainsAddressTest),
    pub delete: unsafe fn(*mut MemoryRegionTestContainsAddressTest),
    pub set_up: unsafe fn(*mut MemoryRegionTestContainsAddressTest),
    pub tear_down: unsafe fn(*mut MemoryRegionTestContainsAddressTest),
    pub test_body: unsafe fn(*mut MemoryRegionTestContainsAddressTest),
    pub setup: unsafe fn(*mut MemoryRegionTestContainsAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryRegionTestContainsAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryRegionTestContainsAddressTestVtable {
        destroy: MemoryRegionTestContainsAddressTest::destroy,
        delete: |p0| unsafe {
            MemoryRegionTestContainsAddressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryRegionTestContainsAddressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestContainsMemoryRegionTest {
    pub base: Test,
}

impl MemoryRegionTestContainsMemoryRegionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let size: usize = 7;
        rt::local!(dummy, [u8; 7]);
        let region = MemoryRegion::new(dummy as *mut u8, size);
        let contained_region1 = MemoryRegion::new(dummy as *mut u8, 7 - 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains_memory_region(contained_region1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        48,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(contained_region1)".as_ptr(),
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
        let contained_region2 = MemoryRegion::new((dummy as *mut u8).add(1), 7 - 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains_memory_region(contained_region2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        50,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(contained_region2)".as_ptr(),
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
        let not_contained_region1 = MemoryRegion::new(at_offset(dummy as *mut u8, -1), size);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains_memory_region(not_contained_region1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        52,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(not_contained_region1)".as_ptr(),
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
        let not_contained_region2 = MemoryRegion::new(at_offset(dummy as *mut u8, size as isize), 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(region.contains_memory_region(not_contained_region2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        54,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region.Contains(not_contained_region2)".as_ptr(),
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
    }
}

pub static MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_region_test_contains_memory_region_test_test_info() {
    *MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryRegionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ContainsMemoryRegion".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 43)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 43), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 43), UniquePtrMemoryRegionTestContainsMemoryRegionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryRegionTestContainsMemoryRegionTest>, UniquePtrMemoryRegionTestContainsMemoryRegionTest>(TestFactoryImpl::<MemoryRegionTestContainsMemoryRegionTest>::new_memory_region_test_contains_memory_region_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryRegionTestContainsMemoryRegionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestContainsMemoryRegionTestVtable {
    pub destroy: unsafe fn(*mut MemoryRegionTestContainsMemoryRegionTest),
    pub delete: unsafe fn(*mut MemoryRegionTestContainsMemoryRegionTest),
    pub set_up: unsafe fn(*mut MemoryRegionTestContainsMemoryRegionTest),
    pub tear_down: unsafe fn(*mut MemoryRegionTestContainsMemoryRegionTest),
    pub test_body: unsafe fn(*mut MemoryRegionTestContainsMemoryRegionTest),
    pub setup: unsafe fn(*mut MemoryRegionTestContainsMemoryRegionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryRegionTestContainsMemoryRegionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryRegionTestContainsMemoryRegionTestVtable {
        destroy: MemoryRegionTestContainsMemoryRegionTest::destroy,
        delete: |p0| unsafe {
            MemoryRegionTestContainsMemoryRegionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryRegionTestContainsMemoryRegionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[inline(never)]
pub unsafe fn access(u: *const u8) -> u8 { rt::load_volatile(u) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTestReservationIsFreedTest {
    pub base: Test,
}

impl PageBackendDeathTestReservationIsFreedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // Full sequence as part of the death test macro as otherwise, the macro
        // may expand to statements that re-purpose the previously freed memory
        // and thus not crash.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"v8::base::PageAllocator allocator; Address base; { PageBackend backend(allocator, allocator); base = backend.TryAllocateLargePageMemory(1024); } access(*base);".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 72, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                rt::local!(allocator = PageAllocator::construct());
                                let base: *mut u8 = {
                                    rt::object!(
                                        backend = PageBackend::construct(
                                            allocator as *mut v8_platform::PageAllocator,
                                            allocator as *mut v8_platform::PageAllocator
                                        )
                                    );
                                    PageBackend::try_allocate_large_page_memory(backend, 1024)
                                };
                                access(base);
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        72,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_death_test_reservation_is_freed_test_test_info() {
    *PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReservationIsFreed".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 63)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 63), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 63), UniquePtrPageBackendDeathTestReservationIsFreedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendDeathTestReservationIsFreedTest>, UniquePtrPageBackendDeathTestReservationIsFreedTest>(TestFactoryImpl::<PageBackendDeathTestReservationIsFreedTest>::new_page_backend_death_test_reservation_is_freed_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendDeathTestReservationIsFreedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTestReservationIsFreedTestVtable {
    pub destroy: unsafe fn(*mut PageBackendDeathTestReservationIsFreedTest),
    pub delete: unsafe fn(*mut PageBackendDeathTestReservationIsFreedTest),
    pub set_up: unsafe fn(*mut PageBackendDeathTestReservationIsFreedTest),
    pub tear_down: unsafe fn(*mut PageBackendDeathTestReservationIsFreedTest),
    pub test_body: unsafe fn(*mut PageBackendDeathTestReservationIsFreedTest),
    pub setup: unsafe fn(*mut PageBackendDeathTestReservationIsFreedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendDeathTestReservationIsFreedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendDeathTestReservationIsFreedTestVtable {
        destroy: PageBackendDeathTestReservationIsFreedTest::destroy,
        delete: |p0| unsafe {
            PageBackendDeathTestReservationIsFreedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendDeathTestReservationIsFreedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTestAddNormalLookupRemoveTest {
    pub base: Test,
}

impl PageBackendTreeTestAddNormalLookupRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let writable_base = PageBackend::try_allocate_normal_page_memory(backend);
        let reserved_base = writable_base;
        let tree = PageBackend::get_page_memory_region_tree_for_testing(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(tree, reserved_base)).base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base + kPageSize - 1)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(tree, reserved_base.add(PAGE_SIZE).sub(1)))
                    .base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base.sub(1)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + kPageSize)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base.add(PAGE_SIZE)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        PageBackend::free_normal_page_memory(backend, writable_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + kPageSize - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base.add(PAGE_SIZE).sub(1)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_tree_test_add_normal_lookup_remove_test_test_info() {
    *PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendTreeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AddNormalLookupRemove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 75)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 75), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 75), UniquePtrPageBackendTreeTestAddNormalLookupRemoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendTreeTestAddNormalLookupRemoveTest>, UniquePtrPageBackendTreeTestAddNormalLookupRemoveTest>(TestFactoryImpl::<PageBackendTreeTestAddNormalLookupRemoveTest>::new_page_backend_tree_test_add_normal_lookup_remove_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendTreeTestAddNormalLookupRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTestAddNormalLookupRemoveTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTreeTestAddNormalLookupRemoveTest),
    pub delete: unsafe fn(*mut PageBackendTreeTestAddNormalLookupRemoveTest),
    pub set_up: unsafe fn(*mut PageBackendTreeTestAddNormalLookupRemoveTest),
    pub tear_down: unsafe fn(*mut PageBackendTreeTestAddNormalLookupRemoveTest),
    pub test_body: unsafe fn(*mut PageBackendTreeTestAddNormalLookupRemoveTest),
    pub setup: unsafe fn(*mut PageBackendTreeTestAddNormalLookupRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendTreeTestAddNormalLookupRemoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTreeTestAddNormalLookupRemoveTestVtable {
        destroy: PageBackendTreeTestAddNormalLookupRemoveTest::destroy,
        delete: |p0| unsafe {
            PageBackendTreeTestAddNormalLookupRemoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendTreeTestAddNormalLookupRemoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTestAddLargeLookupRemoveTest {
    pub base: Test,
}

impl PageBackendTreeTestAddLargeLookupRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        let large_size: usize = 5012;
        let allocated_page_size = round_up_usize(large_size, PageAllocator::allocate_page_size(allocator) as isize);
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let writable_base = PageBackend::try_allocate_large_page_memory(backend, large_size);
        let reserved_base = writable_base;
        let tree = PageBackend::get_page_memory_region_tree_for_testing(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(tree, reserved_base)).base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_base".as_ptr(),
                c"tree.Lookup(reserved_base + allocated_page_size - 1)->region().base()".as_ptr(),
                &raw const reserved_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(
                    tree,
                    reserved_base.add(allocated_page_size).sub(1),
                ))
                .base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base.sub(1)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + allocated_page_size)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base.add(allocated_page_size)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        PageBackend::free_large_page_memory(backend, writable_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_base + allocated_page_size - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_base.add(allocated_page_size).sub(1)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_tree_test_add_large_lookup_remove_test_test_info() {
    *PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendTreeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AddLargeLookupRemove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 91)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 91), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 91), UniquePtrPageBackendTreeTestAddLargeLookupRemoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendTreeTestAddLargeLookupRemoveTest>, UniquePtrPageBackendTreeTestAddLargeLookupRemoveTest>(TestFactoryImpl::<PageBackendTreeTestAddLargeLookupRemoveTest>::new_page_backend_tree_test_add_large_lookup_remove_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendTreeTestAddLargeLookupRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTestAddLargeLookupRemoveTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTreeTestAddLargeLookupRemoveTest),
    pub delete: unsafe fn(*mut PageBackendTreeTestAddLargeLookupRemoveTest),
    pub set_up: unsafe fn(*mut PageBackendTreeTestAddLargeLookupRemoveTest),
    pub tear_down: unsafe fn(*mut PageBackendTreeTestAddLargeLookupRemoveTest),
    pub test_body: unsafe fn(*mut PageBackendTreeTestAddLargeLookupRemoveTest),
    pub setup: unsafe fn(*mut PageBackendTreeTestAddLargeLookupRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendTreeTestAddLargeLookupRemoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTreeTestAddLargeLookupRemoveTestVtable {
        destroy: PageBackendTreeTestAddLargeLookupRemoveTest::destroy,
        delete: |p0| unsafe {
            PageBackendTreeTestAddLargeLookupRemoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendTreeTestAddLargeLookupRemoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTestAddLookupRemoveMultipleTest {
    pub base: Test,
}

impl PageBackendTreeTestAddLookupRemoveMultipleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        let large_size: usize = 3127;
        let allocated_page_size = round_up_usize(large_size, PageAllocator::allocate_page_size(allocator) as isize);
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let tree = PageBackend::get_page_memory_region_tree_for_testing(backend);
        let writable_normal_base = PageBackend::try_allocate_normal_page_memory(backend);
        let reserved_normal_base = writable_normal_base;
        let writable_large_base = PageBackend::try_allocate_large_page_memory(backend, large_size);
        let reserved_large_base = writable_large_base;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_normal_base".as_ptr(),
                c"tree.Lookup(reserved_normal_base)->region().base()".as_ptr(),
                &raw const reserved_normal_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(tree, reserved_normal_base)).base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_normal_base".as_ptr(),
                c"tree.Lookup(reserved_normal_base + kPageSize - 1)->region().base()".as_ptr(),
                &raw const reserved_normal_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(
                    tree,
                    reserved_normal_base.add(PAGE_SIZE).sub(1),
                ))
                .base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base)->region().base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(tree, reserved_large_base)).base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base + allocated_page_size - 1) ->region() .base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(
                    tree,
                    reserved_large_base.add(allocated_page_size).sub(1),
                ))
                .base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        PageBackend::free_normal_page_memory(backend, writable_normal_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base)->region().base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(tree, reserved_large_base)).base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"reserved_large_base".as_ptr(),
                c"tree.Lookup(reserved_large_base + allocated_page_size - 1) ->region() .base()".as_ptr(),
                &raw const reserved_large_base,
                &PageMemoryRegion::region(PageMemoryRegionTree::lookup(
                    tree,
                    reserved_large_base.add(allocated_page_size).sub(1),
                ))
                .base(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        PageBackend::free_large_page_memory(backend, writable_large_base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_large_base)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_large_base),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"tree.Lookup(reserved_large_base + allocated_page_size - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageMemoryRegionTree::lookup(tree, reserved_large_base.add(allocated_page_size).sub(1)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_page_backend_tree_test_add_lookup_remove_multiple_test_test_info() {
    *PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendTreeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AddLookupRemoveMultiple".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 111)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 111), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 111), UniquePtrPageBackendTreeTestAddLookupRemoveMultipleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendTreeTestAddLookupRemoveMultipleTest>, UniquePtrPageBackendTreeTestAddLookupRemoveMultipleTest>(TestFactoryImpl::<PageBackendTreeTestAddLookupRemoveMultipleTest>::new_page_backend_tree_test_add_lookup_remove_multiple_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendTreeTestAddLookupRemoveMultipleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTreeTestAddLookupRemoveMultipleTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTreeTestAddLookupRemoveMultipleTest),
    pub delete: unsafe fn(*mut PageBackendTreeTestAddLookupRemoveMultipleTest),
    pub set_up: unsafe fn(*mut PageBackendTreeTestAddLookupRemoveMultipleTest),
    pub tear_down: unsafe fn(*mut PageBackendTreeTestAddLookupRemoveMultipleTest),
    pub test_body: unsafe fn(*mut PageBackendTreeTestAddLookupRemoveMultipleTest),
    pub setup: unsafe fn(*mut PageBackendTreeTestAddLookupRemoveMultipleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendTreeTestAddLookupRemoveMultipleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTreeTestAddLookupRemoveMultipleTestVtable {
        destroy: PageBackendTreeTestAddLookupRemoveMultipleTest::destroy,
        delete: |p0| unsafe {
            PageBackendTreeTestAddLookupRemoveMultipleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendTreeTestAddLookupRemoveMultipleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestConstructorEmptyTest {
    pub base: Test,
}

impl PageBackendPoolTestConstructorEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let pool = PageBackend::page_pool(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<PageMemoryRegion>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"pool.Take()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                NormalPageMemoryPool::take(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_constructor_empty_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConstructorEmpty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 152)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 152), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 152), UniquePtrPageBackendPoolTestConstructorEmptyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendPoolTestConstructorEmptyTest>, UniquePtrPageBackendPoolTestConstructorEmptyTest>(TestFactoryImpl::<PageBackendPoolTestConstructorEmptyTest>::new_page_backend_pool_test_constructor_empty_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendPoolTestConstructorEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestConstructorEmptyTestVtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTestConstructorEmptyTest),
    pub delete: unsafe fn(*mut PageBackendPoolTestConstructorEmptyTest),
    pub set_up: unsafe fn(*mut PageBackendPoolTestConstructorEmptyTest),
    pub tear_down: unsafe fn(*mut PageBackendPoolTestConstructorEmptyTest),
    pub test_body: unsafe fn(*mut PageBackendPoolTestConstructorEmptyTest),
    pub setup: unsafe fn(*mut PageBackendPoolTestConstructorEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendPoolTestConstructorEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendPoolTestConstructorEmptyTestVtable {
        destroy: PageBackendPoolTestConstructorEmptyTest::destroy,
        delete: |p0| unsafe {
            PageBackendPoolTestConstructorEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendPoolTestConstructorEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestAddTakeTest {
    pub base: Test,
}

impl PageBackendPoolTestAddTakeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let pool = PageBackend::page_pool(backend);
        let raw_pool = NormalPageMemoryPool::get_raw_pool_for_testing(pool);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        165,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        let writable_base1 = PageBackend::try_allocate_normal_page_memory(backend);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        167,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        PageBackend::free_normal_page_memory(backend, writable_base1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        170,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<PageMemoryRegion>(*vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::index_mut(
                        raw_pool, 0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        171,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool[0]".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"raw_pool[0]->region().base()".as_ptr(),
                c"writable_base1".as_ptr(),
                &PageMemoryRegion::region(
                    *vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::index_mut(raw_pool, 0),
                )
                .base(),
                &raw const writable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let writable_base2 = PageBackend::try_allocate_normal_page_memory(backend);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        175,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"writable_base1".as_ptr(),
                c"writable_base2".as_ptr(),
                &raw const writable_base1,
                &raw const writable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_add_take_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AddTake".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                159,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrPageBackendPoolTestAddTakeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<PageBackendPoolTestAddTakeTest>,
                    UniquePtrPageBackendPoolTestAddTakeTest,
                >(
                    TestFactoryImpl::<PageBackendPoolTestAddTakeTest>::new_page_backend_pool_test_add_take_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendPoolTestAddTakeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestAddTakeTestVtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTestAddTakeTest),
    pub delete: unsafe fn(*mut PageBackendPoolTestAddTakeTest),
    pub set_up: unsafe fn(*mut PageBackendPoolTestAddTakeTest),
    pub tear_down: unsafe fn(*mut PageBackendPoolTestAddTakeTest),
    pub test_body: unsafe fn(*mut PageBackendPoolTestAddTakeTest),
    pub setup: unsafe fn(*mut PageBackendPoolTestAddTakeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_VTABLE: rt::Const<(rt::VTable<PageBackendPoolTestAddTakeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageBackendPoolTestAddTakeTestVtable {
            destroy: PageBackendPoolTestAddTakeTest::destroy,
            delete: |p0| unsafe {
                PageBackendPoolTestAddTakeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageBackendPoolTestAddTakeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest {
    pub base: Test,
}

impl PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let pool = PageBackend::page_pool(backend);
        let raw_pool = NormalPageMemoryPool::get_raw_pool_for_testing(pool);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        185,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        let writable_base1 = PageBackend::try_allocate_normal_page_memory(backend);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        187,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        PageBackend::free_normal_page_memory(backend, writable_base1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        191,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<PageMemoryRegion>(*vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::index_mut(
                        raw_pool, 0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        192,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool[0]".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"raw_pool[0]->region().base()".as_ptr(),
                c"writable_base1".as_ptr(),
                &PageMemoryRegion::region(
                    *vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::index_mut(raw_pool, 0),
                )
                .base(),
                &raw const writable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let size = PageMemoryRegion::region(
            *vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::index_mut(raw_pool, 0),
        )
        .size();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &raw const size,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        PageBackend::release_pooled_pages(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        199,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        let writable_base2 = PageBackend::try_allocate_normal_page_memory(backend);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vector::<
                        *mut PageMemoryRegion,
                        allocator<*mut PageMemoryRegion>,
                    >::empty(raw_pool)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc"),
                        202,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_pool.empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // After release_pooled_pages() the memory is returned to the OS.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writable_base2".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Should not die: memory is writable.
        rt::memset(writable_base2 as *mut rt::c_void, 12i32, size);
        PageBackend::free_normal_page_memory(backend, writable_base2);
    }
}

pub static PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_add_take_with_release_pooled_pages_in_between_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AddTakeWithReleasePooledPagesInBetween".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 179)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 179), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 179), UniquePtrPageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest>, UniquePtrPageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest>(TestFactoryImpl::<PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest>::new_page_backend_pool_test_add_take_with_release_pooled_pages_in_between_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTestVtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest),
    pub delete: unsafe fn(*mut PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest),
    pub set_up: unsafe fn(*mut PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest),
    pub tear_down: unsafe fn(*mut PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest),
    pub test_body: unsafe fn(*mut PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest),
    pub setup: unsafe fn(
        *mut PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTestVtable {
        destroy: PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest::destroy,
        delete: |p0| unsafe {
            PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestPoolMemoryAccountingTest {
    pub base: Test,
}

impl PageBackendPoolTestPoolMemoryAccountingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let pool = PageBackend::page_pool(backend);
        let writable_base1 = PageBackend::try_allocate_normal_page_memory(backend);
        let writable_base2 = PageBackend::try_allocate_normal_page_memory(backend);
        PageBackend::free_normal_page_memory(backend, writable_base1);
        PageBackend::free_normal_page_memory(backend, writable_base2);
        let normal_page_size =
            PageMemoryRegion::region(*vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::index_mut(
                NormalPageMemoryPool::get_raw_pool_for_testing(pool),
                0,
            ))
            .size();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * normal_page_size".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &2usize.wrapping_mul(normal_page_size),
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        PageBackend::release_pooled_pages(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let writable_base3 = PageBackend::try_allocate_normal_page_memory(backend);
        PageBackend::free_normal_page_memory(backend, writable_base3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"normal_page_size".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &raw const normal_page_size,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        PageBackend::release_pooled_pages(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"pool.PooledMemory()".as_ptr(),
                &0,
                &NormalPageMemoryPool::pooled_memory(pool),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_pool_memory_accounting_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendPoolTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PoolMemoryAccounting".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 211)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 211), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 211), UniquePtrPageBackendPoolTestPoolMemoryAccountingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendPoolTestPoolMemoryAccountingTest>, UniquePtrPageBackendPoolTestPoolMemoryAccountingTest>(TestFactoryImpl::<PageBackendPoolTestPoolMemoryAccountingTest>::new_page_backend_pool_test_pool_memory_accounting_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendPoolTestPoolMemoryAccountingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendPoolTestPoolMemoryAccountingTestVtable {
    pub destroy: unsafe fn(*mut PageBackendPoolTestPoolMemoryAccountingTest),
    pub delete: unsafe fn(*mut PageBackendPoolTestPoolMemoryAccountingTest),
    pub set_up: unsafe fn(*mut PageBackendPoolTestPoolMemoryAccountingTest),
    pub tear_down: unsafe fn(*mut PageBackendPoolTestPoolMemoryAccountingTest),
    pub test_body: unsafe fn(*mut PageBackendPoolTestPoolMemoryAccountingTest),
    pub setup: unsafe fn(*mut PageBackendPoolTestPoolMemoryAccountingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendPoolTestPoolMemoryAccountingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendPoolTestPoolMemoryAccountingTestVtable {
        destroy: PageBackendPoolTestPoolMemoryAccountingTest::destroy,
        delete: |p0| unsafe {
            PageBackendPoolTestPoolMemoryAccountingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendPoolTestPoolMemoryAccountingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestAllocateNormalUsesPoolTest {
    pub base: Test,
}

impl PageBackendTestAllocateNormalUsesPoolTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let writeable_base1 = PageBackend::try_allocate_normal_page_memory(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        PageBackend::free_normal_page_memory(backend, writeable_base1);
        let writeable_base2 = PageBackend::try_allocate_normal_page_memory(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base2".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"writeable_base1".as_ptr(),
                c"writeable_base2".as_ptr(),
                &raw const writeable_base1,
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_allocate_normal_uses_pool_test_test_info() {
    *PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocateNormalUsesPool".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 233)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 233), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(), 233), UniquePtrPageBackendTestAllocateNormalUsesPoolTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PageBackendTestAllocateNormalUsesPoolTest>, UniquePtrPageBackendTestAllocateNormalUsesPoolTest>(TestFactoryImpl::<PageBackendTestAllocateNormalUsesPoolTest>::new_page_backend_test_allocate_normal_uses_pool_test())).0) as *mut TestFactoryBase)
    };
}

impl PageBackendTestAllocateNormalUsesPoolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestAllocateNormalUsesPoolTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTestAllocateNormalUsesPoolTest),
    pub delete: unsafe fn(*mut PageBackendTestAllocateNormalUsesPoolTest),
    pub set_up: unsafe fn(*mut PageBackendTestAllocateNormalUsesPoolTest),
    pub tear_down: unsafe fn(*mut PageBackendTestAllocateNormalUsesPoolTest),
    pub test_body: unsafe fn(*mut PageBackendTestAllocateNormalUsesPoolTest),
    pub setup: unsafe fn(*mut PageBackendTestAllocateNormalUsesPoolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendTestAllocateNormalUsesPoolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTestAllocateNormalUsesPoolTestVtable {
        destroy: PageBackendTestAllocateNormalUsesPoolTest::destroy,
        delete: |p0| unsafe {
            PageBackendTestAllocateNormalUsesPoolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendTestAllocateNormalUsesPoolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestAllocateLargeTest {
    pub base: Test,
}

impl PageBackendTestAllocateLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let writeable_base1 = PageBackend::try_allocate_large_page_memory(backend, 13731);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base1,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let writeable_base2 = PageBackend::try_allocate_large_page_memory(backend, 9478);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"writeable_base2".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<u8>(
                &raw mut gtest_ar,
                c"writeable_base1".as_ptr(),
                c"writeable_base2".as_ptr(),
                &raw const writeable_base1,
                &raw const writeable_base2,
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        PageBackend::free_large_page_memory(backend, writeable_base1);
        PageBackend::free_large_page_memory(backend, writeable_base2);
    }
}

pub static PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_allocate_large_test_test_info() {
    *PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AllocateLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                244,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrPageBackendTestAllocateLargeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<PageBackendTestAllocateLargeTest>,
                    UniquePtrPageBackendTestAllocateLargeTest,
                >(
                    TestFactoryImpl::<PageBackendTestAllocateLargeTest>::new_page_backend_test_allocate_large_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTestAllocateLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestAllocateLargeTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTestAllocateLargeTest),
    pub delete: unsafe fn(*mut PageBackendTestAllocateLargeTest),
    pub set_up: unsafe fn(*mut PageBackendTestAllocateLargeTest),
    pub tear_down: unsafe fn(*mut PageBackendTestAllocateLargeTest),
    pub test_body: unsafe fn(*mut PageBackendTestAllocateLargeTest),
    pub setup: unsafe fn(*mut PageBackendTestAllocateLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendTestAllocateLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTestAllocateLargeTestVtable {
        destroy: PageBackendTestAllocateLargeTest::destroy,
        delete: |p0| unsafe {
            PageBackendTestAllocateLargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendTestAllocateLargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestLookupNormalTest {
    pub base: Test,
}

impl PageBackendTestLookupNormalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let writeable_base = PageBackend::try_allocate_normal_page_memory(backend);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend.Lookup(writeable_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::lookup(backend, writeable_base.sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::lookup(backend, writeable_base),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base + kPageSize - 1)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::lookup(backend, writeable_base.add(PAGE_SIZE).sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend.Lookup(writeable_base + kPageSize)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::lookup(backend, writeable_base.add(PAGE_SIZE)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_lookup_normal_test_test_info() {
    *PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LookupNormal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                256,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrPageBackendTestLookupNormalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<PageBackendTestLookupNormalTest>,
                    UniquePtrPageBackendTestLookupNormalTest,
                >(
                    TestFactoryImpl::<PageBackendTestLookupNormalTest>::new_page_backend_test_lookup_normal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTestLookupNormalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestLookupNormalTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTestLookupNormalTest),
    pub delete: unsafe fn(*mut PageBackendTestLookupNormalTest),
    pub set_up: unsafe fn(*mut PageBackendTestLookupNormalTest),
    pub tear_down: unsafe fn(*mut PageBackendTestLookupNormalTest),
    pub test_body: unsafe fn(*mut PageBackendTestLookupNormalTest),
    pub setup: unsafe fn(*mut PageBackendTestLookupNormalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_VTABLE: rt::Const<
    (rt::VTable<PageBackendTestLookupNormalTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendTestLookupNormalTestVtable {
        destroy: PageBackendTestLookupNormalTest::destroy,
        delete: |p0| unsafe {
            PageBackendTestLookupNormalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendTestLookupNormalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestLookupLargeTest {
    pub base: Test,
}

impl PageBackendTestLookupLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(
            backend = PageBackend::construct(
                allocator as *mut v8_platform::PageAllocator,
                allocator as *mut v8_platform::PageAllocator
            )
        );
        let size: usize = 7934;
        let writeable_base = PageBackend::try_allocate_large_page_memory(backend, size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<u8>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend.Lookup(writeable_base - 1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::lookup(backend, writeable_base.sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::lookup(backend, writeable_base),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"writeable_base".as_ptr(),
                c"backend.Lookup(writeable_base + kSize - 1)".as_ptr(),
                &raw const writeable_base,
                &PageBackend::lookup(backend, writeable_base.add(size).sub(1)),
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_lookup_large_test_test_info() {
    *PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PageBackendTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LookupLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                266,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                266,
            ),
            UniquePtrPageBackendTestLookupLargeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<PageBackendTestLookupLargeTest>,
                    UniquePtrPageBackendTestLookupLargeTest,
                >(
                    TestFactoryImpl::<PageBackendTestLookupLargeTest>::new_page_backend_test_lookup_large_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendTestLookupLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendTestLookupLargeTestVtable {
    pub destroy: unsafe fn(*mut PageBackendTestLookupLargeTest),
    pub delete: unsafe fn(*mut PageBackendTestLookupLargeTest),
    pub set_up: unsafe fn(*mut PageBackendTestLookupLargeTest),
    pub tear_down: unsafe fn(*mut PageBackendTestLookupLargeTest),
    pub test_body: unsafe fn(*mut PageBackendTestLookupLargeTest),
    pub setup: unsafe fn(*mut PageBackendTestLookupLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_VTABLE: rt::Const<(rt::VTable<PageBackendTestLookupLargeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageBackendTestLookupLargeTestVtable {
            destroy: PageBackendTestLookupLargeTest::destroy,
            delete: |p0| unsafe {
                PageBackendTestLookupLargeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageBackendTestLookupLargeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTestDestructingBackendDestroysPageMemoryTest {
    pub base: Test,
}

impl PageBackendDeathTestDestructingBackendDestroysPageMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(allocator = PageAllocator::construct());
        let base: *mut u8 = {
            rt::object!(
                backend = PageBackend::construct(
                    allocator as *mut v8_platform::PageAllocator,
                    allocator as *mut v8_platform::PageAllocator
                )
            );
            PageBackend::try_allocate_normal_page_memory(backend)
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"access(base[0])".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        283,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                access(base.add(0));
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                        283,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_page_backend_death_test_destructing_backend_destroys_page_memory_test_test_info() {
    *PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PageBackendDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DestructingBackendDestroysPageMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                276,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrPageBackendDeathTestDestructingBackendDestroysPageMemoryTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<PageBackendDeathTestDestructingBackendDestroysPageMemoryTest>,
                        UniquePtrPageBackendDeathTestDestructingBackendDestroysPageMemoryTest,
                    >(TestFactoryImpl::<
                        PageBackendDeathTestDestructingBackendDestroysPageMemoryTest,
                    >::new_page_backend_death_test_destructing_backend_destroys_page_memory_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PageBackendDeathTestDestructingBackendDestroysPageMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTestDestructingBackendDestroysPageMemoryTestVtable {
    pub destroy: unsafe fn(*mut PageBackendDeathTestDestructingBackendDestroysPageMemoryTest),
    pub delete: unsafe fn(*mut PageBackendDeathTestDestructingBackendDestroysPageMemoryTest),
    pub set_up: unsafe fn(*mut PageBackendDeathTestDestructingBackendDestroysPageMemoryTest),
    pub tear_down: unsafe fn(*mut PageBackendDeathTestDestructingBackendDestroysPageMemoryTest),
    pub test_body: unsafe fn(*mut PageBackendDeathTestDestructingBackendDestroysPageMemoryTest),
    pub setup: unsafe fn(
        *mut PageBackendDeathTestDestructingBackendDestroysPageMemoryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<PageBackendDeathTestDestructingBackendDestroysPageMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageBackendDeathTestDestructingBackendDestroysPageMemoryTestVtable {
        destroy: PageBackendDeathTestDestructingBackendDestroysPageMemoryTest::destroy,
        delete: |p0| unsafe {
            PageBackendDeathTestDestructingBackendDestroysPageMemoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageBackendDeathTestDestructingBackendDestroysPageMemoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
