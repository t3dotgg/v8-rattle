// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/zone-stats-unittest.cc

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
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest {
    pub base: TestWithPlatform,
    pub allocator: AccountingAllocator,
    pub zone_stats: ZoneStats,
    pub rng: RandomNumberGenerator,
}

impl ZoneStatsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ZONE_STATS_TEST_VTABLE);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(ZONE_STATS_TEST_VTABLE);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        ZoneStats::construct(&raw mut (*this).zone_stats, &raw mut (*this).allocator);
        RandomNumberGenerator::construct(&raw mut (*this).rng);
    }

    #[inline]
    pub unsafe fn zone_stats(this: *mut Self) -> *mut ZoneStats { &raw mut (*this).zone_stats }

    #[inline]
    pub unsafe fn expect_for_pool(this: *mut Self, current: usize, max: usize, total: usize) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"current".as_ptr(),
                c"zone_stats()->GetCurrentAllocatedBytes()".as_ptr(),
                &raw const current,
                &ZoneStats::get_current_allocated_bytes(Self::zone_stats(this)),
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
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"zone_stats()->GetMaxAllocatedBytes()".as_ptr(),
                &raw const max,
                &ZoneStats::get_max_allocated_bytes(Self::zone_stats(this)),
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
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"total".as_ptr(),
                c"zone_stats()->GetTotalAllocatedBytes()".as_ptr(),
                &raw const total,
                &ZoneStats::get_total_allocated_bytes(Self::zone_stats(this)),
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
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn expect(this: *mut Self, stats: *mut StatsScope, current: usize, max: usize, total: usize) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"current".as_ptr(),
                c"stats->GetCurrentAllocatedBytes()".as_ptr(),
                &raw const current,
                &StatsScope::get_current_allocated_bytes(stats),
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
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"stats->GetMaxAllocatedBytes()".as_ptr(),
                &raw const max,
                &StatsScope::get_max_allocated_bytes(stats),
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
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"total".as_ptr(),
                c"stats->GetTotalAllocatedBytes()".as_ptr(),
                &raw const total,
                &StatsScope::get_total_allocated_bytes(stats),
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
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, zone: *mut Zone) -> usize {
        let bytes = RandomNumberGenerator::next_int_with_max(&raw mut (*this).rng, 25).wrapping_add(7) as usize;
        let size_before = Zone::allocation_size(zone);
        Zone::allocate(zone, bytes);
        Zone::allocation_size(zone).wrapping_sub(size_before)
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
    type_info: std::ptr::null(),
    slots: ZoneStatsTestVtable {
        destroy: ZoneStatsTest::destroy,
        delete: |p0| unsafe {
            ZoneStatsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestEmptyTest {
    pub base: ZoneStatsTest,
}

impl ZoneStatsTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        ZoneStatsTest::expect_for_pool(this as *mut ZoneStatsTest, 0, 0, 0);
        {
            rt::object!(stats = StatsScope::construct(ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest)));
            ZoneStatsTest::expect(this as *mut ZoneStatsTest, stats, 0, 0, 0);
        }
        ZoneStatsTest::expect_for_pool(this as *mut ZoneStatsTest, 0, 0, 0);
        {
            rt::scoped!(
                ZoneStatsScope,
                scope = ZoneStatsScope::new(
                    ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                    c"TestBody".as_ptr(),
                    false
                )
            );
            ZoneStatsScope::zone(&raw mut scope);
        }
        ZoneStatsTest::expect_for_pool(this as *mut ZoneStatsTest, 0, 0, 0);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ZoneStatsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                46,
            ))
            .0,
            get_type_id_zone_stats_test(),
            SuiteApiResolver::<ZoneStatsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<ZoneStatsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrZoneStatsTestEmptyTest::release(
                &mut rt::scoped(
                    make_unique::<TestFactoryImpl<ZoneStatsTestEmptyTest>, UniquePtrZoneStatsTestEmptyTest>(
                        TestFactoryImpl::<ZoneStatsTestEmptyTest>::new_zone_stats_test_empty_test(),
                    ),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ZoneStatsTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneStatsTest::construct(this as *mut ZoneStatsTest);
        *(this as *mut *const rt::Table) = rt::table!(ZONE_STATS_TEST_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneStatsTest::destroy(this as *mut ZoneStatsTest); }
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
        type_info: std::ptr::null(),
        slots: ZoneStatsTestEmptyTestVtable {
            destroy: ZoneStatsTestEmptyTest::destroy,
            delete: |p0| unsafe {
                ZoneStatsTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneStatsTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestMultipleZonesWithDeletionTest {
    pub base: ZoneStatsTest,
}

impl ZoneStatsTestMultipleZonesWithDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(scopes, [*mut ZoneStatsScope; ARRAY_SIZE]);
        // Initialize.
        let mut before_stats: usize = 0;
        for i in 0..ARRAY_SIZE {
            *(scopes as *mut *mut ZoneStatsScope).add(i) = rt::new_at(
                rt::operator_new(size_of::<ZoneStatsScope>()) as *mut ZoneStatsScope,
                ZoneStatsScope::new(ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest), c"TestBody".as_ptr(), false),
            );
            before_stats = before_stats.wrapping_add(ZoneStatsTest::allocate(
                this as *mut ZoneStatsTest,
                ZoneStatsScope::zone(*(scopes as *mut *mut ZoneStatsScope).add(i)),
            )); // Add some stuff.
        }
        ZoneStatsTest::expect_for_pool(this as *mut ZoneStatsTest, before_stats, before_stats, before_stats);
        rt::object!(stats = StatsScope::construct(ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest)));
        let mut before_deletion: usize = 0;
        for i in 0..ARRAY_SIZE {
            before_deletion = before_deletion.wrapping_add(ZoneStatsTest::allocate(
                this as *mut ZoneStatsTest,
                ZoneStatsScope::zone(*(scopes as *mut *mut ZoneStatsScope).add(i)),
            )); // Add some stuff.
        }
        ZoneStatsTest::expect(this as *mut ZoneStatsTest, stats, before_deletion, before_deletion, before_deletion);
        ZoneStatsTest::expect_for_pool(
            this as *mut ZoneStatsTest,
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
        );
        // Delete the scopes and create new ones.
        for i in 0..ARRAY_SIZE {
            let p = *(scopes as *mut *mut ZoneStatsScope).add(i);
            if !p.is_null() {
                ZoneStatsScope::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            *(scopes as *mut *mut ZoneStatsScope).add(i) = rt::new_at(
                rt::operator_new(size_of::<ZoneStatsScope>()) as *mut ZoneStatsScope,
                ZoneStatsScope::new(ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest), c"TestBody".as_ptr(), false),
            );
        }
        ZoneStatsTest::expect(this as *mut ZoneStatsTest, stats, 0, before_deletion, before_deletion);
        ZoneStatsTest::expect_for_pool(
            this as *mut ZoneStatsTest,
            0,
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
        );
        let mut after_deletion: usize = 0;
        for i in 0..ARRAY_SIZE {
            after_deletion = after_deletion.wrapping_add(ZoneStatsTest::allocate(
                this as *mut ZoneStatsTest,
                ZoneStatsScope::zone(*(scopes as *mut *mut ZoneStatsScope).add(i)),
            )); // Add some stuff.
        }
        ZoneStatsTest::expect(
            this as *mut ZoneStatsTest,
            stats,
            after_deletion,
            after_deletion.max(before_deletion),
            before_deletion.wrapping_add(after_deletion),
        );
        ZoneStatsTest::expect_for_pool(
            this as *mut ZoneStatsTest,
            after_deletion,
            after_deletion.max(before_stats.wrapping_add(before_deletion)),
            before_stats.wrapping_add(before_deletion).wrapping_add(after_deletion),
        );
        // Cleanup.
        for i in 0..ARRAY_SIZE {
            let p = *(scopes as *mut *mut ZoneStatsScope).add(i);
            if !p.is_null() {
                ZoneStatsScope::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
        }
        ZoneStatsTest::expect(
            this as *mut ZoneStatsTest,
            stats,
            0,
            after_deletion.max(before_deletion),
            before_deletion.wrapping_add(after_deletion),
        );
        ZoneStatsTest::expect_for_pool(
            this as *mut ZoneStatsTest,
            0,
            after_deletion.max(before_stats.wrapping_add(before_deletion)),
            before_stats.wrapping_add(before_deletion).wrapping_add(after_deletion),
        );
    }
}

pub static ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_zone_stats_test_multiple_zones_with_deletion_test_test_info() {
    *ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ZoneStatsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MultipleZonesWithDeletion".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 60)).0, get_type_id_zone_stats_test(), SuiteApiResolver::<ZoneStatsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(), 60), SuiteApiResolver::<ZoneStatsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(), 60), UniquePtrZoneStatsTestMultipleZonesWithDeletionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ZoneStatsTestMultipleZonesWithDeletionTest>, UniquePtrZoneStatsTestMultipleZonesWithDeletionTest>(TestFactoryImpl::<ZoneStatsTestMultipleZonesWithDeletionTest>::new_zone_stats_test_multiple_zones_with_deletion_test())).0) as *mut TestFactoryBase)
    };
}

