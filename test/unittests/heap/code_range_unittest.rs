// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/code-range-unittest.cc

use std::ptr;
use crate::include::v8_internal::{NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::memory::{
    UniquePtrRedZoneTestAddWholeReservationAsRedZoneTest, UniquePtrRedZoneTestSplitAllTest,
    UniquePtrRedZoneTestSplitOnceTest, UniquePtrRedZoneTestUninitializedTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::utility::{PairVirtualMemory, make_pair_4};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::copies::lib::memory::make_unique_bounded_page_allocator;
use crate::src::heap::code_range::RedZones;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{VirtualMemory, get_platform_page_allocator};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_ne_3,
    expect_ne_5, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const PAGE_SIZE: usize = NormalPage::PAGE_SIZE as usize;

pub const NUM_PAGES_IN_RESERVATION: usize = 10;

pub const RESERVATION_SIZE: usize = NUM_PAGES_IN_RESERVATION * PAGE_SIZE;

pub unsafe fn allocate_page(allocator: Ptr<PageAllocator>) -> usize {
    allocator.allocate_pages(Ptr::null(), PAGE_SIZE, PAGE_SIZE, PageAllocatorPermission::NoAccess).raw() as usize
}

pub unsafe fn free_page(allocator: Ptr<PageAllocator>, page: usize) -> bool {
    allocator.free_pages(Ptr::new(page as *mut rt::c_void), PAGE_SIZE)
}

pub unsafe fn initialize_reservation_and_allocator(ret: Ptr<PairVirtualMemory>) {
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
    rt::scoped!(unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>, bpa = make_unique_bounded_page_allocator(platform_allocator, reservation.address(), RESERVATION_SIZE, PAGE_SIZE, PageInitializationMode::RecommitOnly, PageFreeingMode::Discard));
    make_pair_4(ret, reservation, bpa.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTestUninitializedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RedZoneTestUninitializedTest, base: InternalTestWithIsolate);

impl RedZoneTestUninitializedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(RedZones, red_zones = RedZones::new());
        expect_false!(
            red_zones.try_add(AddressRegion::with_address(NULL_ADDRESS, 0)),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"red_zones.TryAdd(base::AddressRegion(kNullAddress, 0))",
            46
        );
        expect_false_2!(
            red_zones.try_remove(AddressRegion::with_address(NULL_ADDRESS, 0)),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"red_zones.TryRemove(base::AddressRegion(kNullAddress, 0))",
            47
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RedZoneTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Uninitialized".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/code-range-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    44,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".p(),
                44,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".p(),
                44,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRedZoneTestUninitializedTest>(
                    TestFactoryImpl::<RedZoneTestUninitializedTest>::new_red_zone_test_uninitialized_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RedZoneTestUninitializedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RED_ZONE_TEST_UNINITIALIZED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
        type_info: ptr::null(),
        slots: RedZoneTestUninitializedTestVtable {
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
pub struct RedZoneTestAddWholeReservationAsRedZoneTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RedZoneTestAddWholeReservationAsRedZoneTest, base: InternalTestWithIsolate);

impl RedZoneTestAddWholeReservationAsRedZoneTest {
    pub unsafe fn test_body(&self) {
        rt::object!(PairVirtualMemory, parts = initialize_reservation_and_allocator());
        let allocator = parts.second.p();
        rt::scoped!(RedZones, red_zones = RedZones::new());
        red_zones.initialize(allocator.get());
        // Nothing added to the red zone yet, so we should be able to allocate memory.
        let page = allocate_page((*allocator).deref().cast());
        expect_ne_3!(
            NULL_ADDRESS_STATIC.p(),
            page.p(),
            c"kNullAddress",
            c"page",
            c"../../test/unittests/heap/code-range-unittest.cc",
            58
        );
        // Free the memory to return into initial state.
        expect_true!(
            free_page((*allocator).deref().cast(), page),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"FreePage(*allocator, page)",
            60
        );
        // Add the whole region as red zone.
        expect_true!(
            red_zones.try_add(AddressRegion::with_address(allocator.begin(), allocator.size())),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))",
            64
        );
        // Allocation should not return anything anymore.
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut allocate_page((*allocator).deref().cast())),
            usize,
            usize,
            c"kNullAddress",
            c"AllocatePage(*allocator)",
            c"../../test/unittests/heap/code-range-unittest.cc",
            66
        );
        red_zones.reset();
        // Even after resetting the red zones we won't be able to reuse the red zone
        // space.
        expect_eq_2!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut allocate_page((*allocator).deref().cast())),
            usize,
            usize,
            c"kNullAddress",
            c"AllocatePage(*allocator)",
            c"../../test/unittests/heap/code-range-unittest.cc",
            70
        );
    }
}

pub static RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_red_zone_test_add_whole_reservation_as_red_zone_test_test_info() {
    *RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RedZoneTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddWholeReservationAsRedZone".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/code-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/code-range-unittest.cc".p(), 50), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/code-range-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRedZoneTestAddWholeReservationAsRedZoneTest>(TestFactoryImpl::<RedZoneTestAddWholeReservationAsRedZoneTest>::new_red_zone_test_add_whole_reservation_as_red_zone_test())).0).release().cast())
    };
}

