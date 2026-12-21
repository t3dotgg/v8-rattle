// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/live-range-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrDoubleEndedSplitVectorTestAppendCheapTest, UniquePtrDoubleEndedSplitVectorTestAppendGeneralCaseTest,
    UniquePtrDoubleEndedSplitVectorTestInsertFrontTest, UniquePtrDoubleEndedSplitVectorTestInsertTest,
    UniquePtrDoubleEndedSplitVectorTestPopFrontTest, UniquePtrDoubleEndedSplitVectorTestPushFrontTest,
    UniquePtrDoubleEndedSplitVectorTestSplitAtBeginTest, UniquePtrDoubleEndedSplitVectorTestSplitAtEndTest,
    UniquePtrDoubleEndedSplitVectorTestSplitAtMiddleTest, UniquePtrLiveRangeUnitTestDISABLEDInvalidSplitEndTest,
    UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPostEndTest,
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
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::pair;
use crate::lib::vector::VectorI32PairI32;
use crate::src::base::logging::{check, check_eq, check_eq_3};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::register_allocator::{
    DoubleEndedSplitVector, GrowthDirection, LifetimePosition, LiveRange, TopLevelLiveRange, UsePositionHintType,
};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_double_ended_split_vector_test, get_type_id_live_range_unit_test,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
    expect_ne_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::assert_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Utility offering shorthand syntax for building up a range by providing its ID
/// and pairs (start, end) specifying intervals. Circumvents current incomplete
/// support for C++ features such as instantiation lists, on OS X and Android.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRangeBuilder {
    pub id: i32,
    pub pairs: VectorI32PairI32,
    pub uses: SetI32AllocatorI32,
    pub zone: Ptr<Zone>,
}

impl TestRangeBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.uses.destroy_2();
        self.pairs.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().id = -1;
        self.m().pairs = VectorI32PairI32::new();
        self.uses.construct();
        self.m().zone = zone;
    }

    #[inline]
    pub unsafe fn add(&self, start: i32, end: i32) -> Ptr<Self> {
        self.pairs.push_back_move(pair::with_u1(start, end));
        self.p()
    }

    #[inline]
    pub unsafe fn add_use(&self, pos: i32) -> Ptr<Self> {
        self.uses.insert_copy(pos.p());
        self.p()
    }

    #[inline]
    pub unsafe fn build_with_start(&self, start: i32, end: i32) -> Ptr<TopLevelLiveRange> {
        self.add(start, end).build()
    }

    #[inline]
    pub unsafe fn build(&self) -> Ptr<TopLevelLiveRange> {
        let range = self.zone.make_top_level_live_range(self.id, MachineRepresentation::Tagged, self.zone);
        // Traverse the provided interval specifications backwards, because that is
        // what LiveRange expects.
        let mut i = (self.pairs.size() as i32).wrapping_sub(1);
        while i >= 0 {
            let pair = *self.pairs.index_mut(i as usize);
            let start = LifetimePosition::from_int(pair.first);
            let end = LifetimePosition::from_int(pair.second);
            check!(start.lt(end), c"start < end");
            range.add_use_interval(start, end, self.zone);
            i -= 1;
        }
        let begin = self.uses.begin_mut_2();
        let end = self.uses.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            let pos = *begin.deref();
            let use_position = self.zone.make_use_position(
                LifetimePosition::from_int(pos),
                Ptr::null(),
                Ptr::null(),
                UsePositionHintType::None,
            );
            range.add_use_position(use_position, self.zone);
            begin.inc();
        }
        self.pairs.clear();
        range
    }
}

impl rt::Destroy for TestRangeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestRangeBuilder) { TestRangeBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest {
    pub base: TestWithZone,
}

rt::derives!(LiveRangeUnitTest, base: TestWithZone);

impl LiveRangeUnitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    /// Split helper, to avoid int->LifetimePosition conversion nuisance.
    #[inline]
    pub unsafe fn split(&self, range: Ptr<LiveRange>, pos: i32) -> Ptr<LiveRange> {
        range.split_at(LifetimePosition::from_int(pos), self.zone())
    }

