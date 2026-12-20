// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/code-range-unittest.cc

use crate::include::v8_internal::{kNullAddress, kNullAddress_};
use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint, PageAllocator_vtable};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, page_freeing_mode, page_initialization_mode};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_BoundedPageAllocator;
use crate::src::heap::code_range::RedZones;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{GetPlatformPageAllocator, VirtualMemory};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_e4fd_712_ce4fd, __Cr_unique_ptr_a4ca_3a4ca, make_unique_5174, make_unique_8036, make_unique_9fdb,
    make_unique_c99c, unique_ptr_026b, unique_ptr_824b, unique_ptr_ba7b,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    get_0_VirtualMemory_9423, get_1_VirtualMemory_a71e, make_pair_VirtualMemory_2739, pair_VirtualMemory_bce6,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::internal_TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub const kPageSize: usize = NormalPage::kPageSize as usize;

pub const kNumPagesInReservation: usize = 10;

pub const kReservationSize: usize = kNumPagesInReservation * kPageSize;

pub unsafe fn AllocatePage(allocator: *mut PageAllocator) -> usize {
    ((**(allocator as *const *const PageAllocator_vtable)).AllocatePages)(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        kPageSize,
        kPageSize,
        PageAllocator::kNoAccess,
    ) as usize
}

pub unsafe fn FreePage(allocator: *mut PageAllocator, page: usize) -> bool {
    ((**(allocator as *const *const PageAllocator_vtable)).FreePages)(allocator, page as *mut rt::c_void, kPageSize)
}

