// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/zone-stats-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3bfc_73bfc, make_unique_T_712, unique_ptr_36b8, unique_ptr_ab83};
use crate::lib::string::basic_string;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_Scope, ZoneStats_StatsScope};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ZoneStatsTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub allocator_: AccountingAllocator,
    pub zone_stats_: ZoneStats,
    pub rng: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_vtable {
    pub destroy: unsafe fn(*mut ZoneStatsTest),
    pub delete: unsafe fn(*mut ZoneStatsTest),
    pub SetUp: unsafe fn(*mut ZoneStatsTest),
    pub TearDown: unsafe fn(*mut ZoneStatsTest),
    pub TestBody: unsafe fn(*mut ZoneStatsTest),
    pub Setup: unsafe fn(*mut ZoneStatsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneStatsTest_VTABLE: rt::Const<(rt::VTable<ZoneStatsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneStatsTest_vtable {
        destroy: ZoneStatsTest::dtor,
        delete: |p0| unsafe {
            ZoneStatsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ZoneStatsTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ZoneStatsTest_VTABLE.0.0.slots as *const rt::Table;
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const ZoneStatsTest_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        ZoneStats::ctor(&raw mut (*this).zone_stats_, &raw mut (*this).allocator_);
        RandomNumberGenerator::ctor(&raw mut (*this).rng);
    }

    #[inline]
    pub unsafe fn zone_stats(this: *mut Self) -> *mut ZoneStats { &raw mut (*this).zone_stats_ }

    #[inline]
    pub unsafe fn ExpectForPool(this: *mut Self, current: usize, max: usize, total: usize) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"current".as_ptr(),
                c"zone_stats()->GetCurrentAllocatedBytes()".as_ptr(),
                &raw const current,
                &ZoneStats::GetCurrentAllocatedBytes(Self::zone_stats(this)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"zone_stats()->GetMaxAllocatedBytes()".as_ptr(),
                &raw const max,
                &ZoneStats::GetMaxAllocatedBytes(Self::zone_stats(this)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"total".as_ptr(),
                c"zone_stats()->GetTotalAllocatedBytes()".as_ptr(),
                &raw const total,
                &ZoneStats::GetTotalAllocatedBytes(Self::zone_stats(this)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Expect(this: *mut Self, stats: *mut ZoneStats_StatsScope, current: usize, max: usize, total: usize) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"current".as_ptr(),
                c"stats->GetCurrentAllocatedBytes()".as_ptr(),
                &raw const current,
                &ZoneStats_StatsScope::GetCurrentAllocatedBytes(stats),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"stats->GetMaxAllocatedBytes()".as_ptr(),
                &raw const max,
                &ZoneStats_StatsScope::GetMaxAllocatedBytes(stats),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"total".as_ptr(),
                c"stats->GetTotalAllocatedBytes()".as_ptr(),
                &raw const total,
                &ZoneStats_StatsScope::GetTotalAllocatedBytes(stats),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, zone: *mut Zone) -> usize {
        let bytes = RandomNumberGenerator::NextInt_i32(&raw mut (*this).rng, 25).wrapping_add(7) as usize;
        let size_before = Zone::allocation_size(zone);
        Zone::Allocate(zone, bytes);
        Zone::allocation_size(zone).wrapping_sub(size_before)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_Empty_Test {
    pub base: ZoneStatsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneStatsTest_Empty_Test),
    pub delete: unsafe fn(*mut ZoneStatsTest_Empty_Test),
    pub SetUp: unsafe fn(*mut ZoneStatsTest_Empty_Test),
    pub TearDown: unsafe fn(*mut ZoneStatsTest_Empty_Test),
    pub TestBody: unsafe fn(*mut ZoneStatsTest_Empty_Test),
    pub Setup: unsafe fn(*mut ZoneStatsTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneStatsTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<ZoneStatsTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneStatsTest_Empty_Test_vtable {
            destroy: ZoneStatsTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                ZoneStatsTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneStatsTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ZoneStatsTest_Empty_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ZoneStatsTest::ExpectForPool(this as *mut ZoneStatsTest, 0, 0, 0);
        {
            rt::local!(stats, ZoneStats_StatsScope);
            ZoneStats_StatsScope::ctor(stats, ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest));
            let _stats = rt::guard(stats);
            ZoneStatsTest::Expect(this as *mut ZoneStatsTest, stats, 0, 0, 0);
        }
        ZoneStatsTest::ExpectForPool(this as *mut ZoneStatsTest, 0, 0, 0);
        {
            let mut scope = ZoneStats_Scope::new(
                ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                c"TestBody".as_ptr(),
                false,
            );
            let _scope = rt::guard(&raw mut scope);
            ZoneStats_Scope::zone(&raw mut scope);
        }
        ZoneStatsTest::ExpectForPool(this as *mut ZoneStatsTest, 0, 0, 0);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneStatsTest::ctor(this as *mut ZoneStatsTest);
        *(this as *mut *const rt::Table) = &raw const ZoneStatsTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneStatsTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneStatsTest_Empty_Test_test_info_() {
    *ZoneStatsTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3bfc_73bfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneStatsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_ZoneStatsTest(),
            SuiteApiResolver::<ZoneStatsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<ZoneStatsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                46,
            ),
            __Cr_unique_ptr_3bfc_73bfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneStatsTest_Empty_Test>>(TestFactoryImpl::<
                    ZoneStatsTest_Empty_Test,
                >::internal_new_73c8b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneStatsTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStatsTest::dtor(this as *mut ZoneStatsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_MultipleZonesWithDeletion_Test {
    pub base: ZoneStatsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_MultipleZonesWithDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneStatsTest_MultipleZonesWithDeletion_Test),
    pub delete: unsafe fn(*mut ZoneStatsTest_MultipleZonesWithDeletion_Test),
    pub SetUp: unsafe fn(*mut ZoneStatsTest_MultipleZonesWithDeletion_Test),
    pub TearDown: unsafe fn(*mut ZoneStatsTest_MultipleZonesWithDeletion_Test),
    pub TestBody: unsafe fn(*mut ZoneStatsTest_MultipleZonesWithDeletion_Test),
    pub Setup: unsafe fn(*mut ZoneStatsTest_MultipleZonesWithDeletion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneStatsTest_MultipleZonesWithDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneStatsTest_MultipleZonesWithDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneStatsTest_MultipleZonesWithDeletion_Test_vtable {
        destroy: ZoneStatsTest_MultipleZonesWithDeletion_Test::dtor,
        delete: |p0| unsafe {
            ZoneStatsTest_MultipleZonesWithDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneStatsTest_MultipleZonesWithDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ZoneStatsTest_MultipleZonesWithDeletion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(scopes, [*mut ZoneStats_Scope; ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize]);
        // Initialize.
        let mut before_stats: usize = 0;
        for i in 0..ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize {
            *(scopes as *mut *mut ZoneStats_Scope).add(i) = rt::new_at(
                rt::operator_new(size_of::<ZoneStats_Scope>()) as *mut ZoneStats_Scope,
                ZoneStats_Scope::new(
                    ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                    c"TestBody".as_ptr(),
                    false,
                ),
            );
            before_stats = before_stats.wrapping_add(ZoneStatsTest::Allocate(
                this as *mut ZoneStatsTest,
                ZoneStats_Scope::zone(*(scopes as *mut *mut ZoneStats_Scope).add(i)),
            )); // Add some stuff.
        }
        ZoneStatsTest::ExpectForPool(this as *mut ZoneStatsTest, before_stats, before_stats, before_stats);
        rt::local!(stats, ZoneStats_StatsScope);
        ZoneStats_StatsScope::ctor(stats, ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest));
        let _stats = rt::guard(stats);
        let mut before_deletion: usize = 0;
        for i in 0..ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize {
            before_deletion = before_deletion.wrapping_add(ZoneStatsTest::Allocate(
                this as *mut ZoneStatsTest,
                ZoneStats_Scope::zone(*(scopes as *mut *mut ZoneStats_Scope).add(i)),
            )); // Add some stuff.
        }
        ZoneStatsTest::Expect(this as *mut ZoneStatsTest, stats, before_deletion, before_deletion, before_deletion);
        ZoneStatsTest::ExpectForPool(
            this as *mut ZoneStatsTest,
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
        );
        // Delete the scopes and create new ones.
        for i in 0..ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize {
            let p_2 = *(scopes as *mut *mut ZoneStats_Scope).add(i);
            if !p_2.is_null() {
                ZoneStats_Scope::dtor(p_2);
                rt::operator_delete(p_2 as *mut rt::c_void);
            }
            *(scopes as *mut *mut ZoneStats_Scope).add(i) = rt::new_at(
                rt::operator_new(size_of::<ZoneStats_Scope>()) as *mut ZoneStats_Scope,
                ZoneStats_Scope::new(
                    ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                    c"TestBody".as_ptr(),
                    false,
                ),
            );
        }
        ZoneStatsTest::Expect(this as *mut ZoneStatsTest, stats, 0, before_deletion, before_deletion);
        ZoneStatsTest::ExpectForPool(
            this as *mut ZoneStatsTest,
            0,
            before_stats.wrapping_add(before_deletion),
            before_stats.wrapping_add(before_deletion),
        );
        let mut after_deletion: usize = 0;
        for i in 0..ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize {
            after_deletion = after_deletion.wrapping_add(ZoneStatsTest::Allocate(
                this as *mut ZoneStatsTest,
                ZoneStats_Scope::zone(*(scopes as *mut *mut ZoneStats_Scope).add(i)),
            )); // Add some stuff.
        }
        ZoneStatsTest::Expect(
            this as *mut ZoneStatsTest,
            stats,
            after_deletion,
            after_deletion.max(before_deletion),
            before_deletion.wrapping_add(after_deletion),
        );
        ZoneStatsTest::ExpectForPool(
            this as *mut ZoneStatsTest,
            after_deletion,
            after_deletion.max(before_stats.wrapping_add(before_deletion)),
            before_stats.wrapping_add(before_deletion).wrapping_add(after_deletion),
        );
        // Cleanup.
        for i in 0..ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize {
            let p_4 = *(scopes as *mut *mut ZoneStats_Scope).add(i);
            if !p_4.is_null() {
                ZoneStats_Scope::dtor(p_4);
                rt::operator_delete(p_4 as *mut rt::c_void);
            }
        }
        ZoneStatsTest::Expect(
            this as *mut ZoneStatsTest,
            stats,
            0,
            after_deletion.max(before_deletion),
            before_deletion.wrapping_add(after_deletion),
        );
        ZoneStatsTest::ExpectForPool(
            this as *mut ZoneStatsTest,
            0,
            after_deletion.max(before_stats.wrapping_add(before_deletion)),
            before_stats.wrapping_add(before_deletion).wrapping_add(after_deletion),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneStatsTest::ctor(this as *mut ZoneStatsTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneStatsTest_MultipleZonesWithDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneStatsTest_MultipleZonesWithDeletion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneStatsTest_MultipleZonesWithDeletion_Test_test_info_() {
    *ZoneStatsTest_MultipleZonesWithDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36b8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneStatsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleZonesWithDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            GetTypeId_ZoneStatsTest(),
            SuiteApiResolver::<ZoneStatsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                60,
            ),
            SuiteApiResolver::<ZoneStatsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                60,
            ),
            unique_ptr_36b8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneStatsTest_MultipleZonesWithDeletion_Test>>(
                    TestFactoryImpl::<ZoneStatsTest_MultipleZonesWithDeletion_Test>::internal_new_62564(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneStatsTest_MultipleZonesWithDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStatsTest::dtor(this as *mut ZoneStatsTest); }
}

pub const ZoneStatsTest_MultipleZonesWithDeletion_Test_TestBody_kArraySize: usize = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_SimpleAllocationLoop_Test {
    pub base: ZoneStatsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStatsTest_SimpleAllocationLoop_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneStatsTest_SimpleAllocationLoop_Test),
    pub delete: unsafe fn(*mut ZoneStatsTest_SimpleAllocationLoop_Test),
    pub SetUp: unsafe fn(*mut ZoneStatsTest_SimpleAllocationLoop_Test),
    pub TearDown: unsafe fn(*mut ZoneStatsTest_SimpleAllocationLoop_Test),
    pub TestBody: unsafe fn(*mut ZoneStatsTest_SimpleAllocationLoop_Test),
    pub Setup: unsafe fn(*mut ZoneStatsTest_SimpleAllocationLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneStatsTest_SimpleAllocationLoop_Test_VTABLE: rt::Const<(
    rt::VTable<ZoneStatsTest_SimpleAllocationLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneStatsTest_SimpleAllocationLoop_Test_vtable {
        destroy: ZoneStatsTest_SimpleAllocationLoop_Test::dtor,
        delete: |p0| unsafe {
            ZoneStatsTest_SimpleAllocationLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ZoneStatsTest_SimpleAllocationLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ZoneStatsTest_SimpleAllocationLoop_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let runs: i32 = 20;
        let mut total_allocated: usize = 0;
        let mut max_loop_allocation: usize = 0;
        rt::local!(outer_stats, ZoneStats_StatsScope);
        ZoneStats_StatsScope::ctor(outer_stats, ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest));
        let _outer_stats = rt::guard(outer_stats);
        {
            let mut outer_scope = ZoneStats_Scope::new(
                ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                c"TestBody".as_ptr(),
                false,
            );
            let _outer_scope = rt::guard(&raw mut outer_scope);
            let mut outer_allocated: usize = 0;
            for _ in 0..runs {
                let bytes =
                    ZoneStatsTest::Allocate(this as *mut ZoneStatsTest, ZoneStats_Scope::zone(&raw mut outer_scope));
                outer_allocated = outer_allocated.wrapping_add(bytes);
                total_allocated = total_allocated.wrapping_add(bytes);
                rt::local!(inner_stats, ZoneStats_StatsScope);
                ZoneStats_StatsScope::ctor(inner_stats, ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest));
                let _inner_stats = rt::guard(inner_stats);
                let mut allocated: usize = 0;
                {
                    let mut inner_scope = ZoneStats_Scope::new(
                        ZoneStatsTest::zone_stats(this as *mut ZoneStatsTest),
                        c"TestBody".as_ptr(),
                        false,
                    );
                    let _inner_scope = rt::guard(&raw mut inner_scope);
                    for _ in 0..20i32 {
                        let bytes = ZoneStatsTest::Allocate(
                            this as *mut ZoneStatsTest,
                            ZoneStats_Scope::zone(&raw mut inner_scope),
                        );
                        allocated = allocated.wrapping_add(bytes);
                        total_allocated = total_allocated.wrapping_add(bytes);
                        max_loop_allocation = max_loop_allocation.max(outer_allocated.wrapping_add(allocated));
                        ZoneStatsTest::Expect(this as *mut ZoneStatsTest, inner_stats, allocated, allocated, allocated);
                        ZoneStatsTest::Expect(
                            this as *mut ZoneStatsTest,
                            outer_stats,
                            outer_allocated.wrapping_add(allocated),
                            max_loop_allocation,
                            total_allocated,
                        );
                        ZoneStatsTest::ExpectForPool(
                            this as *mut ZoneStatsTest,
                            outer_allocated.wrapping_add(allocated),
                            max_loop_allocation,
                            total_allocated,
                        );
                    }
                }
                ZoneStatsTest::Expect(this as *mut ZoneStatsTest, inner_stats, 0, allocated, allocated);
                ZoneStatsTest::Expect(
                    this as *mut ZoneStatsTest,
                    outer_stats,
                    outer_allocated,
                    max_loop_allocation,
                    total_allocated,
                );
                ZoneStatsTest::ExpectForPool(
                    this as *mut ZoneStatsTest,
                    outer_allocated,
                    max_loop_allocation,
                    total_allocated,
                );
            }
        }
        ZoneStatsTest::Expect(this as *mut ZoneStatsTest, outer_stats, 0, max_loop_allocation, total_allocated);
        ZoneStatsTest::ExpectForPool(this as *mut ZoneStatsTest, 0, max_loop_allocation, total_allocated);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneStatsTest::ctor(this as *mut ZoneStatsTest);
        *(this as *mut *const rt::Table) =
            &raw const ZoneStatsTest_SimpleAllocationLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneStatsTest_SimpleAllocationLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneStatsTest_SimpleAllocationLoop_Test_test_info_() {
    *ZoneStatsTest_SimpleAllocationLoop_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ab83);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneStatsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleAllocationLoop".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        117,
                    );
                    t_2.live()
                },
                GetTypeId_ZoneStatsTest(),
                SuiteApiResolver::<ZoneStatsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                    117,
                ),
                SuiteApiResolver::<ZoneStatsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/zone-stats-unittest.cc".as_ptr(),
                    117,
                ),
                unique_ptr_ab83::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneStatsTest_SimpleAllocationLoop_Test>>(
                        TestFactoryImpl::<ZoneStatsTest_SimpleAllocationLoop_Test>::internal_new_0ecf2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ZoneStatsTest_SimpleAllocationLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStatsTest::dtor(this as *mut ZoneStatsTest); }
}
