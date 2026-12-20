// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/live-range-unittest.cc

use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrDoubleEndedSplitVectorTestAppendCheapTest,
    UniquePtrDoubleEndedSplitVectorTestAppendGeneralCaseTest, UniquePtrDoubleEndedSplitVectorTestInsertFrontTest,
    UniquePtrDoubleEndedSplitVectorTestInsertTest, UniquePtrDoubleEndedSplitVectorTestPopFrontTest,
    UniquePtrDoubleEndedSplitVectorTestPushFrontTest, UniquePtrDoubleEndedSplitVectorTestSplitAtBeginTest,
    UniquePtrDoubleEndedSplitVectorTestSplitAtEndTest, UniquePtrDoubleEndedSplitVectorTestSplitAtMiddleTest,
    UniquePtrLiveRangeUnitTestDISABLEDInvalidSplitEndTest, UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPostEndTest,
    UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPreStartTest, UniquePtrLiveRangeUnitTestInvalidConstructionTest,
    UniquePtrLiveRangeUnitTestSplitInvalidStartTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest,
    UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest,
    UniquePtrLiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest,
    UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest,
    UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsTest, allocator, make_unique,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorI32, __tree_node_2, ne_tree_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::VectorI32PairAllocatorI32;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_13, v8_fatal};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::register_allocator::{
    DoubleEndedSplitVector, GrowthDirection, LifetimePosition, LiveRange, TopLevelLiveRange, UseInterval, UsePosition,
    UsePositionHintType,
};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_double_ended_split_vector_test, get_type_id_live_range_unit_test,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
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
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

/// Utility offering shorthand syntax for building up a range by providing its ID
/// and pairs (start, end) specifying intervals. Circumvents current incomplete
/// support for C++ features such as instantiation lists, on OS X and Android.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRangeBuilder {
    pub id: i32,
    pub pairs: VectorI32PairAllocatorI32,
    pub uses: SetI32Allocator,
    pub zone: *mut Zone,
}

impl TestRangeBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetI32Allocator::destroy_2(&raw mut (*this).uses);
        VectorI32PairAllocatorI32::destroy(&raw mut (*this).pairs);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).id = -1;
        (*this).pairs = VectorI32PairAllocatorI32::new();
        SetI32Allocator::construct(&raw mut (*this).uses);
        (*this).zone = zone;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, start: i32, end: i32) -> *mut Self {
        VectorI32PairAllocatorI32::push_back_move_move(&raw mut (*this).pairs, pair::<i32, i32>::with_u1(start, end));
        this
    }

    #[inline]
    pub unsafe fn add_use(this: *mut Self, pos: i32) -> *mut Self {
        SetI32Allocator::insert_4(&raw mut (*this).uses, &raw const pos);
        this
    }

    #[inline]
    pub unsafe fn build_with_start(this: *mut Self, start: i32, end: i32) -> *mut TopLevelLiveRange {
        Self::build(Self::add(this, start, end))
    }

    #[inline]
    pub unsafe fn build(this: *mut Self) -> *mut TopLevelLiveRange {
        let range =
            Zone::make_top_level_live_range((*this).zone, (*this).id, MachineRepresentation::Tagged, (*this).zone);
        // Traverse the provided interval specifications backwards, because that is
        // what LiveRange expects.
        let mut i = (VectorI32PairAllocatorI32::size(&raw const (*this).pairs) as i32).wrapping_sub(1);
        while i >= 0 {
            let pair = *VectorI32PairAllocatorI32::index(&raw mut (*this).pairs, i as usize);
            let start = LifetimePosition::from_int(pair.first);
            let end = LifetimePosition::from_int(pair.second);
            check!(start.lt(end), c"start < end");
            TopLevelLiveRange::add_use_interval(range, start, end, (*this).zone);
            i -= 1;
        }
        let mut begin = SetI32Allocator::begin_2(&raw mut (*this).uses);
        let end = SetI32Allocator::end_2(&raw mut (*this).uses);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            let pos = *TreeConstIteratorI32::deref::<i32>(&raw const begin);
            let use_position = Zone::make_use_position(
                (*this).zone,
                LifetimePosition::from_int(pos),
                std::ptr::null_mut::<InstructionOperand>(),
                std::ptr::null_mut::<rt::c_void>(),
                UsePositionHintType::None,
            );
            TopLevelLiveRange::add_use_position(range, use_position, (*this).zone);
            TreeConstIteratorI32::inc(&raw mut begin);
        }
        VectorI32PairAllocatorI32::clear(&raw mut (*this).pairs);
        range
    }
}

