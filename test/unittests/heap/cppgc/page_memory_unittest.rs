// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/page-memory-unittest.cc

use std::ptr;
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
use crate::src::base::macros::round_up_usize;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE;
use crate::src::heap::cppgc_internal::page_memory::{MemoryRegion, PageBackend, PageMemoryRegion};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_u8_u8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_3, assert_eq_4, expect_eq,
    expect_eq_2, expect_false, expect_false_2, expect_ne_3, expect_true, expect_true_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestConstructTest {
    pub base: Test,
}

rt::derives!(MemoryRegionTestConstructTest, base: Test);

impl MemoryRegionTestConstructTest {
    pub unsafe fn test_body(&self) {
        let size: usize = 17;
        rt::local!(dummy, [u8; 17]);
        let region = MemoryRegion::new(dummy.cast(), size);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_array(c"dummy".p(), c"region.base()".p(), dummy, Ptr::to(&mut region.base())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        20,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            size.p(),
            Ptr::to(&mut region.size()),
            usize,
            usize,
            c"kSize",
            c"region.size()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            21
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"dummy + kSize".p(), c"region.end()".p(), Ptr::to(&mut dummy.cast::<u8>().add(size)), Ptr::to(&mut region.end())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                    22,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryRegionTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Construct".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    16,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                16,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                16,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryRegionTestConstructTest>(
                    TestFactoryImpl::<MemoryRegionTestConstructTest>::new_memory_region_test_construct_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryRegionTestConstructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REGION_TEST_CONSTRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemoryRegionTestConstructTestVtable {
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

pub unsafe fn at_offset(base: Ptr<u8>, offset: isize) -> Ptr<u8> {
    Ptr::new((base.raw() as usize as isize).wrapping_add(offset) as usize as *mut u8)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegionTestContainsAddressTest {
    pub base: Test,
}

rt::derives!(MemoryRegionTestContainsAddressTest, base: Test);

impl MemoryRegionTestContainsAddressTest {
    pub unsafe fn test_body(&self) {
        let size: usize = 7;
        rt::local!(dummy, [u8; 7]);
        let region = MemoryRegion::new(dummy.cast(), size);
        expect_false!(
            region.contains(at_offset(dummy.cast(), -1)),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(AtOffset(dummy, -1))",
            37
        );
        expect_true!(
            region.contains(dummy.cast()),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(dummy)",
            38
        );
        expect_true!(
            region.contains(dummy.cast::<u8>().add(size).sub(1)),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(dummy + kSize - 1)",
            39
        );
        expect_false_2!(
            region.contains(at_offset(dummy.cast(), size as isize)),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(AtOffset(dummy, kSize))",
            40
        );
    }
}

pub static MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_region_test_contains_address_test_test_info() {
    *MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryRegionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsAddress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 33), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryRegionTestContainsAddressTest>(TestFactoryImpl::<MemoryRegionTestContainsAddressTest>::new_memory_region_test_contains_address_test())).0).release().cast())
    };
}

impl MemoryRegionTestContainsAddressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REGION_TEST_CONTAINS_ADDRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryRegionTestContainsAddressTestVtable {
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
pub struct MemoryRegionTestContainsMemoryRegionTest {
    pub base: Test,
}

rt::derives!(MemoryRegionTestContainsMemoryRegionTest, base: Test);

impl MemoryRegionTestContainsMemoryRegionTest {
    pub unsafe fn test_body(&self) {
        let size: usize = 7;
        rt::local!(dummy, [u8; 7]);
        let region = MemoryRegion::new(dummy.cast(), size);
        let contained_region1 = MemoryRegion::new(dummy.cast(), 7 - 1);
        expect_true!(
            region.contains_memory_region(contained_region1),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(contained_region1)",
            48
        );
        let contained_region2 = MemoryRegion::new(dummy.cast::<u8>().add(1), 7 - 1);
        expect_true!(
            region.contains_memory_region(contained_region2),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(contained_region2)",
            50
        );
        let not_contained_region1 = MemoryRegion::new(at_offset(dummy.cast(), -1), size);
        expect_false!(
            region.contains_memory_region(not_contained_region1),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(not_contained_region1)",
            52
        );
        let not_contained_region2 = MemoryRegion::new(at_offset(dummy.cast(), size as isize), 1);
        expect_false_2!(
            region.contains_memory_region(not_contained_region2),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"region.Contains(not_contained_region2)",
            54
        );
    }
}

pub static MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_region_test_contains_memory_region_test_test_info() {
    *MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryRegionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsMemoryRegion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 43)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 43), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 43), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryRegionTestContainsMemoryRegionTest>(TestFactoryImpl::<MemoryRegionTestContainsMemoryRegionTest>::new_memory_region_test_contains_memory_region_test())).0).release().cast())
    };
}

impl MemoryRegionTestContainsMemoryRegionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REGION_TEST_CONTAINS_MEMORY_REGION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryRegionTestContainsMemoryRegionTestVtable {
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

#[inline(never)]
pub unsafe fn access(u: Ptr<u8>) -> u8 { rt::load_volatile(u) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackendDeathTestReservationIsFreedTest {
    pub base: Test,
}

rt::derives!(PageBackendDeathTestReservationIsFreedTest, base: Test);

impl PageBackendDeathTestReservationIsFreedTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // Full sequence as part of the death test macro as otherwise, the macro
        // may expand to statements that re-purpose the previously freed memory
        // and thus not crash.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"v8::base::PageAllocator allocator; Address base; { PageBackend backend(allocator, allocator); base = backend.TryAllocateLargePageMemory(1024); } access(*base);".p(), t, c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 72, gtest_dt.p())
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
                                rt::local!(allocator = PageAllocator::construct());
                                let base: Ptr<u8> = {
                                    rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
                                    backend.try_allocate_large_page_memory(1024)
                                };
                                access(base);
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
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        72,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_death_test_reservation_is_freed_test_test_info() {
    *PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReservationIsFreed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 63), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendDeathTestReservationIsFreedTest>(TestFactoryImpl::<PageBackendDeathTestReservationIsFreedTest>::new_page_backend_death_test_reservation_is_freed_test())).0).release().cast())
    };
}

impl PageBackendDeathTestReservationIsFreedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_DEATH_TEST_RESERVATION_IS_FREED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendDeathTestReservationIsFreedTestVtable {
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
pub struct PageBackendTreeTestAddNormalLookupRemoveTest {
    pub base: Test,
}

rt::derives!(PageBackendTreeTestAddNormalLookupRemoveTest, base: Test);

impl PageBackendTreeTestAddNormalLookupRemoveTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let writable_base = backend.try_allocate_normal_page_memory();
        let reserved_base = writable_base;
        let tree = backend.get_page_memory_region_tree_for_testing();
        assert_eq_4!(
            reserved_base.p(),
            Ptr::to(&mut tree.lookup(reserved_base).region().base()),
            c"reserved_base",
            c"tree.Lookup(reserved_base)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            81
        );
        assert_eq_4!(
            reserved_base.p(),
            Ptr::to(&mut tree.lookup(reserved_base.add(PAGE_SIZE).sub(1)).region().base()),
            c"reserved_base",
            c"tree.Lookup(reserved_base + kPageSize - 1)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            83
        );
        assert_eq_3!(Ptr::null(), tree.lookup(reserved_base.sub(1)), c"tree.Lookup(reserved_base - 1)", 84);
        assert_eq_3!(
            Ptr::null(),
            tree.lookup(reserved_base.add(PAGE_SIZE)),
            c"tree.Lookup(reserved_base + kPageSize)",
            85
        );
        backend.free_normal_page_memory(writable_base);
        assert_eq_3!(Ptr::null(), tree.lookup(reserved_base), c"tree.Lookup(reserved_base)", 87);
        assert_eq_4!(
            Ptr::null(),
            tree.lookup(reserved_base.add(PAGE_SIZE).sub(1)),
            c"tree.Lookup(reserved_base + kPageSize - 1)",
            88
        );
    }
}