impl RedZoneTestAddWholeReservationAsRedZoneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RED_ZONE_TEST_ADD_WHOLE_RESERVATION_AS_RED_ZONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RedZoneTestAddWholeReservationAsRedZoneTestVtable {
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
pub struct RedZoneTestSplitOnceTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RedZoneTestSplitOnceTest, base: InternalTestWithIsolate);

impl RedZoneTestSplitOnceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(PairVirtualMemory, parts = initialize_reservation_and_allocator());
        let allocator = parts.second.p();
        rt::scoped!(RedZones, red_zones = RedZones::new());
        red_zones.initialize(allocator.get());
        // Add the whole region as red zone.
        expect_true!(
            red_zones.try_add(AddressRegion::with_address(allocator.begin(), allocator.size())),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))",
            81
        );
        // Allocation should not return anything anymore.
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut allocate_page((*allocator).deref().cast())),
            usize,
            usize,
            c"kNullAddress",
            c"AllocatePage(*allocator)",
            c"../../test/unittests/heap/code-range-unittest.cc",
            83
        );
        // We split the red zone and remove the 2nd page.
        expect_true!(
            red_zones.try_remove(AddressRegion::with_address(allocator.begin().wrapping_add(PAGE_SIZE), PAGE_SIZE)),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"red_zones.TryRemove( base::AddressRegion(allocator->begin() + kPageSize, kPageSize))",
            86
        );
        // Subsequent allocation should return the 2nd page.
        expect_eq!(
            Ptr::to(&mut allocator.begin().wrapping_add(PAGE_SIZE)),
            Ptr::to(&mut allocate_page((*allocator).deref().cast())),
            usize,
            usize,
            c"allocator->begin() + kPageSize",
            c"AllocatePage(*allocator)",
            c"../../test/unittests/heap/code-range-unittest.cc",
            88
        );
        // Subsequent allocation should not find anything anymore.
        expect_eq_2!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut allocate_page((*allocator).deref().cast())),
            usize,
            usize,
            c"kNullAddress",
            c"AllocatePage(*allocator)",
            c"../../test/unittests/heap/code-range-unittest.cc",
            90
        );
    }
}

pub static RED_ZONE_TEST_SPLIT_ONCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_red_zone_test_split_once_test_test_info() {
    *RED_ZONE_TEST_SPLIT_ONCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RedZoneTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SplitOnce".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/code-range-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    73,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".p(),
                73,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".p(),
                73,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRedZoneTestSplitOnceTest>(TestFactoryImpl::<
                    RedZoneTestSplitOnceTest,
                >::new_red_zone_test_split_once_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RedZoneTestSplitOnceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RED_ZONE_TEST_SPLIT_ONCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
        type_info: ptr::null(),
        slots: RedZoneTestSplitOnceTestVtable {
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
pub struct RedZoneTestSplitAllTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RedZoneTestSplitAllTest, base: InternalTestWithIsolate);

impl RedZoneTestSplitAllTest {
    pub unsafe fn test_body(&self) {
        rt::object!(PairVirtualMemory, parts = initialize_reservation_and_allocator());
        let allocator = parts.second.p();
        rt::scoped!(RedZones, red_zones = RedZones::new());
        red_zones.initialize(allocator.get());
        // Add the whole region as red zone.
        expect_true!(
            red_zones.try_add(AddressRegion::with_address(allocator.begin(), allocator.size())),
            c"../../test/unittests/heap/code-range-unittest.cc",
            c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))",
            101
        );
        // Allocation should not return anything anymore.
        expect_eq!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut allocate_page((*allocator).deref().cast())),
            usize,
            usize,
            c"kNullAddress",
            c"AllocatePage(*allocator)",
            c"../../test/unittests/heap/code-range-unittest.cc",
            103
        );
        for i in 0..NUM_PAGES_IN_RESERVATION {
            expect_true_2!(
                red_zones
                    .try_remove(AddressRegion::with_address(allocator.begin().wrapping_add(PAGE_SIZE * i), PAGE_SIZE)),
                c"../../test/unittests/heap/code-range-unittest.cc",
                c"red_zones.TryRemove( base::AddressRegion(allocator->begin() + kPageSize * i, kPageSize))",
                106
            );
        }
        // Whole reservation should be usable again.
        for _ in 0..NUM_PAGES_IN_RESERVATION {
            expect_ne_5!(
                NULL_ADDRESS_STATIC.p(),
                Ptr::to(&mut allocate_page((*allocator).deref().cast())),
                c"kNullAddress",
                c"AllocatePage(*allocator)",
                c"../../test/unittests/heap/code-range-unittest.cc",
                110
            );
        }
    }
}

pub static RED_ZONE_TEST_SPLIT_ALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_red_zone_test_split_all_test_test_info() {
    *RED_ZONE_TEST_SPLIT_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RedZoneTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SplitAll".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/code-range-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    93,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".p(),
                93,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/code-range-unittest.cc".p(),
                93,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRedZoneTestSplitAllTest>(TestFactoryImpl::<
                    RedZoneTestSplitAllTest,
                >::new_red_zone_test_split_all_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RedZoneTestSplitAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RED_ZONE_TEST_SPLIT_ALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
        type_info: ptr::null(),
        slots: RedZoneTestSplitAllTestVtable {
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