    /// Ranges first and second match structurally.
    #[inline]
    pub unsafe fn ranges_match(&self, first: Ptr<LiveRange>, second: Ptr<LiveRange>) -> bool {
        if first.start().ne(second.start()) || first.end().ne(second.end()) {
            return false;
        }
        let mut i1 = first.intervals().begin();
        let mut i2 = second.intervals().begin();
        while i1 != first.intervals().end() && i2 != second.intervals().end() {
            if (*i1).ne(i2) {
                return false;
            }
            i1 = i1.add(1);
            i2 = i2.add(1);
        }
        if i1 != first.intervals().end() || i2 != second.intervals().end() {
            return false;
        }
        let mut p1 = first.positions().begin();
        let mut p2 = second.positions().begin();
        while p1 != first.positions().end() && p2 != second.positions().end() {
            if (*p1).pos().ne((*p2).pos()) {
                return false;
            }
            p1 = p1.add(1);
            p2 = p2.add(1);
        }
        if p1 != first.positions().end() || p2 != second.positions().end() {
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
        type_info: ptr::null(),
        slots: LiveRangeUnitTestVtable {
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
pub struct LiveRangeUnitTestInvalidConstructionTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestInvalidConstructionTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestInvalidConstructionTest {
    pub unsafe fn test_body(&self) {
        // Build a range manually, because the builder guards against empty cases.
        let range = self.zone().make_top_level_live_range(1, MachineRepresentation::Tagged, self.zone());
        range.add_use_interval(LifetimePosition::from_int(0), LifetimePosition::from_int(0), self.zone());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 120), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestInvalidConstructionTest>(TestFactoryImpl::<LiveRangeUnitTestInvalidConstructionTest>::new_live_range_unit_test_invalid_construction_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestInvalidConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_INVALID_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestInvalidConstructionTestVtable {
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
pub struct LiveRangeUnitTestSplitInvalidStartTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitInvalidStartTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitInvalidStartTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 1)
        };
        assert_death_if_supported!(
            self.split(range.cast(), 0),
            c".*".p(),
            jump,
            c"Split(range, 0)",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            132
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_invalid_start_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitInvalidStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 130), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitInvalidStartTest>(TestFactoryImpl::<LiveRangeUnitTestSplitInvalidStartTest>::new_live_range_unit_test_split_invalid_start_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitInvalidStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_INVALID_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitInvalidStartTestVtable {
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
pub struct LiveRangeUnitTestDISABLEDInvalidSplitEndTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestDISABLEDInvalidSplitEndTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestDISABLEDInvalidSplitEndTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 1)
        };
        assert_death_if_supported!(
            self.split(range.cast(), 1),
            c".*".p(),
            jump,
            c"Split(range, 1)",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            137
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_disabled_invalid_split_end_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"DISABLED_InvalidSplitEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 135), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestDISABLEDInvalidSplitEndTest>(TestFactoryImpl::<LiveRangeUnitTestDISABLEDInvalidSplitEndTest>::new_live_range_unit_test_disabled_invalid_split_end_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestDISABLEDInvalidSplitEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_DISABLED_INVALID_SPLIT_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestDISABLEDInvalidSplitEndTestVtable {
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
pub struct LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(1, 2)
        };
        assert_death_if_supported!(
            self.split(range.cast(), 0),
            c".*".p(),
            jump,
            c"Split(range, 0)",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            142
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_disabled_split_invalid_pre_start_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"DISABLED_SplitInvalidPreStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 140)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 140), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 140), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPreStartTest>(TestFactoryImpl::<LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest>::new_live_range_unit_test_disabled_split_invalid_pre_start_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestDISABLEDSplitInvalidPreStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_PRE_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestDISABLEDSplitInvalidPreStartTestVtable {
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
pub struct LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 1)
        };
        assert_death_if_supported!(
            self.split(range.cast(), 2),
            c".*".p(),
            jump,
            c"Split(range, 2)",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            147
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_disabled_split_invalid_post_end_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"DISABLED_SplitInvalidPostEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 145), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestDISABLEDSplitInvalidPostEndTest>(TestFactoryImpl::<LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest>::new_live_range_unit_test_disabled_split_invalid_post_end_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestDISABLEDSplitInvalidPostEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_DISABLED_SPLIT_INVALID_POST_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestDISABLEDSplitInvalidPostEndTestVtable {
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
pub struct LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 2)
        };
        let child = self.split(range.cast(), 1);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            154
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 155);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 1).cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(1, 2).cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            159
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            160
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_single_interval_no_use_positions_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitSingleIntervalNoUsePositions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 150), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest>(TestFactoryImpl::<LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest>::new_live_range_unit_test_split_single_interval_no_use_positions_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_NO_USE_POSITIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitSingleIntervalNoUsePositionsTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).build()
        };
        let child = self.split(range.cast(), 3);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            168
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 169);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 2).cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(4, 6).cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            173
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            174
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_no_use_positions_between_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalNoUsePositionsBetween".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 163), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest>::new_live_range_unit_test_split_many_interval_no_use_positions_between_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_BETWEEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalNoUsePositionsBetweenTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).build()
        };
        let child = self.split(range.cast(), 1);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            182
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 183);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(0, 1).cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(1, 2)).add(4, 6).build().cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            188
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            189
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_no_use_positions_front_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalNoUsePositionsFront".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 177), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest>::new_live_range_unit_test_split_many_interval_no_use_positions_front_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_FRONT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalNoUsePositionsFrontTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).build()
        };
        let child = self.split(range.cast(), 5);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            197
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 198);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 5).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(5, 6).cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            203
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            204
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_no_use_positions_after_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalNoUsePositionsAfter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 192), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest>::new_live_range_unit_test_split_many_interval_no_use_positions_after_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_NO_USE_POSITIONS_AFTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalNoUsePositionsAfterTestVtable {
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
pub struct LiveRangeUnitTestSplitSingleIntervalUsePositionsTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitSingleIntervalUsePositionsTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 3).add_use(0).add_use(2).build()
        };
        let child = self.split(range.cast(), 1);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            213
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 214);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 1).add_use(0).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(1, 3).add_use(2).build().cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            220
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            221
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_single_interval_use_positions_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitSingleIntervalUsePositions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 207), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsTest>(TestFactoryImpl::<LiveRangeUnitTestSplitSingleIntervalUsePositionsTest>::new_live_range_unit_test_split_single_interval_use_positions_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitSingleIntervalUsePositionsTestVtable {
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
pub struct LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 3).add_use(0).add_use(2).build()
        };
        let child = self.split(range.cast(), 2);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            230
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 231);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 2).add_use(0).add_use(2).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(2, 3).cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            236
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            237
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_single_interval_use_positions_at_pos_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitSingleIntervalUsePositionsAtPos".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 224)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 224), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest>(TestFactoryImpl::<LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest>::new_live_range_unit_test_split_single_interval_use_positions_at_pos_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_SINGLE_INTERVAL_USE_POSITIONS_AT_POS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitSingleIntervalUsePositionsAtPosTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).add_use(1).add_use(5).build()
        };
        let child = self.split(range.cast(), 3);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            245
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 246);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 2).add_use(1).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(4, 6).add_use(5).build().cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            252
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            253
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_between_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalUsePositionsBetween".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 240), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest>::new_live_range_unit_test_split_many_interval_use_positions_between_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_BETWEEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsBetweenTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).add_use(1).add_use(4).build()
        };
        let child = self.split(range.cast(), 4);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            261
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 262);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 2).add_use(1).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(4, 6).add_use(4).build().cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            268
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            269
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_at_interval_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalUsePositionsAtInterval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 256), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest>::new_live_range_unit_test_split_many_interval_use_positions_at_interval_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AT_INTERVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsAtIntervalTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).add_use(1).add_use(5).build()
        };
        let child = self.split(range.cast(), 1);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            277
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 278);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*t).add(0, 1).add_use(1).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(1, 2)).add(4, 6).add_use(5).build().cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            284
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            285
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_front_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalUsePositionsFront".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 272)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 272), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 272), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest>::new_live_range_unit_test_split_many_interval_use_positions_front_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_FRONT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsFrontTestVtable {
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
pub struct LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest {
    pub base: LiveRangeUnitTest,
}