pub static PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_tree_test_add_normal_lookup_remove_test_test_info() {
    *PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTreeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddNormalLookupRemove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 75)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 75), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 75), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendTreeTestAddNormalLookupRemoveTest>(TestFactoryImpl::<PageBackendTreeTestAddNormalLookupRemoveTest>::new_page_backend_tree_test_add_normal_lookup_remove_test())).0).release().cast())
    };
}

impl PageBackendTreeTestAddNormalLookupRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TREE_TEST_ADD_NORMAL_LOOKUP_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendTreeTestAddNormalLookupRemoveTestVtable {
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
pub struct PageBackendTreeTestAddLargeLookupRemoveTest {
    pub base: Test,
}

rt::derives!(PageBackendTreeTestAddLargeLookupRemoveTest, base: Test);

impl PageBackendTreeTestAddLargeLookupRemoveTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        let large_size: usize = 5012;
        let allocated_page_size = round_up_usize(large_size, allocator.allocate_page_size() as isize);
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let writable_base = backend.try_allocate_large_page_memory(large_size);
        let reserved_base = writable_base;
        let tree = backend.get_page_memory_region_tree_for_testing();
        assert_eq_4!(
            reserved_base.p(),
            Ptr::to(&mut tree.lookup(reserved_base).region().base()),
            c"reserved_base",
            c"tree.Lookup(reserved_base)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            100
        );
        assert_eq_4!(
            reserved_base.p(),
            Ptr::to(&mut tree.lookup(reserved_base.add(allocated_page_size).sub(1)).region().base()),
            c"reserved_base",
            c"tree.Lookup(reserved_base + allocated_page_size - 1)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            103
        );
        assert_eq_3!(Ptr::null(), tree.lookup(reserved_base.sub(1)), c"tree.Lookup(reserved_base - 1)", 104);
        assert_eq_3!(
            Ptr::null(),
            tree.lookup(reserved_base.add(allocated_page_size)),
            c"tree.Lookup(reserved_base + allocated_page_size)",
            105
        );
        backend.free_large_page_memory(writable_base);
        assert_eq_3!(Ptr::null(), tree.lookup(reserved_base), c"tree.Lookup(reserved_base)", 107);
        assert_eq_4!(
            Ptr::null(),
            tree.lookup(reserved_base.add(allocated_page_size).sub(1)),
            c"tree.Lookup(reserved_base + allocated_page_size - 1)",
            108
        );
    }
}

pub static PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_tree_test_add_large_lookup_remove_test_test_info() {
    *PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTreeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddLargeLookupRemove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 91), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendTreeTestAddLargeLookupRemoveTest>(TestFactoryImpl::<PageBackendTreeTestAddLargeLookupRemoveTest>::new_page_backend_tree_test_add_large_lookup_remove_test())).0).release().cast())
    };
}

impl PageBackendTreeTestAddLargeLookupRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TREE_TEST_ADD_LARGE_LOOKUP_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendTreeTestAddLargeLookupRemoveTestVtable {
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
pub struct PageBackendTreeTestAddLookupRemoveMultipleTest {
    pub base: Test,
}

rt::derives!(PageBackendTreeTestAddLookupRemoveMultipleTest, base: Test);

impl PageBackendTreeTestAddLookupRemoveMultipleTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        let large_size: usize = 3127;
        let allocated_page_size = round_up_usize(large_size, allocator.allocate_page_size() as isize);
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let tree = backend.get_page_memory_region_tree_for_testing();
        let writable_normal_base = backend.try_allocate_normal_page_memory();
        let reserved_normal_base = writable_normal_base;
        let writable_large_base = backend.try_allocate_large_page_memory(large_size);
        let reserved_large_base = writable_large_base;
        assert_eq_4!(
            reserved_normal_base.p(),
            Ptr::to(&mut tree.lookup(reserved_normal_base).region().base()),
            c"reserved_normal_base",
            c"tree.Lookup(reserved_normal_base)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            126
        );
        assert_eq_4!(
            reserved_normal_base.p(),
            Ptr::to(&mut tree.lookup(reserved_normal_base.add(PAGE_SIZE).sub(1)).region().base()),
            c"reserved_normal_base",
            c"tree.Lookup(reserved_normal_base + kPageSize - 1)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            128
        );
        assert_eq_4!(
            reserved_large_base.p(),
            Ptr::to(&mut tree.lookup(reserved_large_base).region().base()),
            c"reserved_large_base",
            c"tree.Lookup(reserved_large_base)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            130
        );
        assert_eq_4!(
            reserved_large_base.p(),
            Ptr::to(&mut tree.lookup(reserved_large_base.add(allocated_page_size).sub(1)).region().base()),
            c"reserved_large_base",
            c"tree.Lookup(reserved_large_base + allocated_page_size - 1) ->region() .base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            134
        );
        backend.free_normal_page_memory(writable_normal_base);
        assert_eq_4!(
            reserved_large_base.p(),
            Ptr::to(&mut tree.lookup(reserved_large_base).region().base()),
            c"reserved_large_base",
            c"tree.Lookup(reserved_large_base)->region().base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            139
        );
        assert_eq_4!(
            reserved_large_base.p(),
            Ptr::to(&mut tree.lookup(reserved_large_base.add(allocated_page_size).sub(1)).region().base()),
            c"reserved_large_base",
            c"tree.Lookup(reserved_large_base + allocated_page_size - 1) ->region() .base()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            143
        );
        backend.free_large_page_memory(writable_large_base);
        assert_eq_3!(Ptr::null(), tree.lookup(reserved_large_base), c"tree.Lookup(reserved_large_base)", 147);
        assert_eq_4!(
            Ptr::null(),
            tree.lookup(reserved_large_base.add(allocated_page_size).sub(1)),
            c"tree.Lookup(reserved_large_base + allocated_page_size - 1)",
            149
        );
    }
}

pub static PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_page_backend_tree_test_add_lookup_remove_multiple_test_test_info() {
    *PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTreeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddLookupRemoveMultiple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 111), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendTreeTestAddLookupRemoveMultipleTest>(TestFactoryImpl::<PageBackendTreeTestAddLookupRemoveMultipleTest>::new_page_backend_tree_test_add_lookup_remove_multiple_test())).0).release().cast())
    };
}

impl PageBackendTreeTestAddLookupRemoveMultipleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TREE_TEST_ADD_LOOKUP_REMOVE_MULTIPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendTreeTestAddLookupRemoveMultipleTestVtable {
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
pub struct PageBackendPoolTestConstructorEmptyTest {
    pub base: Test,
}

rt::derives!(PageBackendPoolTestConstructorEmptyTest, base: Test);

impl PageBackendPoolTestConstructorEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let pool = backend.page_pool();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<PageMemoryRegion>(c"nullptr".p(), c"pool.Take()".p(), Ptr::null(), pool.take()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                    156,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_constructor_empty_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructorEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 152), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendPoolTestConstructorEmptyTest>(TestFactoryImpl::<PageBackendPoolTestConstructorEmptyTest>::new_page_backend_pool_test_constructor_empty_test())).0).release().cast())
    };
}

impl PageBackendPoolTestConstructorEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_POOL_TEST_CONSTRUCTOR_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendPoolTestConstructorEmptyTestVtable {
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
pub struct PageBackendPoolTestAddTakeTest {
    pub base: Test,
}

rt::derives!(PageBackendPoolTestAddTakeTest, base: Test);

impl PageBackendPoolTestAddTakeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let pool = backend.page_pool();
        let raw_pool = pool.get_raw_pool_for_testing();
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            165
        );
        let writable_base1 = backend.try_allocate_normal_page_memory();
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            167
        );
        backend.free_normal_page_memory(writable_base1);
        expect_false!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            170
        );
        expect_true_3!(
            *raw_pool.index_mut(0),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool[0]",
            171
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"raw_pool[0]->region().base()".p(), c"writable_base1".p(), Ptr::to(&mut (*raw_pool.index_mut(0)).region().base()), writable_base1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let writable_base2 = backend.try_allocate_normal_page_memory();
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            175
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"writable_base1".p(), c"writable_base2".p(), writable_base1.p(), writable_base2.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                    176,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_add_take_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendPoolTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddTake".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    159,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                159,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                159,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageBackendPoolTestAddTakeTest>(
                    TestFactoryImpl::<PageBackendPoolTestAddTakeTest>::new_page_backend_pool_test_add_take_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageBackendPoolTestAddTakeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_POOL_TEST_ADD_TAKE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: PageBackendPoolTestAddTakeTestVtable {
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
pub struct PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest {
    pub base: Test,
}

rt::derives!(PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest, base: Test);

impl PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let pool = backend.page_pool();
        let raw_pool = pool.get_raw_pool_for_testing();
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            185
        );
        let writable_base1 = backend.try_allocate_normal_page_memory();
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            187
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.pooled_memory()),
            u32,
            usize,
            c"0u",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            188
        );
        backend.free_normal_page_memory(writable_base1);
        expect_false!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            191
        );
        expect_true_3!(
            *raw_pool.index_mut(0),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool[0]",
            192
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"raw_pool[0]->region().base()".p(), c"writable_base1".p(), Ptr::to(&mut (*raw_pool.index_mut(0)).region().base()), writable_base1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        193,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let size = (*raw_pool.index_mut(0)).region().size();
        expect_eq!(
            size.p(),
            Ptr::to(&mut pool.pooled_memory()),
            usize,
            usize,
            c"size",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            195
        );
        backend.release_pooled_pages();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.pooled_memory()),
            u32,
            usize,
            c"0u",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            198
        );
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            199
        );
        let writable_base2 = backend.try_allocate_normal_page_memory();
        expect_true!(
            raw_pool.empty(),
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            c"raw_pool.empty()",
            202
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.pooled_memory()),
            u32,
            usize,
            c"0u",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            203
        );
        // After release_pooled_pages() the memory is returned to the OS.
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            writable_base2.p(),
            c"writable_base2",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            205
        );
        // Should not die: memory is writable.
        rt::memset(writable_base2.cast::<rt::c_void>(), 12i32, size);
        backend.free_normal_page_memory(writable_base2);
    }
}

pub static PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_add_take_with_release_pooled_pages_in_between_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddTakeWithReleasePooledPagesInBetween".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 179)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 179), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 179), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest>(TestFactoryImpl::<PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest>::new_page_backend_pool_test_add_take_with_release_pooled_pages_in_between_test())).0).release().cast())
    };
}

impl PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(PAGE_BACKEND_POOL_TEST_ADD_TAKE_WITH_RELEASE_POOLED_PAGES_IN_BETWEEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendPoolTestAddTakeWithReleasePooledPagesInBetweenTestVtable {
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
pub struct PageBackendPoolTestPoolMemoryAccountingTest {
    pub base: Test,
}

rt::derives!(PageBackendPoolTestPoolMemoryAccountingTest, base: Test);

impl PageBackendPoolTestPoolMemoryAccountingTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let pool = backend.page_pool();
        let writable_base1 = backend.try_allocate_normal_page_memory();
        let writable_base2 = backend.try_allocate_normal_page_memory();
        backend.free_normal_page_memory(writable_base1);
        backend.free_normal_page_memory(writable_base2);
        let normal_page_size = (*pool.get_raw_pool_for_testing().index_mut(0)).region().size();
        expect_eq!(
            Ptr::to(&mut 2usize.wrapping_mul(normal_page_size)),
            Ptr::to(&mut pool.pooled_memory()),
            usize,
            usize,
            c"2 * normal_page_size",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            222
        );
        backend.release_pooled_pages();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.pooled_memory()),
            u32,
            usize,
            c"0u",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            224
        );
        let writable_base3 = backend.try_allocate_normal_page_memory();
        backend.free_normal_page_memory(writable_base3);
        expect_eq!(
            normal_page_size.p(),
            Ptr::to(&mut pool.pooled_memory()),
            usize,
            usize,
            c"normal_page_size",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            228
        );
        backend.release_pooled_pages();
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.pooled_memory()),
            u32,
            usize,
            c"0u",
            c"pool.PooledMemory()",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            230
        );
    }
}