pub const ARRAY_SIZE: usize = 10;

impl ZoneStatsTestMultipleZonesWithDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneStatsTest::construct(this as *mut ZoneStatsTest);
        *(this as *mut *const rt::Table) = rt::table!(ZONE_STATS_TEST_MULTIPLE_ZONES_WITH_DELETION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneStatsTest::destroy(this as *mut ZoneStatsTest); }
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
    type_info: std::ptr::null(),
    slots: ZoneStatsTestMultipleZonesWithDeletionTestVtable {
        destroy: ZoneStatsTestMultipleZonesWithDeletionTest::destroy,
        delete: |p0| unsafe {
            ZoneStatsTestMultipleZonesWithDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneStatsTestMultipleZonesWithDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTestSimpleAllocationLoopTest {
    pub base: ZoneStatsTest,
}

impl ZoneStatsTestSimpleAllocationLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let runs: i32 = 20;
        let mut total_allocated: usize = 0;
        let mut max_loop_allocation: usize = 0;
        rt::object!(outer_stats = StatsScope::construct(ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest)));
        {
            rt::scoped!(
                ZoneStatsScope,
                outer_scope = ZoneStatsScope::new(
                    ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                    c"TestBody".as_ptr(),
                    false
                )
            );
            let mut outer_allocated: usize = 0;
            for _ in 0..runs {
                let bytes =
                    ZoneStatsTest::allocate(this as *mut ZoneStatsTest, ZoneStatsScope::zone(&raw mut outer_scope));
                outer_allocated = outer_allocated.wrapping_add(bytes);
                total_allocated = total_allocated.wrapping_add(bytes);
                rt::object!(inner_stats = StatsScope::construct(ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest)));
                let mut allocated: usize = 0;
                {
                    rt::scoped!(
                        ZoneStatsScope,
                        inner_scope = ZoneStatsScope::new(
                            ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                            c"TestBody".as_ptr(),
                            false
                        )
                    );
                    for _ in 0..20i32 {
                        let bytes = ZoneStatsTest::allocate(
                            this as *mut ZoneStatsTest,
                            ZoneStatsScope::zone(&raw mut inner_scope),
                        );
                        allocated = allocated.wrapping_add(bytes);
                        total_allocated = total_allocated.wrapping_add(bytes);
                        max_loop_allocation = max_loop_allocation.max(outer_allocated.wrapping_add(allocated));
                        ZoneStatsTest::expect(this as *mut ZoneStatsTest, inner_stats, allocated, allocated, allocated);
                        ZoneStatsTest::expect(
                            this as *mut ZoneStatsTest,
                            outer_stats,
                            outer_allocated.wrapping_add(allocated),
                            max_loop_allocation,
                            total_allocated,
                        );
                        ZoneStatsTest::expect_for_pool(
                            this as *mut ZoneStatsTest,
                            outer_allocated.wrapping_add(allocated),
                            max_loop_allocation,
                            total_allocated,
                        );
                    }
                }
                ZoneStatsTest::expect(this as *mut ZoneStatsTest, inner_stats, 0, allocated, allocated);
                ZoneStatsTest::expect(
                    this as *mut ZoneStatsTest,
                    outer_stats,
                    outer_allocated,
                    max_loop_allocation,
                    total_allocated,
                );
                ZoneStatsTest::expect_for_pool(
                    this as *mut ZoneStatsTest,
                    outer_allocated,
                    max_loop_allocation,
                    total_allocated,
                );
            }
        }
        ZoneStatsTest::expect(this as *mut ZoneStatsTest, outer_stats, 0, max_loop_allocation, total_allocated);
        ZoneStatsTest::expect_for_pool(this as *mut ZoneStatsTest, 0, max_loop_allocation, total_allocated);
    }
}

