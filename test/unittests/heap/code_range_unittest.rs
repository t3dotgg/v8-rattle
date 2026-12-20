// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/code-range-unittest.cc

use crate::include::v8_internal::{NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorVtable,
};
use crate::lib::memory::{
    UniquePtrBoundedPageAllocator, UniquePtrRedZoneTestAddWholeReservationAsRedZoneTest,
    UniquePtrRedZoneTestSplitAllTest, UniquePtrRedZoneTestSplitOnceTest, UniquePtrRedZoneTestUninitializedTest,
    allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{make_pair_unique_ptr_move, pair};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::copies::lib::memory::make_unique_bounded_page_allocator;
use crate::src::heap::code_range::RedZones;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{VirtualMemory, get_platform_page_allocator};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub const PAGE_SIZE: usize = NormalPage::PAGE_SIZE as usize;

pub const NUM_PAGES_IN_RESERVATION: usize = 10;

pub const RESERVATION_SIZE: usize = NUM_PAGES_IN_RESERVATION * PAGE_SIZE;

pub unsafe fn allocate_page(allocator: *mut PageAllocator) -> usize {
    ((**(allocator as *const *const PageAllocatorVtable)).allocate_pages)(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        PAGE_SIZE,
        PAGE_SIZE,
        PageAllocatorPermission::NoAccess as u32,
    ) as usize
}

pub unsafe fn free_page(allocator: *mut PageAllocator, page: usize) -> bool {
    ((**(allocator as *const *const PageAllocatorVtable)).free_pages)(allocator, page as *mut rt::c_void, PAGE_SIZE)
}

pub unsafe fn initialize_reservation_and_allocator(ret: *mut pair<VirtualMemory, UniquePtrBoundedPageAllocator>) {
    let platform_allocator = get_platform_page_allocator();
    rt::object!(
        reservation = VirtualMemory::construct_with_page_allocator(
            platform_allocator,
            RESERVATION_SIZE,
            PageAllocatorAllocationHint::new(),
            PAGE_SIZE,
            PageAllocatorPermission::ReadWrite
        )
    );
    rt::scoped!(
        UniquePtrBoundedPageAllocator,
        bpa = make_unique_bounded_page_allocator(
            platform_allocator,
            VirtualMemory::address(reservation),
            RESERVATION_SIZE,
            PAGE_SIZE,
            PageInitializationMode::RecommitOnly,
            PageFreeingMode::Discard
        )
    );
    make_pair_unique_ptr_move::<VirtualMemory, BoundedPageAllocator, *mut VirtualMemory>(
        ret,
        reservation,
        &raw mut bpa,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTestUninitializedTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RedZoneTestUninitializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(RedZones, red_zones = RedZones::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RedZones::try_add(
                        &raw mut red_zones,
                        AddressRegion::with_address(NULL_ADDRESS, 0)
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd(base::AddressRegion(kNullAddress, 0))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(RedZones::try_remove(
                        &raw mut red_zones,
                        AddressRegion::with_address(NULL_ADDRESS, 0)
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        47,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryRemove(base::AddressRegion(kNullAddress, 0))".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedZoneTestUninitializedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Uninitialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrRedZoneTestUninitializedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedZoneTestUninitializedTest>>(
                    TestFactoryImplVtable::<RedZoneTestUninitializedTest>::new_red_zone_test_uninitialized_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTestUninitializedTest {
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
            &raw const RED_ZONE_TEST_UNINITIALIZED_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct RedZoneTestUninitializedTestVtable {
    pub destroy: unsafe fn(*mut RedZoneTestUninitializedTest),
    pub delete: unsafe fn(*mut RedZoneTestUninitializedTest),
    pub set_up: unsafe fn(*mut RedZoneTestUninitializedTest),
    pub tear_down: unsafe fn(*mut RedZoneTestUninitializedTest),
    pub test_body: unsafe fn(*mut RedZoneTestUninitializedTest),
    pub setup: unsafe fn(*mut RedZoneTestUninitializedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RED_ZONE_TEST_UNINITIALIZED_TEST_VTABLE: rt::Const<(rt::VTable<RedZoneTestUninitializedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedZoneTestUninitializedTestVtable {
            destroy: RedZoneTestUninitializedTest::destroy,
            delete: |p0| unsafe {
                RedZoneTestUninitializedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedZoneTestUninitializedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTestAddWholeReservationAsRedZoneTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RedZoneTestAddWholeReservationAsRedZoneTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(pair<VirtualMemory, UniquePtrBoundedPageAllocator>, parts = initialize_reservation_and_allocator());
        let allocator = &raw mut (*parts).second;
        rt::scoped!(RedZones, red_zones = RedZones::new());
        RedZones::initialize(&raw mut red_zones, (*allocator).get());
        // Nothing added to the red zone yet, so we should be able to allocate memory.
        let page = allocate_page((*allocator).deref() as *mut PageAllocator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"page".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const page,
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Free the memory to return into initial state.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(free_page(
                        (*allocator).deref() as *mut PageAllocator,
                        page
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreePage(*allocator, page)".as_ptr(),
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
        // Add the whole region as red zone.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RedZones::try_add(
                        &raw mut red_zones,
                        AddressRegion::with_address(
                            BoundedPageAllocator::begin((*allocator).arrow()),
                            BoundedPageAllocator::size((*allocator).arrow())
                        )
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        64,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))"
                                    .as_ptr(),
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
        // Allocation should not return anything anymore.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        RedZones::reset(&raw mut red_zones);
        // Even after resetting the red zones we won't be able to reuse the red zone
        // space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_red_zone_test_add_whole_reservation_as_red_zone_test_test_info() {
    *RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedZoneTestAddWholeReservationAsRedZoneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddWholeReservationAsRedZone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrRedZoneTestAddWholeReservationAsRedZoneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedZoneTestAddWholeReservationAsRedZoneTest>>(TestFactoryImplVtable::<RedZoneTestAddWholeReservationAsRedZoneTest>::new_red_zone_test_add_whole_reservation_as_red_zone_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTestAddWholeReservationAsRedZoneTest {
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
            &raw const RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct RedZoneTestAddWholeReservationAsRedZoneTestVtable {
    pub destroy: unsafe fn(*mut RedZoneTestAddWholeReservationAsRedZoneTest),
    pub delete: unsafe fn(*mut RedZoneTestAddWholeReservationAsRedZoneTest),
    pub set_up: unsafe fn(*mut RedZoneTestAddWholeReservationAsRedZoneTest),
    pub tear_down: unsafe fn(*mut RedZoneTestAddWholeReservationAsRedZoneTest),
    pub test_body: unsafe fn(*mut RedZoneTestAddWholeReservationAsRedZoneTest),
    pub setup: unsafe fn(*mut RedZoneTestAddWholeReservationAsRedZoneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedZoneTestAddWholeReservationAsRedZoneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedZoneTestAddWholeReservationAsRedZoneTestVtable {
        destroy: RedZoneTestAddWholeReservationAsRedZoneTest::destroy,
        delete: |p0| unsafe {
            RedZoneTestAddWholeReservationAsRedZoneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedZoneTestAddWholeReservationAsRedZoneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTestSplitOnceTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RedZoneTestSplitOnceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(pair<VirtualMemory, UniquePtrBoundedPageAllocator>, parts = initialize_reservation_and_allocator());
        let allocator = &raw mut (*parts).second;
        rt::scoped!(RedZones, red_zones = RedZones::new());
        RedZones::initialize(&raw mut red_zones, (*allocator).get());
        // Add the whole region as red zone.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RedZones::try_add(
                        &raw mut red_zones,
                        AddressRegion::with_address(
                            BoundedPageAllocator::begin((*allocator).arrow()),
                            BoundedPageAllocator::size((*allocator).arrow())
                        )
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))"
                                    .as_ptr(),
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
        // Allocation should not return anything anymore.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // We split the red zone and remove the 2nd page.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RedZones::try_remove(
                        &raw mut red_zones,
                        AddressRegion::with_address(
                            BoundedPageAllocator::begin((*allocator).arrow()).wrapping_add(PAGE_SIZE),
                            PAGE_SIZE
                        )
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryRemove( base::AddressRegion(allocator->begin() + kPageSize, kPageSize))"
                                    .as_ptr(),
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
        // Subsequent allocation should return the 2nd page.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"allocator->begin() + kPageSize".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                &BoundedPageAllocator::begin((*allocator).arrow()).wrapping_add(PAGE_SIZE),
                &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Subsequent allocation should not find anything anymore.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static RED_ZONE_TEST_SPLIT_ONCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_red_zone_test_split_once_test_test_info() {
    *RED_ZONE_TEST_SPLIT_ONCE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrRedZoneTestSplitOnceTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"SplitOnce".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        73,
                    );
                    t_2.live()
                },
                get_type_id_test_with_isolate_with_internal_isolate_mixin(),
                SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                    73,
                ),
                SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                    73,
                ),
                UniquePtrRedZoneTestSplitOnceTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<RedZoneTestSplitOnceTest>>(
                        TestFactoryImplVtable::<RedZoneTestSplitOnceTest>::new_red_zone_test_split_once_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RedZoneTestSplitOnceTest {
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
            &raw const RED_ZONE_TEST_SPLIT_ONCE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct RedZoneTestSplitOnceTestVtable {
    pub destroy: unsafe fn(*mut RedZoneTestSplitOnceTest),
    pub delete: unsafe fn(*mut RedZoneTestSplitOnceTest),
    pub set_up: unsafe fn(*mut RedZoneTestSplitOnceTest),
    pub tear_down: unsafe fn(*mut RedZoneTestSplitOnceTest),
    pub test_body: unsafe fn(*mut RedZoneTestSplitOnceTest),
    pub setup: unsafe fn(*mut RedZoneTestSplitOnceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RED_ZONE_TEST_SPLIT_ONCE_TEST_VTABLE: rt::Const<(rt::VTable<RedZoneTestSplitOnceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedZoneTestSplitOnceTestVtable {
            destroy: RedZoneTestSplitOnceTest::destroy,
            delete: |p0| unsafe {
                RedZoneTestSplitOnceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedZoneTestSplitOnceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTestSplitAllTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RedZoneTestSplitAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(pair<VirtualMemory, UniquePtrBoundedPageAllocator>, parts = initialize_reservation_and_allocator());
        let allocator = &raw mut (*parts).second;
        rt::scoped!(RedZones, red_zones = RedZones::new());
        RedZones::initialize(&raw mut red_zones, (*allocator).get());
        // Add the whole region as red zone.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RedZones::try_add(
                        &raw mut red_zones,
                        AddressRegion::with_address(
                            BoundedPageAllocator::begin((*allocator).arrow()),
                            BoundedPageAllocator::size((*allocator).arrow())
                        )
                    )),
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
                            __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        101,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))"
                                    .as_ptr(),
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
        // Allocation should not return anything anymore.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..NUM_PAGES_IN_RESERVATION {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(RedZones::try_remove(
                            &raw mut red_zones,
                            AddressRegion::with_address(
                                BoundedPageAllocator::begin((*allocator).arrow()).wrapping_add(PAGE_SIZE * i),
                                PAGE_SIZE
                            )
                        )),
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
                                __data: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                                __size: 48,
                                _of: std::marker::PhantomData,
                            },
                            106,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"red_zones.TryRemove( base::AddressRegion(allocator->begin() + kPageSize * i, kPageSize))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // Whole reservation should be usable again.
        for _ in 0..NUM_PAGES_IN_RESERVATION {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_usize(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"AllocatePage(*allocator)".as_ptr(),
                    NULL_ADDRESS_STATIC.p(),
                    &allocate_page((*allocator).deref() as *mut PageAllocator),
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
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static RED_ZONE_TEST_SPLIT_ALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_red_zone_test_split_all_test_test_info() {
    *RED_ZONE_TEST_SPLIT_ALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedZoneTestSplitAllTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrRedZoneTestSplitAllTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<RedZoneTestSplitAllTest>>(TestFactoryImplVtable::<
                        RedZoneTestSplitAllTest,
                    >::new_red_zone_test_split_all_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTestSplitAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const RED_ZONE_TEST_SPLIT_ALL_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct RedZoneTestSplitAllTestVtable {
    pub destroy: unsafe fn(*mut RedZoneTestSplitAllTest),
    pub delete: unsafe fn(*mut RedZoneTestSplitAllTest),
    pub set_up: unsafe fn(*mut RedZoneTestSplitAllTest),
    pub tear_down: unsafe fn(*mut RedZoneTestSplitAllTest),
    pub test_body: unsafe fn(*mut RedZoneTestSplitAllTest),
    pub setup: unsafe fn(*mut RedZoneTestSplitAllTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RED_ZONE_TEST_SPLIT_ALL_TEST_VTABLE: rt::Const<(rt::VTable<RedZoneTestSplitAllTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedZoneTestSplitAllTestVtable {
            destroy: RedZoneTestSplitAllTest::destroy,
            delete: |p0| unsafe {
                RedZoneTestSplitAllTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedZoneTestSplitAllTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