pub static PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_pool_test_pool_memory_accounting_test_test_info() {
    *PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendPoolTest".p(), rt::zeroed!(allocator<i8>))).0), c"PoolMemoryAccounting".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 211), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendPoolTestPoolMemoryAccountingTest>(TestFactoryImpl::<PageBackendPoolTestPoolMemoryAccountingTest>::new_page_backend_pool_test_pool_memory_accounting_test())).0).release().cast())
    };
}

impl PageBackendPoolTestPoolMemoryAccountingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_POOL_TEST_POOL_MEMORY_ACCOUNTING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendPoolTestPoolMemoryAccountingTestVtable {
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
pub struct PageBackendTestAllocateNormalUsesPoolTest {
    pub base: Test,
}

rt::derives!(PageBackendTestAllocateNormalUsesPoolTest, base: Test);

impl PageBackendTestAllocateNormalUsesPoolTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let writeable_base1 = backend.try_allocate_normal_page_memory();
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            writeable_base1.p(),
            c"writeable_base1",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            237
        );
        backend.free_normal_page_memory(writeable_base1);
        let writeable_base2 = backend.try_allocate_normal_page_memory();
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            writeable_base2.p(),
            c"writeable_base2",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            240
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"writeable_base1".p(), c"writeable_base2".p(), writeable_base1.p(), writeable_base2.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                    241,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_allocate_normal_uses_pool_test_test_info() {
    *PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateNormalUsesPool".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 233)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 233), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 233), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendTestAllocateNormalUsesPoolTest>(TestFactoryImpl::<PageBackendTestAllocateNormalUsesPoolTest>::new_page_backend_test_allocate_normal_uses_pool_test())).0).release().cast())
    };
}

impl PageBackendTestAllocateNormalUsesPoolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TEST_ALLOCATE_NORMAL_USES_POOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendTestAllocateNormalUsesPoolTestVtable {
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
pub struct PageBackendTestAllocateLargeTest {
    pub base: Test,
}

rt::derives!(PageBackendTestAllocateLargeTest, base: Test);

impl PageBackendTestAllocateLargeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let writeable_base1 = backend.try_allocate_large_page_memory(13731);
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            writeable_base1.p(),
            c"writeable_base1",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            248
        );
        let writeable_base2 = backend.try_allocate_large_page_memory(9478);
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            writeable_base2.p(),
            c"writeable_base2",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            250
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u8_u8(c"writeable_base1".p(), c"writeable_base2".p(), writeable_base1.p(), writeable_base2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        251,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        backend.free_large_page_memory(writeable_base1);
        backend.free_large_page_memory(writeable_base2);
    }
}