impl rt::Destroy for TestRangeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestRangeBuilder) { TestRangeBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl LiveRangeUnitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const LIVE_RANGE_UNIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    /// Split helper, to avoid int->LifetimePosition conversion nuisance.
    #[inline]
    pub unsafe fn split(this: *mut Self, range: *mut LiveRange, pos: i32) -> *mut LiveRange {
        LiveRange::split_at(
            range,
            LifetimePosition::from_int(pos),
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        )
    }

    /// Ranges first and second match structurally.
    #[inline]
    pub unsafe fn ranges_match(this: *mut Self, first: *const LiveRange, second: *const LiveRange) -> bool {
        if LiveRange::start(first).ne(LiveRange::start(second)) || LiveRange::end(first).ne(LiveRange::end(second)) {
            return false;
        }
        let mut i1 = DoubleEndedSplitVector::<UseInterval>::begin_const(LiveRange::intervals(first));
        let mut i2 = DoubleEndedSplitVector::<UseInterval>::begin_const(LiveRange::intervals(second));
        while i1 != DoubleEndedSplitVector::<UseInterval>::end_const(LiveRange::intervals(first))
            && i2 != DoubleEndedSplitVector::<UseInterval>::end_const(LiveRange::intervals(second))
        {
            if UseInterval::ne(i1, i2) {
                return false;
            }
            i1 = i1.add(1);
            i2 = i2.add(1);
        }
        if i1 != DoubleEndedSplitVector::<UseInterval>::end_const(LiveRange::intervals(first))
            || i2 != DoubleEndedSplitVector::<UseInterval>::end_const(LiveRange::intervals(second))
        {
            return false;
        }
        let mut p1 = LiveRange::positions(first).begin() as *const *mut UsePosition;
        let mut p2 = LiveRange::positions(second).begin() as *const *mut UsePosition;
        while p1 != LiveRange::positions(first).end() as *const *mut UsePosition
            && p2 != LiveRange::positions(second).end() as *const *mut UsePosition
        {
            if UsePosition::pos(*p1).ne(UsePosition::pos(*p2)) {
                return false;
            }
            p1 = p1.add(1);
            p2 = p2.add(1);
        }
        if p1 != LiveRange::positions(first).end() as *const *mut UsePosition
            || p2 != LiveRange::positions(second).end() as *const *mut UsePosition
        {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTest),
    pub setup: unsafe fn(*mut LiveRangeUnitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_VTABLE: rt::Const<(rt::VTable<LiveRangeUnitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LiveRangeUnitTestVtable {
            destroy: LiveRangeUnitTest::destroy,
            delete: |p0| unsafe {
                LiveRangeUnitTest::destroy(p0);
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
pub struct LiveRangeUnitTestInvalidConstructionTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestInvalidConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Build a range manually, because the builder guards against empty cases.
        let range = Zone::make_top_level_live_range(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            MachineRepresentation::Tagged,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        TopLevelLiveRange::add_use_interval(
            range,
            LifetimePosition::from_int(0),
            LifetimePosition::from_int(0),
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestInvalidConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                120,
            ),
            UniquePtrLiveRangeUnitTestInvalidConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestInvalidConstructionTest>>(TestFactoryImplVtable::<LiveRangeUnitTestInvalidConstructionTest>::new_live_range_unit_test_invalid_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestInvalidConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_INVALID_CONSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestInvalidConstructionTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestInvalidConstructionTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestInvalidConstructionTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestInvalidConstructionTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestInvalidConstructionTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestInvalidConstructionTest),
    pub setup: unsafe fn(*mut LiveRangeUnitTestInvalidConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_INVALID_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestInvalidConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestInvalidConstructionTestVtable {
        destroy: LiveRangeUnitTestInvalidConstructionTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestInvalidConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestInvalidConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitInvalidStartTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitInvalidStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 1)
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Split(range, 0)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        132,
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
                                LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 0);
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        132,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_invalid_start_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitInvalidStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitInvalidStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrLiveRangeUnitTestSplitInvalidStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitInvalidStartTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitInvalidStartTest>::new_live_range_unit_test_split_invalid_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitInvalidStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitInvalidStartTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitInvalidStartTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitInvalidStartTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitInvalidStartTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitInvalidStartTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitInvalidStartTest),
    pub setup: unsafe fn(*mut LiveRangeUnitTestSplitInvalidStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitInvalidStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitInvalidStartTestVtable {
        destroy: LiveRangeUnitTestSplitInvalidStartTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitInvalidStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitInvalidStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestDISABLEDInvalidSplitEndTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestDISABLEDInvalidSplitEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 1)
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Split(range, 1)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        137,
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
                                LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        137,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_disabled_invalid_split_end_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestDISABLEDInvalidSplitEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DISABLED_InvalidSplitEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrLiveRangeUnitTestDISABLEDInvalidSplitEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestDISABLEDInvalidSplitEndTest>>(TestFactoryImplVtable::<LiveRangeUnitTestDISABLEDInvalidSplitEndTest>::new_live_range_unit_test_disabled_invalid_split_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestDISABLEDInvalidSplitEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestDISABLEDInvalidSplitEndTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestDISABLEDInvalidSplitEndTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestDISABLEDInvalidSplitEndTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestDISABLEDInvalidSplitEndTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestDISABLEDInvalidSplitEndTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestDISABLEDInvalidSplitEndTest),
    pub setup: unsafe fn(*mut LiveRangeUnitTestDISABLEDInvalidSplitEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestDISABLEDInvalidSplitEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestDISABLEDInvalidSplitEndTestVtable {
        destroy: LiveRangeUnitTestDISABLEDInvalidSplitEndTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestDISABLEDInvalidSplitEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestDISABLEDInvalidSplitEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 1, 2)
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Split(range, 0)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        142,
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
                                LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 0);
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        142,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_disabled_split_invalid_pre_start_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPreStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DISABLED_SplitInvalidPreStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPreStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest>>(TestFactoryImplVtable::<LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest>::new_live_range_unit_test_disabled_split_invalid_pre_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestDISABLEDSplitInvalidPreStartTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest),
    pub setup: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestDISABLEDSplitInvalidPreStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestDISABLEDSplitInvalidPreStartTestVtable {
        destroy: LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 1)
        };
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Split(range, 2)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        147,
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
                                LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 2);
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        147,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_disabled_split_invalid_post_end_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPostEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DISABLED_SplitInvalidPostEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPostEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest>>(TestFactoryImplVtable::<LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest>::new_live_range_unit_test_disabled_split_invalid_post_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestDISABLEDSplitInvalidPostEndTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest),
    pub setup: unsafe fn(*mut LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestDISABLEDSplitInvalidPostEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestDISABLEDSplitInvalidPostEndTestVtable {
        destroy: LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 2)
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 1) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 1, 2) as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_single_interval_no_use_positions_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitSingleIntervalNoUsePositions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrLiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest>::new_live_range_unit_test_split_single_interval_no_use_positions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTestVtable {
        destroy: LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 2) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 4, 6) as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_no_use_positions_between_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalNoUsePositionsBetween".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest>::new_live_range_unit_test_split_many_interval_no_use_positions_between_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest),
    pub setup: unsafe fn(
        *mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 0, 1) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 1, 2), 4, 6))
                as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_no_use_positions_front_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalNoUsePositionsFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest>,
                >(TestFactoryImplVtable::<
                    LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest,
                >::new_live_range_unit_test_split_many_interval_no_use_positions_front_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 5);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 5))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 5, 6) as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        203,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_no_use_positions_after_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalNoUsePositionsAfter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest>,
                >(TestFactoryImplVtable::<
                    LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest,
                >::new_live_range_unit_test_split_many_interval_no_use_positions_after_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitSingleIntervalUsePositionsTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 3), 0),
                2,
            ))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 1), 0))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 1, 3), 2))
                as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_single_interval_use_positions_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitSingleIntervalUsePositions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                207,
            ),
            UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitSingleIntervalUsePositionsTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitSingleIntervalUsePositionsTest>::new_live_range_unit_test_split_single_interval_use_positions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitSingleIntervalUsePositionsTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitSingleIntervalUsePositionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitSingleIntervalUsePositionsTestVtable {
        destroy: LiveRangeUnitTestSplitSingleIntervalUsePositionsTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitSingleIntervalUsePositionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitSingleIntervalUsePositionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 3), 0),
                2,
            ))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 2), 0),
                2,
            )) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 2, 3) as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_single_interval_use_positions_at_pos_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitSingleIntervalUsePositionsAtPos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest>,
                >(TestFactoryImplVtable::<
                    LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest,
                >::new_live_range_unit_test_split_single_interval_use_positions_at_pos_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTestVtable {
        destroy: LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6), 1),
                5,
            ))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 2), 1))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 4, 6), 5))
                as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_between_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalUsePositionsBetween".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest>,
                >(TestFactoryImplVtable::<
                    LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest,
                >::new_live_range_unit_test_split_many_interval_use_positions_between_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6), 1),
                4,
            ))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 2), 1))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 4, 6), 4))
                as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        269,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_at_interval_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalUsePositionsAtInterval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest>::new_live_range_unit_test_split_many_interval_use_positions_at_interval_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest),
    pub setup: unsafe fn(
        *mut LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6), 1),
                5,
            ))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(TestRangeBuilder::add(t.live(), 0, 1), 1))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 1, 2), 4, 6),
                5,
            )) as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        285,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_front_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalUsePositionsFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    272,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                272,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest>::new_live_range_unit_test_split_many_interval_use_positions_front_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest {
    pub base: LiveRangeUnitTest,
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 6), 1),
                5,
            ))
        };
        let child = LiveRangeUnitTest::split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 5);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        293,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut LiveRange, *mut LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        294,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build(TestRangeBuilder::add_use(
                TestRangeBuilder::add_use(TestRangeBuilder::add(TestRangeBuilder::add(t.live(), 0, 2), 4, 5), 1),
                5,
            )) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t, TestRangeBuilder);
            TestRangeBuilder::construct(
                t.p(),
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            TestRangeBuilder::build_with_start(t.live(), 5, 6) as *mut LiveRange
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_top,
                        range as *const LiveRange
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(LiveRangeUnitTest::ranges_match(
                        this as *mut LiveRangeUnitTest,
                        expected_bottom,
                        child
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
                            __data: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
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
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_after_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitManyIntervalUsePositionsAfter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    288,
                );
                t_2.live()
            },
            get_type_id_live_range_unit_test(),
            SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                288,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                288,
            ),
            UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest>>(TestFactoryImplVtable::<LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest>::new_live_range_unit_test_split_many_interval_use_positions_after_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LiveRangeUnitTest::construct(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveRangeUnitTest::destroy(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTestVtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest),
    pub set_up: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest),
    pub tear_down: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest),
    pub test_body: unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest),
    pub setup:
        unsafe fn(*mut LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTestVtable {
        destroy: LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest::destroy,
        delete: |p0| unsafe {
            LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl DoubleEndedSplitVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_VTABLE: rt::Const<(rt::VTable<DoubleEndedSplitVectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleEndedSplitVectorTestVtable {
            destroy: DoubleEndedSplitVectorTest::destroy,
            delete: |p0| unsafe {
                DoubleEndedSplitVectorTest::destroy(p0);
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
pub struct DoubleEndedSplitVectorTestPushFrontTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestPushFrontTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &0,
        );
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec.front()".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::front(&raw mut vec),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec.back()".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::back(&raw mut vec),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Subsequent `push_front` should grow the backing allocation super-linearly.
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &2,
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(DoubleEndedSplitVector::<i32>::capacity(&raw const vec), 4);
        rt::check!(_cmp, v8_fatal, c"vec.capacity() == 4");
        // As long as there is remaining capacity, `push_front` should not copy or
        // reallocate.
        let address_of_0 = DoubleEndedSplitVector::<i32>::back(&raw mut vec);
        check_eq!(*address_of_0, 0, c"*address_of_0 == 0");
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &3,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, *mut i32>(
                &raw mut gtest_ar,
                c"address_of_0".as_ptr(),
                c"&vec.back()".as_ptr(),
                &raw const address_of_0,
                &DoubleEndedSplitVector::<i32>::back(&raw mut vec),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_push_front_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestPushFrontTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PushFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                305,
            ),
            UniquePtrDoubleEndedSplitVectorTestPushFrontTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestPushFrontTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestPushFrontTest>::new_double_ended_split_vector_test_push_front_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestPushFrontTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestPushFrontTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestPushFrontTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestPushFrontTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestPushFrontTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestPushFrontTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestPushFrontTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestPushFrontTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestPushFrontTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestPushFrontTestVtable {
        destroy: DoubleEndedSplitVectorTestPushFrontTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestPushFrontTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestPushFrontTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestPopFrontTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestPopFrontTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &0,
        );
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &1,
        );
        DoubleEndedSplitVector::<i32>::pop_front(&raw mut vec);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"1u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec.front()".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::front(&raw mut vec),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_pop_front_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestPopFrontTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PopFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    325,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                325,
            ),
            UniquePtrDoubleEndedSplitVectorTestPopFrontTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestPopFrontTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestPopFrontTest>::new_double_ended_split_vector_test_pop_front_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestPopFrontTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestPopFrontTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestPopFrontTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestPopFrontTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestPopFrontTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestPopFrontTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestPopFrontTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestPopFrontTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestPopFrontTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestPopFrontTestVtable {
        destroy: DoubleEndedSplitVectorTestPopFrontTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestPopFrontTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestPopFrontTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestInsertTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestInsertTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        // Inserts with `direction = FrontOrBack` should not reallocate when
        // there is space at either the front or back.
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>(DoubleEndedSplitVector::<i32>::capacity(&raw const vec), 4);
        rt::check!(_cmp, v8_fatal, c"vec.capacity() == 4");
        let memory_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &3,
        );
        let used_memory = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ))
        .wrapping_sub(memory_before);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"used_memory".as_ptr(),
                c"0u".as_ptr(),
                &raw const used_memory,
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_insert_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestInsertTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Insert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    335,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                335,
            ),
            UniquePtrDoubleEndedSplitVectorTestInsertTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestInsertTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestInsertTest>::new_double_ended_split_vector_test_insert_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestInsertTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestInsertTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestInsertTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestInsertTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestInsertTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestInsertTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestInsertTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestInsertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestInsertTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestInsertTestVtable {
        destroy: DoubleEndedSplitVectorTestInsertTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestInsertTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestInsertTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestInsertFrontTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestInsertFrontTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        // Inserts with `direction = Front` should only copy elements to the left
        // of the insert position, if there is space at the front.
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::Front as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::Front as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::Front as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &2,
        );
        let address_of_0 = DoubleEndedSplitVector::<i32>::back(&raw mut vec);
        check_eq!(*address_of_0, 0, c"*address_of_0 == 0");
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::Front as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &3,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, *mut i32>(
                &raw mut gtest_ar,
                c"address_of_0".as_ptr(),
                c"&vec.back()".as_ptr(),
                &raw const address_of_0,
                &DoubleEndedSplitVector::<i32>::back(&raw mut vec),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_insert_front_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestInsertFrontTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                351,
            ),
            UniquePtrDoubleEndedSplitVectorTestInsertFrontTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestInsertFrontTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestInsertFrontTest>::new_double_ended_split_vector_test_insert_front_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestInsertFrontTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestInsertFrontTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestInsertFrontTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestInsertFrontTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestInsertFrontTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestInsertFrontTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestInsertFrontTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestInsertFrontTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestInsertFrontTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestInsertFrontTestVtable {
        destroy: DoubleEndedSplitVectorTestInsertFrontTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestInsertFrontTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestInsertFrontTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestSplitAtBeginTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestSplitAtBeginTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let all_split_begin =
            DoubleEndedSplitVector::<i32>::split_at(&raw mut vec, DoubleEndedSplitVector::<i32>::begin(&raw mut vec));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"all_split_begin.size()".as_ptr(),
                c"3u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const all_split_begin),
                &3,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"0u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_split_at_begin_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestSplitAtBeginTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitAtBegin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                366,
            ),
            UniquePtrDoubleEndedSplitVectorTestSplitAtBeginTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestSplitAtBeginTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestSplitAtBeginTest>::new_double_ended_split_vector_test_split_at_begin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestSplitAtBeginTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestSplitAtBeginTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtBeginTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtBeginTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtBeginTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtBeginTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtBeginTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtBeginTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestSplitAtBeginTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestSplitAtBeginTestVtable {
        destroy: DoubleEndedSplitVectorTestSplitAtBeginTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestSplitAtBeginTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestSplitAtBeginTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestSplitAtEndTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestSplitAtEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let empty_split_end =
            DoubleEndedSplitVector::<i32>::split_at(&raw mut vec, DoubleEndedSplitVector::<i32>::end(&raw mut vec));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"empty_split_end.size()".as_ptr(),
                c"0u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const empty_split_end),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &3,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_split_at_end_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestSplitAtEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitAtEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrDoubleEndedSplitVectorTestSplitAtEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestSplitAtEndTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestSplitAtEndTest>::new_double_ended_split_vector_test_split_at_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestSplitAtEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestSplitAtEndTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtEndTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtEndTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtEndTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtEndTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtEndTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestSplitAtEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestSplitAtEndTestVtable {
        destroy: DoubleEndedSplitVectorTestSplitAtEndTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestSplitAtEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestSplitAtEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestSplitAtMiddleTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestSplitAtMiddleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let mut split_off = DoubleEndedSplitVector::<i32>::split_at(
            &raw mut vec,
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec).add(1),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"split_off.size()".as_ptr(),
                c"2u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const split_off),
                &2,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"split_off[0]".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut split_off, 0),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"split_off[1]".as_ptr(),
                c"2".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut split_off, 1),
                &2,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"1u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[0]".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 0),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_split_at_middle_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestSplitAtMiddleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitAtMiddle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    390,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                390,
            ),
            UniquePtrDoubleEndedSplitVectorTestSplitAtMiddleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestSplitAtMiddleTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestSplitAtMiddleTest>::new_double_ended_split_vector_test_split_at_middle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestSplitAtMiddleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestSplitAtMiddleTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtMiddleTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtMiddleTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtMiddleTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtMiddleTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtMiddleTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestSplitAtMiddleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestSplitAtMiddleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestSplitAtMiddleTestVtable {
        destroy: DoubleEndedSplitVectorTestSplitAtMiddleTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestSplitAtMiddleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestSplitAtMiddleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestAppendCheapTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestAppendCheapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let split_off = DoubleEndedSplitVector::<i32>::split_at(
            &raw mut vec,
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec).add(1),
        );
        // `Append`s of just split vectors should not allocate.
        let memory_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        DoubleEndedSplitVector::<i32>::append(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            split_off,
        );
        let used_memory = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ))
        .wrapping_sub(memory_before);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"used_memory".as_ptr(),
                c"0u".as_ptr(),
                &raw const used_memory,
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[0]".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 0),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        420,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[1]".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 1),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        421,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[2]".as_ptr(),
                c"2".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 2),
                &2,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        422,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_append_cheap_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestAppendCheapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AppendCheap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    405,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                405,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                405,
            ),
            UniquePtrDoubleEndedSplitVectorTestAppendCheapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestAppendCheapTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestAppendCheapTest>::new_double_ended_split_vector_test_append_cheap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestAppendCheapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestAppendCheapTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestAppendCheapTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestAppendCheapTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestAppendCheapTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestAppendCheapTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestAppendCheapTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestAppendCheapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestAppendCheapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestAppendCheapTestVtable {
        destroy: DoubleEndedSplitVectorTestAppendCheapTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestAppendCheapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestAppendCheapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestAppendGeneralCaseTest {
    pub base: DoubleEndedSplitVectorTest,
}

impl DoubleEndedSplitVectorTestAppendGeneralCaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        let mut other = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
            &raw mut other,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut other),
            &2,
        );
        // May allocate.
        DoubleEndedSplitVector::<i32>::append(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            other,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[0]".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 0),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[1]".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 1),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"vec[2]".as_ptr(),
                c"2".as_ptr(),
                DoubleEndedSplitVector::<i32>::index(&raw mut vec, 2),
                &2,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_append_general_case_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleEndedSplitVectorTestAppendGeneralCaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AppendGeneralCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    425,
                );
                t_2.live()
            },
            get_type_id_double_ended_split_vector_test(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                425,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                425,
            ),
            UniquePtrDoubleEndedSplitVectorTestAppendGeneralCaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleEndedSplitVectorTestAppendGeneralCaseTest>>(TestFactoryImplVtable::<DoubleEndedSplitVectorTestAppendGeneralCaseTest>::new_double_ended_split_vector_test_append_general_case_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTestAppendGeneralCaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoubleEndedSplitVectorTest::construct(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DoubleEndedSplitVectorTest::destroy(this as *mut DoubleEndedSplitVectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTestAppendGeneralCaseTestVtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTestAppendGeneralCaseTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTestAppendGeneralCaseTest),
    pub set_up: unsafe fn(*mut DoubleEndedSplitVectorTestAppendGeneralCaseTest),
    pub tear_down: unsafe fn(*mut DoubleEndedSplitVectorTestAppendGeneralCaseTest),
    pub test_body: unsafe fn(*mut DoubleEndedSplitVectorTestAppendGeneralCaseTest),
    pub setup: unsafe fn(*mut DoubleEndedSplitVectorTestAppendGeneralCaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTestAppendGeneralCaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTestAppendGeneralCaseTestVtable {
        destroy: DoubleEndedSplitVectorTestAppendGeneralCaseTest::destroy,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTestAppendGeneralCaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleEndedSplitVectorTestAppendGeneralCaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