pub static ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_zone_stats_test_simple_allocation_loop_test_test_info() {
    *ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ZoneStatsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SimpleAllocationLoop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 117)).0, get_type_id_zone_stats_test(), SuiteApiResolver::<ZoneStatsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(), 117), SuiteApiResolver::<ZoneStatsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(), 117), UniquePtrZoneStatsTestSimpleAllocationLoopTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ZoneStatsTestSimpleAllocationLoopTest>, UniquePtrZoneStatsTestSimpleAllocationLoopTest>(TestFactoryImpl::<ZoneStatsTestSimpleAllocationLoopTest>::new_zone_stats_test_simple_allocation_loop_test())).0) as *mut TestFactoryBase)
    };
}

impl ZoneStatsTestSimpleAllocationLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneStatsTest::construct(this as *mut ZoneStatsTest);
        *(this as *mut *const rt::Table) = rt::table!(ZONE_STATS_TEST_SIMPLE_ALLOCATION_LOOP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneStatsTest::destroy(this as *mut ZoneStatsTest); }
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
    type_info: std::ptr::null(),
    slots: ZoneStatsTestSimpleAllocationLoopTestVtable {
        destroy: ZoneStatsTestSimpleAllocationLoopTest::destroy,
        delete: |p0| unsafe {
            ZoneStatsTestSimpleAllocationLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ZoneStatsTestSimpleAllocationLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