rt::derives!(LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest, base: LiveRangeUnitTest);

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest {
    pub unsafe fn test_body(&self) {
        let range: Ptr<TopLevelLiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 6).add_use(1).add_use(5).build()
        };
        let child = self.split(range.cast(), 5);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut range.next()),
            LiveRange,
            c"range->next()",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            293
        );
        expect_eq_3!(child.p(), Ptr::to(&mut range.next()), 294);
        let expected_top: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            (*(*t).add(0, 2)).add(4, 5).add_use(1).add_use(5).build().cast()
        };
        let expected_bottom: Ptr<LiveRange> = {
            rt::object!(t = TestRangeBuilder::construct(self.zone()));
            t.build_with_start(5, 6).cast()
        };
        expect_true!(
            self.ranges_match(expected_top, range.cast()),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_top, range)",
            299
        );
        expect_true_2!(
            self.ranges_match(expected_bottom, child),
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            c"RangesMatch(expected_bottom, child)",
            300
        );
    }
}

pub static LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_live_range_unit_test_split_many_interval_use_positions_after_test_test_info() {
    *LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiveRangeUnitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitManyIntervalUsePositionsAfter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 288)).0), get_type_id_live_range_unit_test(), SuiteApiResolver::<LiveRangeUnitTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 288), SuiteApiResolver::<LiveRangeUnitTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 288), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest>(TestFactoryImpl::<LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest>::new_live_range_unit_test_split_many_interval_use_positions_after_test())).0).release().cast())
    };
}