pub static PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_allocate_large_test_test_info() {
    *PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AllocateLarge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    244,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                244,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                244,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageBackendTestAllocateLargeTest>(
                    TestFactoryImpl::<PageBackendTestAllocateLargeTest>::new_page_backend_test_allocate_large_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageBackendTestAllocateLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TEST_ALLOCATE_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendTestAllocateLargeTestVtable {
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
pub struct PageBackendTestLookupNormalTest {
    pub base: Test,
}

rt::derives!(PageBackendTestLookupNormalTest, base: Test);

impl PageBackendTestLookupNormalTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let writeable_base = backend.try_allocate_normal_page_memory();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8(c"nullptr".p(), c"backend.Lookup(writeable_base - 1)".p(), Ptr::null(), backend.lookup(writeable_base.sub(1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        260,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"writeable_base".p(), c"backend.Lookup(writeable_base)".p(), writeable_base.p(), Ptr::to(&mut backend.lookup(writeable_base))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        261,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"writeable_base".p(), c"backend.Lookup(writeable_base + kPageSize - 1)".p(), writeable_base.p(), Ptr::to(&mut backend.lookup(writeable_base.add(PAGE_SIZE).sub(1)))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        262,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8(c"nullptr".p(), c"backend.Lookup(writeable_base + kPageSize)".p(), Ptr::null(), backend.lookup(writeable_base.add(PAGE_SIZE))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                    263,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_lookup_normal_test_test_info() {
    *PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LookupNormal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    256,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                256,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageBackendTestLookupNormalTest>(
                    TestFactoryImpl::<PageBackendTestLookupNormalTest>::new_page_backend_test_lookup_normal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageBackendTestLookupNormalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TEST_LOOKUP_NORMAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendTestLookupNormalTestVtable {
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
pub struct PageBackendTestLookupLargeTest {
    pub base: Test,
}

rt::derives!(PageBackendTestLookupLargeTest, base: Test);

impl PageBackendTestLookupLargeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
        let size: usize = 7934;
        let writeable_base = backend.try_allocate_large_page_memory(size);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8(c"nullptr".p(), c"backend.Lookup(writeable_base - 1)".p(), Ptr::null(), backend.lookup(writeable_base.sub(1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        271,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"writeable_base".p(), c"backend.Lookup(writeable_base)".p(), writeable_base.p(), Ptr::to(&mut backend.lookup(writeable_base))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                        272,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"writeable_base".p(), c"backend.Lookup(writeable_base + kSize - 1)".p(), writeable_base.p(), Ptr::to(&mut backend.lookup(writeable_base.add(size).sub(1)))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                    273,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_backend_test_lookup_large_test_test_info() {
    *PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LookupLarge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    266,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                266,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(),
                266,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageBackendTestLookupLargeTest>(
                    TestFactoryImpl::<PageBackendTestLookupLargeTest>::new_page_backend_test_lookup_large_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageBackendTestLookupLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PAGE_BACKEND_TEST_LOOKUP_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: PageBackendTestLookupLargeTestVtable {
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
pub struct PageBackendDeathTestDestructingBackendDestroysPageMemoryTest {
    pub base: Test,
}

rt::derives!(PageBackendDeathTestDestructingBackendDestroysPageMemoryTest, base: Test);

impl PageBackendDeathTestDestructingBackendDestroysPageMemoryTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::local!(allocator = PageAllocator::construct());
        let base: Ptr<u8> = {
            rt::object!(backend = PageBackend::construct(allocator.cast(), allocator.cast()));
            backend.try_allocate_normal_page_memory()
        };
        expect_death_if_supported!(
            access(base.add(0)),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"access(base[0])",
            c"../../test/unittests/heap/cppgc/page-memory-unittest.cc",
            283
        );
    }
}

pub static PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_page_backend_death_test_destructing_backend_destroys_page_memory_test_test_info() {
    *PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageBackendDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"DestructingBackendDestroysPageMemory".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 276)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 276), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/page-memory-unittest.cc".p(), 276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageBackendDeathTestDestructingBackendDestroysPageMemoryTest>(TestFactoryImpl::<PageBackendDeathTestDestructingBackendDestroysPageMemoryTest>::new_page_backend_death_test_destructing_backend_destroys_page_memory_test())).0).release().cast())
    };
}

impl PageBackendDeathTestDestructingBackendDestroysPageMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(PAGE_BACKEND_DEATH_TEST_DESTRUCTING_BACKEND_DESTROYS_PAGE_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PageBackendDeathTestDestructingBackendDestroysPageMemoryTestVtable {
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
