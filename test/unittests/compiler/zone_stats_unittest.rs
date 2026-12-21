// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/zone-stats-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrZoneStatsTestEmptyTest, UniquePtrZoneStatsTestMultipleZonesWithDeletionTest,
    UniquePtrZoneStatsTestSimpleAllocationLoopTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::zone_stats::{StatsScope, ZoneStats, ZoneStatsScope};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_stats_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest {
    pub base: TestWithPlatform,
    pub allocator: AccountingAllocator,
    pub zone_stats: ZoneStats,
    pub rng: RandomNumberGenerator,
}

rt::derives!(ZoneStatsTest, base: TestWithPlatform);

impl ZoneStatsTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ZONE_STATS_TEST_VTABLE));
        self.zone_stats.destroy();
        self.allocator.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ZONE_STATS_TEST_VTABLE));
        self.allocator.construct();
        self.zone_stats.construct(self.allocator.p());
        self.rng.construct();
    }

    #[inline]
    pub unsafe fn zone_stats(&self) -> Ptr<ZoneStats> { self.zone_stats.p() }

    #[inline]
    pub unsafe fn expect_for_pool(&self, current: usize, max: usize, total: usize) {
        assert_eq!(
            current.p(),
            Ptr::to(&mut self.zone_stats().get_current_allocated_bytes()),
            usize,
            usize,
            c"current",
            c"zone_stats()->GetCurrentAllocatedBytes()",
            c"../../test/unittests/compiler/zone-stats-unittest.cc",
            21
        );
        assert_eq!(
            max.p(),
            Ptr::to(&mut self.zone_stats().get_max_allocated_bytes()),
            usize,
            usize,
            c"max",
            c"zone_stats()->GetMaxAllocatedBytes()",
            c"../../test/unittests/compiler/zone-stats-unittest.cc",
            22
        );
        assert_eq_2!(
            total.p(),
            Ptr::to(&mut self.zone_stats().get_total_allocated_bytes()),
            usize,
            usize,
            c"total",
            c"zone_stats()->GetTotalAllocatedBytes()",
            c"../../test/unittests/compiler/zone-stats-unittest.cc",
            23
        );
    }

    #[inline]
    pub unsafe fn expect(&self, stats: Ptr<StatsScope>, current: usize, max: usize, total: usize) {
        assert_eq!(
            current.p(),
            Ptr::to(&mut stats.get_current_allocated_bytes()),
            usize,
            usize,
            c"current",
            c"stats->GetCurrentAllocatedBytes()",
            c"../../test/unittests/compiler/zone-stats-unittest.cc",
            28
        );
        assert_eq!(
            max.p(),
            Ptr::to(&mut stats.get_max_allocated_bytes()),
            usize,
            usize,
            c"max",
            c"stats->GetMaxAllocatedBytes()",
            c"../../test/unittests/compiler/zone-stats-unittest.cc",
            29
        );
        assert_eq_2!(
            total.p(),
            Ptr::to(&mut stats.get_total_allocated_bytes()),
            usize,
            usize,
            c"total",
            c"stats->GetTotalAllocatedBytes()",
            c"../../test/unittests/compiler/zone-stats-unittest.cc",
            30
        );
    }

    #[inline]
    pub unsafe fn allocate(&self, zone: Ptr<Zone>) -> usize {
        let bytes = self.rng.next_int_with_max(25).wrapping_add(7) as usize;
        let size_before = zone.allocation_size();
        zone.allocate(bytes);
        zone.allocation_size().wrapping_sub(size_before)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestVtable {
    pub destroy: unsafe fn(*mut ZoneStatsTest),
    pub delete: unsafe fn(*mut ZoneStatsTest),
    pub set_up: unsafe fn(*mut ZoneStatsTest),
    pub tear_down: unsafe fn(*mut ZoneStatsTest),
    pub test_body: unsafe fn(*mut ZoneStatsTest),
    pub setup: unsafe fn(*mut ZoneStatsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_STATS_TEST_VTABLE: rt::Const<(rt::VTable<ZoneStatsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneStatsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestEmptyTest {
    pub base: ZoneStatsTest,
}

rt::derives!(ZoneStatsTestEmptyTest, base: ZoneStatsTest);

impl ZoneStatsTestEmptyTest {
    pub unsafe fn test_body(&self) {
        self.expect_for_pool(0, 0, 0);
        {
            rt::object!(stats = StatsScope::construct(self.zone_stats()));
            self.expect(stats, 0, 0, 0);
        }
        self.expect_for_pool(0, 0, 0);
        {
            rt::scoped!(ZoneStatsScope, scope = ZoneStatsScope::new(self.zone_stats(), c"TestBody".p(), false));
            scope.zone();
        }
        self.expect_for_pool(0, 0, 0);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneStatsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/zone-stats-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_type_id_zone_stats_test(),
            SuiteApiResolver::<ZoneStatsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<ZoneStatsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneStatsTestEmptyTest>(TestFactoryImpl::<
                    ZoneStatsTestEmptyTest,
                >::new_zone_stats_test_empty_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ZoneStatsTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneStatsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_STATS_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneStatsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut ZoneStatsTestEmptyTest),
    pub delete: unsafe fn(*mut ZoneStatsTestEmptyTest),
    pub set_up: unsafe fn(*mut ZoneStatsTestEmptyTest),
    pub tear_down: unsafe fn(*mut ZoneStatsTestEmptyTest),
    pub test_body: unsafe fn(*mut ZoneStatsTestEmptyTest),
    pub setup: unsafe fn(*mut ZoneStatsTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_STATS_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<ZoneStatsTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneStatsTestEmptyTestVtable {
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
pub struct ZoneStatsTestMultipleZonesWithDeletionTest {
    pub base: ZoneStatsTest,
}

rt::derives!(ZoneStatsTestMultipleZonesWithDeletionTest, base: ZoneStatsTest);

impl ZoneStatsTestMultipleZonesWithDeletionTest {
    pub unsafe fn test_body(&self) {
        rt::local!(scopes, [Ptr<ZoneStatsScope>; ARRAY_SIZE]);
        // Initialize.
        let mut before_stats: usize = 0;
        for i in 0..ARRAY_SIZE {
            *scopes.cast::<Ptr<ZoneStatsScope>>().add(i).m() = rt::new_at(
                rt::operator_new(size_of::<ZoneStatsScope>()).cast::<ZoneStatsScope>(),
                ZoneStatsScope::new(self.zone_stats(), c"TestBody".p(), false),
            );
            before_stats =
                before_stats.wrapping_add(self.allocate((*scopes.cast::<Ptr<ZoneStatsScope>>().add(i)).zone())); // Add some stuff.
        }
        self.expect_for_pool(before_stats, before_stats, before_stats);
        rt::object!(stats = StatsScope::construct(self.zone_stats()));
        let mut before_deletion: usize = 0;
        for i in 0..ARRAY_SIZE {
            before_deletion =
                before_deletion.wrapping_add(self.allocate((*scopes.cast::<Ptr<ZoneStatsScope>>().add(i)).zone())); // Add some stuff.
        }
        self.expect(stats, before_deletion, before_deletion, before_deletion);
        self.expect_for_pool(
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
        );
        // Delete the scopes and create new ones.
        for i in 0..ARRAY_SIZE {
            let p = *scopes.cast::<Ptr<ZoneStatsScope>>().add(i);
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            *scopes.cast::<Ptr<ZoneStatsScope>>().add(i).m() = rt::new_at(
                rt::operator_new(size_of::<ZoneStatsScope>()).cast::<ZoneStatsScope>(),
                ZoneStatsScope::new(self.zone_stats(), c"TestBody".p(), false),
            );
        }
        self.expect(stats, 0, before_deletion, before_deletion);
        self.expect_for_pool(0, before_stats.wrapping_add(before_deletion), before_stats.wrapping_add(before_deletion));
        let mut after_deletion: usize = 0;
        for i in 0..ARRAY_SIZE {
            after_deletion =
                after_deletion.wrapping_add(self.allocate((*scopes.cast::<Ptr<ZoneStatsScope>>().add(i)).zone())); // Add some stuff.
        }
        self.expect(
            stats,
            after_deletion,
            after_deletion.max(before_deletion),
            before_deletion.wrapping_add(after_deletion),
        );
        self.expect_for_pool(
            after_deletion,
            after_deletion.max(before_stats.wrapping_add(before_deletion)),
            before_stats.wrapping_add(before_deletion).wrapping_add(after_deletion),
        );
        // Cleanup.
        for i in 0..ARRAY_SIZE {
            let p = *scopes.cast::<Ptr<ZoneStatsScope>>().add(i);
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
        }
        self.expect(stats, 0, after_deletion.max(before_deletion), before_deletion.wrapping_add(after_deletion));
        self.expect_for_pool(
            0,
            after_deletion.max(before_stats.wrapping_add(before_deletion)),
            before_stats.wrapping_add(before_deletion).wrapping_add(after_deletion),
        );
    }
}

pub static ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_zone_stats_test_multiple_zones_with_deletion_test_test_info() {
    *ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneStatsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleZonesWithDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/zone-stats-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_zone_stats_test(), SuiteApiResolver::<ZoneStatsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".p(), 60), SuiteApiResolver::<ZoneStatsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneStatsTestMultipleZonesWithDeletionTest>(TestFactoryImpl::<ZoneStatsTestMultipleZonesWithDeletionTest>::new_zone_stats_test_multiple_zones_with_deletion_test())).0).release().cast())
    };
}

pub const ARRAY_SIZE: usize = 10;

impl ZoneStatsTestMultipleZonesWithDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneStatsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneStatsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestMultipleZonesWithDeletionTestVtable {
    pub destroy: unsafe fn(*mut ZoneStatsTestMultipleZonesWithDeletionTest),
    pub delete: unsafe fn(*mut ZoneStatsTestMultipleZonesWithDeletionTest),
    pub set_up: unsafe fn(*mut ZoneStatsTestMultipleZonesWithDeletionTest),
    pub tear_down: unsafe fn(*mut ZoneStatsTestMultipleZonesWithDeletionTest),
    pub test_body: unsafe fn(*mut ZoneStatsTestMultipleZonesWithDeletionTest),
    pub setup: unsafe fn(*mut ZoneStatsTestMultipleZonesWithDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneStatsTestMultipleZonesWithDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneStatsTestMultipleZonesWithDeletionTestVtable {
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
pub struct ZoneStatsTestSimpleAllocationLoopTest {
    pub base: ZoneStatsTest,
}

rt::derives!(ZoneStatsTestSimpleAllocationLoopTest, base: ZoneStatsTest);

impl ZoneStatsTestSimpleAllocationLoopTest {
    pub unsafe fn test_body(&self) {
        let runs: i32 = 20;
        let mut total_allocated: usize = 0;
        let mut max_loop_allocation: usize = 0;
        rt::object!(outer_stats = StatsScope::construct(self.zone_stats()));
        {
            rt::scoped!(ZoneStatsScope, outer_scope = ZoneStatsScope::new(self.zone_stats(), c"TestBody".p(), false));
            let mut outer_allocated: usize = 0;
            for _ in 0..runs {
                let bytes = self.allocate(outer_scope.zone());
                outer_allocated = outer_allocated.wrapping_add(bytes);
                total_allocated = total_allocated.wrapping_add(bytes);
                rt::object!(inner_stats = StatsScope::construct(self.zone_stats()));
                let mut allocated: usize = 0;
                {
                    rt::scoped!(
                        ZoneStatsScope,
                        inner_scope = ZoneStatsScope::new(self.zone_stats(), c"TestBody".p(), false)
                    );
                    for _ in 0..20i32 {
                        let bytes = self.allocate(inner_scope.zone());
                        allocated = allocated.wrapping_add(bytes);
                        total_allocated = total_allocated.wrapping_add(bytes);
                        max_loop_allocation = max_loop_allocation.max(outer_allocated.wrapping_add(allocated));
                        self.expect(inner_stats, allocated, allocated, allocated);
                        self.expect(
                            outer_stats,
                            outer_allocated.wrapping_add(allocated),
                            max_loop_allocation,
                            total_allocated,
                        );
                        self.expect_for_pool(
                            outer_allocated.wrapping_add(allocated),
                            max_loop_allocation,
                            total_allocated,
                        );
                    }
                }
                self.expect(inner_stats, 0, allocated, allocated);
                self.expect(outer_stats, outer_allocated, max_loop_allocation, total_allocated);
                self.expect_for_pool(outer_allocated, max_loop_allocation, total_allocated);
            }
        }
        self.expect(outer_stats, 0, max_loop_allocation, total_allocated);
        self.expect_for_pool(0, max_loop_allocation, total_allocated);
    }
}

pub static ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_zone_stats_test_simple_allocation_loop_test_test_info() {
    *ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneStatsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAllocationLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/zone-stats-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_zone_stats_test(), SuiteApiResolver::<ZoneStatsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".p(), 117), SuiteApiResolver::<ZoneStatsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneStatsTestSimpleAllocationLoopTest>(TestFactoryImpl::<ZoneStatsTestSimpleAllocationLoopTest>::new_zone_stats_test_simple_allocation_loop_test())).0).release().cast())
    };
}

impl ZoneStatsTestSimpleAllocationLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneStatsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneStatsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestSimpleAllocationLoopTestVtable {
    pub destroy: unsafe fn(*mut ZoneStatsTestSimpleAllocationLoopTest),
    pub delete: unsafe fn(*mut ZoneStatsTestSimpleAllocationLoopTest),
    pub set_up: unsafe fn(*mut ZoneStatsTestSimpleAllocationLoopTest),
    pub tear_down: unsafe fn(*mut ZoneStatsTestSimpleAllocationLoopTest),
    pub test_body: unsafe fn(*mut ZoneStatsTestSimpleAllocationLoopTest),
    pub setup: unsafe fn(*mut ZoneStatsTestSimpleAllocationLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneStatsTestSimpleAllocationLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneStatsTestSimpleAllocationLoopTestVtable {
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