impl LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LiveRangeUnitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVE_RANGE_UNIT_TEST_SPLIT_MANY_INTERVAL_USE_POSITIONS_AFTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LiveRangeUnitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiveRangeUnitTestSplitManyIntervalUsePositionsAfterTestVtable {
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
pub struct DoubleEndedSplitVectorTest {
    pub base: TestWithZone,
}

rt::derives!(DoubleEndedSplitVectorTest, base: TestWithZone);

impl DoubleEndedSplitVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: DoubleEndedSplitVectorTestVtable {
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
pub struct DoubleEndedSplitVectorTestPushFrontTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestPushFrontTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestPushFrontTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.push_front(self.zone(), Ptr::to(&mut 0));
        vec.push_front(self.zone(), Ptr::to(&mut 1));
        expect_eq!(
            vec.front_mut(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"vec.front()",
            c"1",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            310
        );
        expect_eq!(
            vec.back(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"vec.back()",
            c"0",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            311
        );
        // Subsequent `push_front` should grow the backing allocation super-linearly.
        vec.push_front(self.zone(), Ptr::to(&mut 2));
        check_eq_3!(vec.capacity(), 4, c"vec.capacity() == 4");
        // As long as there is remaining capacity, `push_front` should not copy or
        // reallocate.
        let address_of_0 = vec.back();
        check_eq!(*address_of_0, 0, c"*address_of_0 == 0");
        vec.push_front(self.zone(), Ptr::to(&mut 3));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"address_of_0".p(), c"&vec.back()".p(), address_of_0.p(), Ptr::to(&mut vec.back())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(),
                    322,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_push_front_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PushFront".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 305)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 305), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 305), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestPushFrontTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestPushFrontTest>::new_double_ended_split_vector_test_push_front_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestPushFrontTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_PUSH_FRONT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestPushFrontTestVtable {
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
pub struct DoubleEndedSplitVectorTestPopFrontTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestPopFrontTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestPopFrontTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.push_front(self.zone(), Ptr::to(&mut 0));
        vec.push_front(self.zone(), Ptr::to(&mut 1));
        vec.pop_front();
        expect_eq!(
            Ptr::to(&mut vec.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"vec.size()",
            c"1u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            331
        );
        expect_eq_2!(
            vec.front_mut(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"vec.front()",
            c"0",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            332
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_pop_front_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PopFront".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 325)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 325), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 325), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestPopFrontTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestPopFrontTest>::new_double_ended_split_vector_test_pop_front_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestPopFrontTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_POP_FRONT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestPopFrontTestVtable {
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
pub struct DoubleEndedSplitVectorTestInsertTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestInsertTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestInsertTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        // Inserts with `direction = FrontOrBack` should not reallocate when
        // there is space at either the front or back.
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 1));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 2));
        check_eq_3!(vec.capacity(), 4, c"vec.capacity() == 4");
        let memory_before = self.zone().allocation_size();
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 3));
        let used_memory = self.zone().allocation_size().wrapping_sub(memory_before);
        expect_eq_2!(
            used_memory.p(),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"used_memory",
            c"0u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            348
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_insert_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Insert".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 335)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 335), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 335), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestInsertTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestInsertTest>::new_double_ended_split_vector_test_insert_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestInsertTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestInsertTestVtable {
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
pub struct DoubleEndedSplitVectorTestInsertFrontTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestInsertFrontTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestInsertFrontTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        // Inserts with `direction = Front` should only copy elements to the left
        // of the insert position, if there is space at the front.
        vec.insert::<{ GrowthDirection::Front as u32 }>(self.zone(), vec.begin_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::Front as u32 }>(self.zone(), vec.begin_mut(), Ptr::to(&mut 1));
        vec.insert::<{ GrowthDirection::Front as u32 }>(self.zone(), vec.begin_mut(), Ptr::to(&mut 2));
        let address_of_0 = vec.back();
        check_eq!(*address_of_0, 0, c"*address_of_0 == 0");
        vec.insert::<{ GrowthDirection::Front as u32 }>(self.zone(), vec.begin_mut(), Ptr::to(&mut 3));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"address_of_0".p(), c"&vec.back()".p(), address_of_0.p(), Ptr::to(&mut vec.back())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(),
                    363,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_insert_front_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertFront".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 351)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 351), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 351), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestInsertFrontTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestInsertFrontTest>::new_double_ended_split_vector_test_insert_front_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestInsertFrontTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_INSERT_FRONT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestInsertFrontTestVtable {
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
pub struct DoubleEndedSplitVectorTestSplitAtBeginTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestSplitAtBeginTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestSplitAtBeginTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 1));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 2));
        let all_split_begin = vec.split_at(vec.begin_mut());
        expect_eq!(
            Ptr::to(&mut all_split_begin.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"all_split_begin.size()",
            c"3u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            374
        );
        expect_eq_2!(
            Ptr::to(&mut vec.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"vec.size()",
            c"0u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            375
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_split_at_begin_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitAtBegin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 366)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 366), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 366), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestSplitAtBeginTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestSplitAtBeginTest>::new_double_ended_split_vector_test_split_at_begin_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestSplitAtBeginTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_BEGIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestSplitAtBeginTestVtable {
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
pub struct DoubleEndedSplitVectorTestSplitAtEndTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestSplitAtEndTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestSplitAtEndTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 1));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 2));
        let empty_split_end = vec.split_at(vec.end_mut());
        expect_eq!(
            Ptr::to(&mut empty_split_end.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"empty_split_end.size()",
            c"0u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            386
        );
        expect_eq_2!(
            Ptr::to(&mut vec.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"vec.size()",
            c"3u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            387
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_split_at_end_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitAtEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 378)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 378), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 378), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestSplitAtEndTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestSplitAtEndTest>::new_double_ended_split_vector_test_split_at_end_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestSplitAtEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestSplitAtEndTestVtable {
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
pub struct DoubleEndedSplitVectorTestSplitAtMiddleTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestSplitAtMiddleTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestSplitAtMiddleTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 1));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 2));
        let split_off = vec.split_at(vec.begin_mut().add(1));
        expect_eq!(
            Ptr::to(&mut split_off.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"split_off.size()",
            c"2u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            398
        );
        expect_eq!(
            split_off.index(0),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"split_off[0]",
            c"1",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            399
        );
        expect_eq!(
            split_off.index(1),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"split_off[1]",
            c"2",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            400
        );
        expect_eq!(
            Ptr::to(&mut vec.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"vec.size()",
            c"1u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            401
        );
        expect_eq_2!(
            vec.index(0),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"vec[0]",
            c"0",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            402
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_split_at_middle_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitAtMiddle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 390)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 390), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 390), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestSplitAtMiddleTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestSplitAtMiddleTest>::new_double_ended_split_vector_test_split_at_middle_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestSplitAtMiddleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_SPLIT_AT_MIDDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestSplitAtMiddleTestVtable {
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
pub struct DoubleEndedSplitVectorTestAppendCheapTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestAppendCheapTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestAppendCheapTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 1));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 2));
        let split_off = vec.split_at(vec.begin_mut().add(1));
        // `Append`s of just split vectors should not allocate.
        let memory_before = self.zone().allocation_size();
        vec.append(self.zone(), split_off);
        let used_memory = self.zone().allocation_size().wrapping_sub(memory_before);
        expect_eq!(
            used_memory.p(),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"used_memory",
            c"0u",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            418
        );
        expect_eq!(
            vec.index(0),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"vec[0]",
            c"0",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            420
        );
        expect_eq!(
            vec.index(1),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"vec[1]",
            c"1",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            421
        );
        expect_eq_2!(
            vec.index(2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"vec[2]",
            c"2",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            422
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_append_cheap_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AppendCheap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 405)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 405), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 405), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestAppendCheapTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestAppendCheapTest>::new_double_ended_split_vector_test_append_cheap_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestAppendCheapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_CHEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestAppendCheapTestVtable {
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
pub struct DoubleEndedSplitVectorTestAppendGeneralCaseTest {
    pub base: DoubleEndedSplitVectorTest,
}

rt::derives!(DoubleEndedSplitVectorTestAppendGeneralCaseTest, base: DoubleEndedSplitVectorTest);

impl DoubleEndedSplitVectorTestAppendGeneralCaseTest {
    pub unsafe fn test_body(&self) {
        let vec = DoubleEndedSplitVector::<i32>::new();
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 0));
        vec.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), vec.end_mut(), Ptr::to(&mut 1));
        let other = DoubleEndedSplitVector::<i32>::new();
        other.insert::<{ GrowthDirection::FrontOrBack as u32 }>(self.zone(), other.end_mut(), Ptr::to(&mut 2));
        // May allocate.
        vec.append(self.zone(), other);
        expect_eq!(
            vec.index(0),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"vec[0]",
            c"0",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            436
        );
        expect_eq!(
            vec.index(1),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"vec[1]",
            c"1",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            437
        );
        expect_eq_2!(
            vec.index(2),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"vec[2]",
            c"2",
            c"../../test/unittests/compiler/regalloc/live-range-unittest.cc",
            438
        );
    }
}

pub static DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_double_ended_split_vector_test_append_general_case_test_test_info() {
    *DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoubleEndedSplitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AppendGeneralCase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 425)).0), get_type_id_double_ended_split_vector_test(), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 425), SuiteApiResolver::<DoubleEndedSplitVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".p(), 425), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoubleEndedSplitVectorTestAppendGeneralCaseTest>(TestFactoryImpl::<DoubleEndedSplitVectorTestAppendGeneralCaseTest>::new_double_ended_split_vector_test_append_general_case_test())).0).release().cast())
    };
}

impl DoubleEndedSplitVectorTestAppendGeneralCaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoubleEndedSplitVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLE_ENDED_SPLIT_VECTOR_TEST_APPEND_GENERAL_CASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoubleEndedSplitVectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DoubleEndedSplitVectorTestAppendGeneralCaseTestVtable {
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