pub unsafe fn InitializeReservationAndAllocator(ret: *mut pair_VirtualMemory_bce6) {
    let platform_allocator = GetPlatformPageAllocator();
    let mut reservation = rt::room!(VirtualMemory);
    VirtualMemory::ctor_PageAllocator_ptr(
        &raw mut reservation,
        platform_allocator,
        kReservationSize,
        PageAllocator_AllocationHint::new(),
        kPageSize,
        PageAllocator::kReadWrite,
    );
    let _reservation = rt::guard(&raw mut reservation);
    let mut bpa = make_unique_c99c(
        platform_allocator,
        VirtualMemory::address(&raw const reservation),
        kReservationSize,
        kPageSize,
        page_initialization_mode::kRecommitOnly,
        page_freeing_mode::kDiscard,
    );
    let _bpa = rt::guard(&raw mut bpa);
    make_pair_VirtualMemory_2739(ret, &raw mut reservation, &raw mut bpa);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_Uninitialized_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_Uninitialized_Test_vtable {
    pub destroy: unsafe fn(*mut RedZoneTest_Uninitialized_Test),
    pub delete: unsafe fn(*mut RedZoneTest_Uninitialized_Test),
    pub SetUp: unsafe fn(*mut RedZoneTest_Uninitialized_Test),
    pub TearDown: unsafe fn(*mut RedZoneTest_Uninitialized_Test),
    pub TestBody: unsafe fn(*mut RedZoneTest_Uninitialized_Test),
    pub Setup: unsafe fn(*mut RedZoneTest_Uninitialized_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedZoneTest_Uninitialized_Test_VTABLE: rt::Const<(rt::VTable<RedZoneTest_Uninitialized_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedZoneTest_Uninitialized_Test_vtable {
            destroy: RedZoneTest_Uninitialized_Test::dtor,
            delete: |p0| unsafe {
                RedZoneTest_Uninitialized_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RedZoneTest_Uninitialized_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RedZoneTest_Uninitialized_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RedZoneTest_Uninitialized_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut red_zones = RedZones::new();
        let _red_zones = rt::guard(&raw mut red_zones);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RedZones::TryAdd(
                    &raw mut red_zones,
                    AddressRegion::new_usize(kNullAddress, 0),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        46,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd(base::AddressRegion(kNullAddress, 0))".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RedZones::TryRemove(
                    &raw mut red_zones,
                    AddressRegion::new_usize(kNullAddress, 0),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        47,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryRemove(base::AddressRegion(kNullAddress, 0))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static RedZoneTest_Uninitialized_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedZoneTest_Uninitialized_Test_test_info_() {
    *RedZoneTest_Uninitialized_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a4ca_3a4ca);
        string::ctor_0(t_1.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Uninitialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                44,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                44,
            ),
            __Cr_unique_ptr_a4ca_3a4ca::release({
                *t_4.p() = make_unique_9fdb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTest_Uninitialized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_AddWholeReservationAsRedZone_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_AddWholeReservationAsRedZone_Test_vtable {
    pub destroy: unsafe fn(*mut RedZoneTest_AddWholeReservationAsRedZone_Test),
    pub delete: unsafe fn(*mut RedZoneTest_AddWholeReservationAsRedZone_Test),
    pub SetUp: unsafe fn(*mut RedZoneTest_AddWholeReservationAsRedZone_Test),
    pub TearDown: unsafe fn(*mut RedZoneTest_AddWholeReservationAsRedZone_Test),
    pub TestBody: unsafe fn(*mut RedZoneTest_AddWholeReservationAsRedZone_Test),
    pub Setup: unsafe fn(*mut RedZoneTest_AddWholeReservationAsRedZone_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedZoneTest_AddWholeReservationAsRedZone_Test_VTABLE: rt::Const<(
    rt::VTable<RedZoneTest_AddWholeReservationAsRedZone_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedZoneTest_AddWholeReservationAsRedZone_Test_vtable {
        destroy: RedZoneTest_AddWholeReservationAsRedZone_Test::dtor,
        delete: |p0| unsafe {
            RedZoneTest_AddWholeReservationAsRedZone_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedZoneTest_AddWholeReservationAsRedZone_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedZoneTest_AddWholeReservationAsRedZone_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RedZoneTest_AddWholeReservationAsRedZone_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut parts = rt::room!(pair_VirtualMemory_bce6);
        InitializeReservationAndAllocator(&raw mut parts);
        let unused_ = rt::guard(&raw mut parts);
        let reservation: *mut VirtualMemory = get_0_VirtualMemory_9423(&raw mut parts);
        let allocator: *mut unique_ptr_BoundedPageAllocator = get_1_VirtualMemory_a71e(&raw mut parts);
        let mut red_zones = RedZones::new();
        let _red_zones = rt::guard(&raw mut red_zones);
        RedZones::Initialize(&raw mut red_zones, (*allocator).get());
        // Nothing added to the red zone yet, so we should be able to allocate memory.
        let page = AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"page".as_ptr(),
                kNullAddress_.p(),
                &raw const page,
            );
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
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreePage(
                    (*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator,
                    page,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        60,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FreePage(*allocator, page)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RedZones::TryAdd(
                    &raw mut red_zones,
                    AddressRegion::new_usize(
                        BoundedPageAllocator::begin((*allocator).op_arrow()),
                        BoundedPageAllocator::size((*allocator).op_arrow()),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        64,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                kNullAddress_.p(),
                &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        RedZones::Reset(&raw mut red_zones);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                kNullAddress_.p(),
                &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static RedZoneTest_AddWholeReservationAsRedZone_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedZoneTest_AddWholeReservationAsRedZone_Test_test_info_() {
    *RedZoneTest_AddWholeReservationAsRedZone_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_824b);
        string::ctor_0(t_1.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddWholeReservationAsRedZone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                50,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_824b::release({
                *t_4.p() = make_unique_8036();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTest_AddWholeReservationAsRedZone_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_SplitOnce_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_SplitOnce_Test_vtable {
    pub destroy: unsafe fn(*mut RedZoneTest_SplitOnce_Test),
    pub delete: unsafe fn(*mut RedZoneTest_SplitOnce_Test),
    pub SetUp: unsafe fn(*mut RedZoneTest_SplitOnce_Test),
    pub TearDown: unsafe fn(*mut RedZoneTest_SplitOnce_Test),
    pub TestBody: unsafe fn(*mut RedZoneTest_SplitOnce_Test),
    pub Setup: unsafe fn(*mut RedZoneTest_SplitOnce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedZoneTest_SplitOnce_Test_VTABLE: rt::Const<(rt::VTable<RedZoneTest_SplitOnce_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedZoneTest_SplitOnce_Test_vtable {
            destroy: RedZoneTest_SplitOnce_Test::dtor,
            delete: |p0| unsafe {
                RedZoneTest_SplitOnce_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RedZoneTest_SplitOnce_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RedZoneTest_SplitOnce_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const RedZoneTest_SplitOnce_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut parts = rt::room!(pair_VirtualMemory_bce6);
        InitializeReservationAndAllocator(&raw mut parts);
        let unused_ = rt::guard(&raw mut parts);
        let reservation: *mut VirtualMemory = get_0_VirtualMemory_9423(&raw mut parts);
        let allocator: *mut unique_ptr_BoundedPageAllocator = get_1_VirtualMemory_a71e(&raw mut parts);
        let mut red_zones = RedZones::new();
        let _red_zones = rt::guard(&raw mut red_zones);
        RedZones::Initialize(&raw mut red_zones, (*allocator).get());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RedZones::TryAdd(
                    &raw mut red_zones,
                    AddressRegion::new_usize(
                        BoundedPageAllocator::begin((*allocator).op_arrow()),
                        BoundedPageAllocator::size((*allocator).op_arrow()),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        81,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                kNullAddress_.p(),
                &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RedZones::TryRemove(
                    &raw mut red_zones,
                    AddressRegion::new_usize(
                        BoundedPageAllocator::begin((*allocator).op_arrow()).wrapping_add(kPageSize),
                        kPageSize,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        86,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryRemove( base::AddressRegion(allocator->begin() + kPageSize, kPageSize))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocator->begin() + kPageSize".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                &BoundedPageAllocator::begin((*allocator).op_arrow()).wrapping_add(kPageSize),
                &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                kNullAddress_.p(),
                &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static RedZoneTest_SplitOnce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedZoneTest_SplitOnce_Test_test_info_() {
    *RedZoneTest_SplitOnce_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba7b);
        string::ctor_0(t_1.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitOnce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                73,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_ba7b::release({
                *t_4.p() = __Cr_make_unique_e4fd_712_ce4fd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTest_SplitOnce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_SplitAll_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZoneTest_SplitAll_Test_vtable {
    pub destroy: unsafe fn(*mut RedZoneTest_SplitAll_Test),
    pub delete: unsafe fn(*mut RedZoneTest_SplitAll_Test),
    pub SetUp: unsafe fn(*mut RedZoneTest_SplitAll_Test),
    pub TearDown: unsafe fn(*mut RedZoneTest_SplitAll_Test),
    pub TestBody: unsafe fn(*mut RedZoneTest_SplitAll_Test),
    pub Setup: unsafe fn(*mut RedZoneTest_SplitAll_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedZoneTest_SplitAll_Test_VTABLE: rt::Const<(rt::VTable<RedZoneTest_SplitAll_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedZoneTest_SplitAll_Test_vtable {
            destroy: RedZoneTest_SplitAll_Test::dtor,
            delete: |p0| unsafe {
                RedZoneTest_SplitAll_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RedZoneTest_SplitAll_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RedZoneTest_SplitAll_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const RedZoneTest_SplitAll_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut parts = rt::room!(pair_VirtualMemory_bce6);
        InitializeReservationAndAllocator(&raw mut parts);
        let unused_ = rt::guard(&raw mut parts);
        let reservation: *mut VirtualMemory = get_0_VirtualMemory_9423(&raw mut parts);
        let allocator: *mut unique_ptr_BoundedPageAllocator = get_1_VirtualMemory_a71e(&raw mut parts);
        let mut red_zones = RedZones::new();
        let _red_zones = rt::guard(&raw mut red_zones);
        RedZones::Initialize(&raw mut red_zones, (*allocator).get());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(RedZones::TryAdd(
                    &raw mut red_zones,
                    AddressRegion::new_usize(
                        BoundedPageAllocator::begin((*allocator).op_arrow()),
                        BoundedPageAllocator::size((*allocator).op_arrow()),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        101,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"red_zones.TryAdd( base::AddressRegion(allocator->begin(), allocator->size()))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"AllocatePage(*allocator)".as_ptr(),
                kNullAddress_.p(),
                &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        for i in 0..kNumPagesInReservation {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(RedZones::TryRemove(
                        &raw mut red_zones,
                        AddressRegion::new_usize(
                            BoundedPageAllocator::begin((*allocator).op_arrow())
                                .wrapping_add(kPageSize.wrapping_mul(i)),
                            kPageSize,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                                __size_: 48,
                            },
                            106,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"red_zones.TryRemove( base::AddressRegion(allocator->begin() + kPageSize * i, kPageSize))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        // Whole reservation should be usable again.
        for _ in 0..kNumPagesInReservation {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"AllocatePage(*allocator)".as_ptr(),
                    kNullAddress_.p(),
                    &AllocatePage((*allocator).op_deref_BoundedPageAllocator_ptr_0() as *mut PageAllocator),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }
}

pub static RedZoneTest_SplitAll_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedZoneTest_SplitAll_Test_test_info_() {
    *RedZoneTest_SplitAll_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_026b);
        string::ctor_0(t_1.p(), c"RedZoneTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitAll".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                93,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/code-range-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_026b::release({
                *t_4.p() = make_unique_5174();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedZoneTest_SplitAll_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
