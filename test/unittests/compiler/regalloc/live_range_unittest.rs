// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/live-range-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3a57_83a57, __Cr_unique_ptr_64d9_c64d9, __Cr_unique_ptr_81e2_b81e2, __Cr_unique_ptr_da76_3da76,
    make_unique_T_712, unique_ptr_06fa, unique_ptr_25d2, unique_ptr_2853, unique_ptr_4d9b, unique_ptr_56ae,
    unique_ptr_634c, unique_ptr_93af, unique_ptr_DeathTest, unique_ptr_a476, unique_ptr_a7e8, unique_ptr_a863,
    unique_ptr_a8ee, unique_ptr_bfa5, unique_ptr_c0fa, unique_ptr_c26a, unique_ptr_c963, unique_ptr_e469,
    unique_ptr_ef2e, unique_ptr_f0df, unique_ptr_f556, unique_ptr_f597,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_i32_50d3};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_pair_i32_i32;
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::register_allocator::{
    DoubleEndedSplitVector, LifetimePosition, LiveRange, TopLevelLiveRange, UseInterval, UsePosition,
    use_position_hint_type,
};
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_DoubleEndedSplitVectorTest, GetTypeId_LiveRangeUnitTest,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

/// Utility offering shorthand syntax for building up a range by providing its ID
/// and pairs (start, end) specifying intervals. Circumvents current incomplete
/// support for C++ features such as instantiation lists, on OS X and Android.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRangeBuilder {
    pub id_: i32,
    pub pairs_: vector_pair_i32_i32,
    pub uses_: set_i32,
    pub zone_: *mut Zone,
}

impl rt::Destroy for TestRangeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestRangeBuilder) { TestRangeBuilder::dtor(this) }
}

impl TestRangeBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_i32::__Cr_dtor_92975(&raw mut (*this).uses_);
        vector_pair_i32_i32::__Cr_dtor_6810b(&raw mut (*this).pairs_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).id_ = -1;
        (*this).pairs_ = vector_pair_i32_i32::new();
        set_i32::ctor(&raw mut (*this).uses_);
        (*this).zone_ = zone;
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, start: i32, end: i32) -> *mut Self {
        vector_pair_i32_i32::__Cr_push_back_T_780bf(
            &raw mut (*this).pairs_,
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(start, end),
        );
        this
    }

    #[inline]
    pub unsafe fn AddUse(this: *mut Self, pos: i32) -> *mut Self {
        set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*this).uses_, &raw const pos);
        this
    }

    #[inline]
    pub unsafe fn Build_i32(this: *mut Self, start: i32, end: i32) -> *mut TopLevelLiveRange {
        Self::Build(Self::Add(this, start, end))
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self) -> *mut TopLevelLiveRange {
        let range =
            Zone::New_TopLevelLiveRange((*this).zone_, (*this).id_, machine_representation::kTagged, (*this).zone_);
        // Traverse the provided interval specifications backwards, because that is
        // what LiveRange expects.
        let mut i = (vector_pair_i32_i32::size(&raw const (*this).pairs_) as i32).wrapping_sub(1);
        while i >= 0 {
            let pair = *vector_pair_i32_i32::op_index(&raw mut (*this).pairs_, i as usize);
            let start = LifetimePosition::FromInt(pair.first);
            let end = LifetimePosition::FromInt(pair.second);
            rt::check!(start.op_lt(end), V8_Fatal, c"start < end");
            TopLevelLiveRange::AddUseInterval(range, start, end, (*this).zone_);
            i = i.wrapping_sub(1);
        }
        let mut begin_1 = set_i32::__Cr_begin_23251::<__Cr___tree_node_51565<i32>>(&raw mut (*this).uses_);
        let end_1 = set_i32::__Cr_end_f4c17::<__Cr___tree_node_51565<i32>>(&raw mut (*this).uses_);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_1, end_1) {
            let pos = *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_1);
            let use_position = Zone::New_UsePosition(
                (*this).zone_,
                LifetimePosition::FromInt(pos),
                std::ptr::null_mut::<InstructionOperand>(),
                std::ptr::null_mut::<rt::c_void>(),
                use_position_hint_type::kNone,
            );
            TopLevelLiveRange::AddUsePosition(range, use_position, (*this).zone_);
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        vector_pair_i32_i32::__Cr_clear_b473f(&raw mut (*this).pairs_);
        range
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest),
    pub delete: unsafe fn(*mut LiveRangeUnitTest),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest),
    pub Setup: unsafe fn(*mut LiveRangeUnitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_VTABLE: rt::Const<(rt::VTable<LiveRangeUnitTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LiveRangeUnitTest_vtable {
            destroy: LiveRangeUnitTest::dtor,
            delete: |p0| unsafe {
                LiveRangeUnitTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LiveRangeUnitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const LiveRangeUnitTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    /// Split helper, to avoid int->LifetimePosition conversion nuisance.
    #[inline]
    pub unsafe fn Split(this: *mut Self, range: *mut LiveRange, pos: i32) -> *mut LiveRange {
        LiveRange::SplitAt(
            range,
            LifetimePosition::FromInt(pos),
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        )
    }

    /// Ranges first and second match structurally.
    #[inline]
    pub unsafe fn RangesMatch(this: *mut Self, first: *const LiveRange, second: *const LiveRange) -> bool {
        if LiveRange::Start(first).op_ne(LiveRange::Start(second))
            || LiveRange::End(first).op_ne(LiveRange::End(second))
        {
            return false;
        }
        let mut i1 = DoubleEndedSplitVector::<UseInterval>::begin_const(LiveRange::intervals(first));
        let mut i2 = DoubleEndedSplitVector::<UseInterval>::begin_const(LiveRange::intervals(second));
        while i1 != DoubleEndedSplitVector::<UseInterval>::end_const(LiveRange::intervals(first))
            && i2 != DoubleEndedSplitVector::<UseInterval>::end_const(LiveRange::intervals(second))
        {
            if UseInterval::op_ne(i1, i2) {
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
            if UsePosition::pos(*p1).op_ne(UsePosition::pos(*p2)) {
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
pub struct LiveRangeUnitTest_InvalidConstruction_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_InvalidConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_InvalidConstruction_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_InvalidConstruction_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_InvalidConstruction_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_InvalidConstruction_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_InvalidConstruction_Test),
    pub Setup: unsafe fn(*mut LiveRangeUnitTest_InvalidConstruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_InvalidConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_InvalidConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_InvalidConstruction_Test_vtable {
        destroy: LiveRangeUnitTest_InvalidConstruction_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_InvalidConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_InvalidConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_InvalidConstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_InvalidConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Build a range manually, because the builder guards against empty cases.
        let range = Zone::New_TopLevelLiveRange(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            machine_representation::kTagged,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        TopLevelLiveRange::AddUseInterval(
            range,
            LifetimePosition::FromInt(0),
            LifetimePosition::FromInt(0),
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
    }
}

pub static LiveRangeUnitTest_InvalidConstruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_InvalidConstruction_Test_test_info_() {
    *LiveRangeUnitTest_InvalidConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a8ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_a8ee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_InvalidConstruction_Test>>(
                    TestFactoryImpl::<LiveRangeUnitTest_InvalidConstruction_Test>::internal_new_f3ff1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_InvalidConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitInvalidStart_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitInvalidStart_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitInvalidStart_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitInvalidStart_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitInvalidStart_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitInvalidStart_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitInvalidStart_Test),
    pub Setup: unsafe fn(*mut LiveRangeUnitTest_SplitInvalidStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitInvalidStart_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitInvalidStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitInvalidStart_Test_vtable {
        destroy: LiveRangeUnitTest_SplitInvalidStart_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitInvalidStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitInvalidStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitInvalidStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitInvalidStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_1.live(), 0, 1)
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Split(range, 0)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c".*".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 0);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        132,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LiveRangeUnitTest_SplitInvalidStart_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitInvalidStart_Test_test_info_() {
    *LiveRangeUnitTest_SplitInvalidStart_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a476);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SplitInvalidStart".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LiveRangeUnitTest(),
                SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    130,
                ),
                SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    130,
                ),
                unique_ptr_a476::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_SplitInvalidStart_Test>>(
                        TestFactoryImpl::<LiveRangeUnitTest_SplitInvalidStart_Test>::internal_new_d1686(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LiveRangeUnitTest_SplitInvalidStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test),
    pub Setup:
        unsafe fn(*mut LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_vtable {
        destroy: LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_1.live(), 0, 1)
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Split(range, 1)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c".*".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        137,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_test_info_() {
    *LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DISABLED_InvalidSplitEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_06fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test>>(
                    TestFactoryImpl::<LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test>::internal_new_3e1a1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_DISABLED_InvalidSplitEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test),
    pub Setup:
        unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_vtable {
        destroy: LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_1.live(), 1, 2)
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Split(range, 0)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c".*".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 0);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        142,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_test_info_() {
    *LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c963);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DISABLED_SplitInvalidPreStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                140,
            ),
            unique_ptr_c963::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test>>(
                    TestFactoryImpl::<LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test>::internal_new_3eb97(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_DISABLED_SplitInvalidPreStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test),
    pub Setup:
        unsafe fn(*mut LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_vtable {
        destroy: LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_1.live(), 0, 1)
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Split(range, 2)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c".*".as_ptr());
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 2);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        147,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_test_info_() {
    *LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c26a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DISABLED_SplitInvalidPostEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_c26a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test>>(TestFactoryImpl::<LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test>::internal_new_0ce99521dfbddc57());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_DISABLED_SplitInvalidPostEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_vtable {
        destroy: LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_1.live(), 0, 2)
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_8.live(), 0, 1) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_9.live(), 1, 2) as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_test_info_() {
    *LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef2e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitSingleIntervalNoUsePositions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_ef2e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test>>(
                    TestFactoryImpl::<LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test>::internal_new_f5a53(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitSingleIntervalNoUsePositions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_8.live(), 0, 2) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_9.live(), 4, 6) as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_634c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalNoUsePositionsBetween".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_634c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test,
                >::internal_new_4ccfd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalNoUsePositionsBetween_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_8.live(), 0, 1) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::Add(TestRangeBuilder::Add(t_9.live(), 1, 2), 4, 6))
                as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalNoUsePositionsFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_25d2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test,
                >::internal_new_9cedd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalNoUsePositionsFront_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 5);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::Add(TestRangeBuilder::Add(t_8.live(), 0, 2), 4, 5))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_9.live(), 5, 6) as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        203,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3a57_83a57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalNoUsePositionsAfter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                192,
            ),
            __Cr_unique_ptr_3a57_83a57::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test,
                >::internal_new_cfe37());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalNoUsePositionsAfter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_vtable {
        destroy: LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_1.live(), 0, 3), 0),
                2,
            ))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_8.live(), 0, 1), 0))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_9.live(), 1, 3), 2))
                as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_test_info_() {
    *LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c0fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitSingleIntervalUsePositions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                207,
            ),
            unique_ptr_c0fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test>>(
                    TestFactoryImpl::<LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test>::internal_new_0e650(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitSingleIntervalUsePositions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_vtable {
        destroy: LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_1.live(), 0, 3), 0),
                2,
            ))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_8.live(), 0, 2), 0),
                2,
            )) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_9.live(), 2, 3) as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_test_info_() {
    *LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_81e2_b81e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitSingleIntervalUsePositionsAtPos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                224,
            ),
            __Cr_unique_ptr_81e2_b81e2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test,
                >::internal_new_625ca());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitSingleIntervalUsePositionsAtPos_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6), 1),
                5,
            ))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_8.live(), 0, 2), 1))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_9.live(), 4, 6), 5))
                as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a863);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalUsePositionsBetween".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                240,
            ),
            unique_ptr_a863::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test,
                >::internal_new_d657b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsBetween_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6), 1),
                4,
            ))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_8.live(), 0, 2), 1))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_9.live(), 4, 6), 4))
                as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        269,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93af);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalUsePositionsAtInterval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_93af::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test,
                >::internal_new_5a95c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsAtInterval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6), 1),
                5,
            ))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(TestRangeBuilder::Add(t_8.live(), 0, 1), 1))
                as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::Add(TestRangeBuilder::Add(t_9.live(), 1, 2), 4, 6),
                5,
            )) as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        285,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f556);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalUsePositionsFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                272,
            ),
            unique_ptr_f556::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test,
                >::internal_new_ae2c1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsFront_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test {
    pub base: LiveRangeUnitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_vtable {
    pub destroy: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test),
    pub delete: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test),
    pub SetUp: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test),
    pub TearDown: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test),
    pub TestBody: unsafe fn(*mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test),
    pub Setup: unsafe fn(
        *mut LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_VTABLE: rt::Const<(
    rt::VTable<LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_vtable {
        destroy: LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test::dtor,
        delete: |p0| unsafe {
            LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LiveRangeUnitTest::ctor(this as *mut LiveRangeUnitTest);
        *(this as *mut *const rt::Table) =
            &raw const LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range: *mut TopLevelLiveRange = {
            rt::temp!(t_1, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_1.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(TestRangeBuilder::Add(t_1.live(), 0, 2), 4, 6), 1),
                5,
            ))
        };
        let child = LiveRangeUnitTest::Split(this as *mut LiveRangeUnitTest, range as *mut LiveRange, 5);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LiveRange>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"range->next()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        293,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LiveRange>(
                &raw mut gtest_ar,
                c"child".as_ptr(),
                c"range->next()".as_ptr(),
                &raw const child,
                &LiveRange::next(range as *const LiveRange),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        294,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let expected_top: *mut LiveRange = {
            rt::temp!(t_8, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_8.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build(TestRangeBuilder::AddUse(
                TestRangeBuilder::AddUse(TestRangeBuilder::Add(TestRangeBuilder::Add(t_8.live(), 0, 2), 4, 5), 1),
                5,
            )) as *mut LiveRange
        };
        let expected_bottom: *mut LiveRange = {
            rt::temp!(t_9, TestRangeBuilder);
            TestRangeBuilder::ctor(
                t_9.p(),
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            TestRangeBuilder::Build_i32(t_9.live(), 5, 6) as *mut LiveRange
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_top,
                    range as *const LiveRange,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_top, range)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LiveRangeUnitTest::RangesMatch(
                    this as *mut LiveRangeUnitTest,
                    expected_bottom,
                    child,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"RangesMatch(expected_bottom, child)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_test_info_() {
    *LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_64d9_c64d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiveRangeUnitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitManyIntervalUsePositionsAfter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LiveRangeUnitTest(),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                288,
            ),
            SuiteApiResolver::<LiveRangeUnitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                288,
            ),
            __Cr_unique_ptr_64d9_c64d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test>,
                >(TestFactoryImpl::<
                    LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test,
                >::internal_new_b33b3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiveRangeUnitTest_SplitManyIntervalUsePositionsAfter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveRangeUnitTest::dtor(this as *mut LiveRangeUnitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_VTABLE: rt::Const<(rt::VTable<DoubleEndedSplitVectorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleEndedSplitVectorTest_vtable {
            destroy: DoubleEndedSplitVectorTest::dtor,
            delete: |p0| unsafe {
                DoubleEndedSplitVectorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DoubleEndedSplitVectorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const DoubleEndedSplitVectorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_PushFront_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_PushFront_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_PushFront_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_PushFront_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_PushFront_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_PushFront_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_PushFront_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_PushFront_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_PushFront_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_PushFront_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_PushFront_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_PushFront_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_PushFront_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_PushFront_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_PushFront_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_PushFront_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &0,
        );
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec.front()".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::front(&raw mut vec),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec.back()".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::back(&raw mut vec),
                &0,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Subsequent `push_front` should grow the backing allocation super-linearly.
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &2,
        );
        let _cmp = CmpEQImpl_usize_i32(DoubleEndedSplitVector::<i32>::capacity(&raw const vec), 4);
        rt::check!(_cmp, V8_Fatal, c"vec.capacity() == 4");
        // As long as there is remaining capacity, `push_front` should not copy or
        // reallocate.
        let address_of_0 = DoubleEndedSplitVector::<i32>::back(&raw mut vec);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(*address_of_0, 0);
        rt::check!(_cmp, V8_Fatal, c"*address_of_0 == 0");
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &3,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<i32>(
                &raw mut gtest_ar,
                c"address_of_0".as_ptr(),
                c"&vec.back()".as_ptr(),
                &raw const address_of_0,
                &DoubleEndedSplitVector::<i32>::back(&raw mut vec),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_PushFront_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_PushFront_Test_test_info_() {
    *DoubleEndedSplitVectorTest_PushFront_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f597);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PushFront".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_DoubleEndedSplitVectorTest(),
                SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    305,
                ),
                SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    305,
                ),
                unique_ptr_f597::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_PushFront_Test>>(
                        TestFactoryImpl::<DoubleEndedSplitVectorTest_PushFront_Test>::internal_new_159b4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoubleEndedSplitVectorTest_PushFront_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_PopFront_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_PopFront_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_PopFront_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_PopFront_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_PopFront_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_PopFront_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_PopFront_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_PopFront_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_PopFront_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_PopFront_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_PopFront_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_PopFront_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_PopFront_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_PopFront_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_PopFront_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_PopFront_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &0,
        );
        DoubleEndedSplitVector::<i32>::push_front(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &1,
        );
        DoubleEndedSplitVector::<i32>::pop_front(&raw mut vec);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"1u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &1,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec.front()".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::front(&raw mut vec),
                &0,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_PopFront_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_PopFront_Test_test_info_() {
    *DoubleEndedSplitVectorTest_PopFront_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2853);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PopFront".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_DoubleEndedSplitVectorTest(),
                SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    325,
                ),
                SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    325,
                ),
                unique_ptr_2853::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_PopFront_Test>>(
                        TestFactoryImpl::<DoubleEndedSplitVectorTest_PopFront_Test>::internal_new_6d296(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoubleEndedSplitVectorTest_PopFront_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_Insert_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_Insert_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_Insert_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_Insert_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_Insert_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_Insert_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_Insert_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_Insert_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_Insert_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_Insert_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_Insert_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_Insert_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_Insert_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_Insert_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_Insert_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_Insert_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        // Inserts with `direction = kFrontOrBack` should not reallocate when
        // there is space at either the front or back.
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let _cmp = CmpEQImpl_usize_i32(DoubleEndedSplitVector::<i32>::capacity(&raw const vec), 4);
        rt::check!(_cmp, V8_Fatal, c"vec.capacity() == 4");
        let memory_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &3,
        );
        let used_memory = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ))
        .wrapping_sub(memory_before);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"used_memory".as_ptr(),
                c"0u".as_ptr(),
                &raw const used_memory,
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_Insert_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_Insert_Test_test_info_() {
    *DoubleEndedSplitVectorTest_Insert_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a7e8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Insert".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_DoubleEndedSplitVectorTest(),
                SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    335,
                ),
                SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                    335,
                ),
                unique_ptr_a7e8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_Insert_Test>>(
                        TestFactoryImpl::<DoubleEndedSplitVectorTest_Insert_Test>::internal_new_09771(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoubleEndedSplitVectorTest_Insert_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_InsertFront_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_InsertFront_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_InsertFront_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_InsertFront_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_InsertFront_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_InsertFront_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_InsertFront_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_InsertFront_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_InsertFront_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_InsertFront_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_InsertFront_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_InsertFront_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_InsertFront_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_InsertFront_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_InsertFront_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_InsertFront_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        // Inserts with `direction = kFront` should only copy elements to the left
        // of the insert position, if there is space at the front.
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_6f1b1(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_6f1b1(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_6f1b1(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &2,
        );
        let address_of_0 = DoubleEndedSplitVector::<i32>::back(&raw mut vec);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(*address_of_0, 0);
        rt::check!(_cmp, V8_Fatal, c"*address_of_0 == 0");
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_6f1b1(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec),
            &3,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<i32>(
                &raw mut gtest_ar,
                c"address_of_0".as_ptr(),
                c"&vec.back()".as_ptr(),
                &raw const address_of_0,
                &DoubleEndedSplitVector::<i32>::back(&raw mut vec),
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_InsertFront_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_InsertFront_Test_test_info_() {
    *DoubleEndedSplitVectorTest_InsertFront_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_da76_3da76);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InsertFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DoubleEndedSplitVectorTest(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                351,
            ),
            __Cr_unique_ptr_da76_3da76::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_InsertFront_Test>>(
                    TestFactoryImpl::<DoubleEndedSplitVectorTest_InsertFront_Test>::internal_new_403da(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTest_InsertFront_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_SplitAtBegin_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_SplitAtBegin_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtBegin_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtBegin_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtBegin_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtBegin_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtBegin_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtBegin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_SplitAtBegin_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_SplitAtBegin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_SplitAtBegin_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_SplitAtBegin_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_SplitAtBegin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_SplitAtBegin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_SplitAtBegin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_SplitAtBegin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let all_split_begin =
            DoubleEndedSplitVector::<i32>::SplitAt(&raw mut vec, DoubleEndedSplitVector::<i32>::begin(&raw mut vec));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"all_split_begin.size()".as_ptr(),
                c"3u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const all_split_begin),
                &3,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"0u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &0,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_SplitAtBegin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_SplitAtBegin_Test_test_info_() {
    *DoubleEndedSplitVectorTest_SplitAtBegin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d9b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitAtBegin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DoubleEndedSplitVectorTest(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_4d9b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_SplitAtBegin_Test>>(
                    TestFactoryImpl::<DoubleEndedSplitVectorTest_SplitAtBegin_Test>::internal_new_24be8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTest_SplitAtBegin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_SplitAtEnd_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_SplitAtEnd_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtEnd_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtEnd_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtEnd_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtEnd_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtEnd_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_SplitAtEnd_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_SplitAtEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_SplitAtEnd_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_SplitAtEnd_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_SplitAtEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_SplitAtEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_SplitAtEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_SplitAtEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let empty_split_end =
            DoubleEndedSplitVector::<i32>::SplitAt(&raw mut vec, DoubleEndedSplitVector::<i32>::end(&raw mut vec));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"empty_split_end.size()".as_ptr(),
                c"0u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const empty_split_end),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &3,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_SplitAtEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_SplitAtEnd_Test_test_info_() {
    *DoubleEndedSplitVectorTest_SplitAtEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0df);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitAtEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DoubleEndedSplitVectorTest(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_f0df::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_SplitAtEnd_Test>>(
                    TestFactoryImpl::<DoubleEndedSplitVectorTest_SplitAtEnd_Test>::internal_new_992be(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTest_SplitAtEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_SplitAtMiddle_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_SplitAtMiddle_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtMiddle_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtMiddle_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtMiddle_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtMiddle_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtMiddle_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_SplitAtMiddle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_SplitAtMiddle_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_SplitAtMiddle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_SplitAtMiddle_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_SplitAtMiddle_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_SplitAtMiddle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_SplitAtMiddle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_SplitAtMiddle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_SplitAtMiddle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let mut split_off = DoubleEndedSplitVector::<i32>::SplitAt(
            &raw mut vec,
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec).add(1),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"split_off.size()".as_ptr(),
                c"2u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const split_off),
                &2,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"split_off[0]".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut split_off, 0),
                &1,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"split_off[1]".as_ptr(),
                c"2".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut split_off, 1),
                &2,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"vec.size()".as_ptr(),
                c"1u".as_ptr(),
                &DoubleEndedSplitVector::<i32>::size(&raw const vec),
                &1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[0]".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 0),
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_SplitAtMiddle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_SplitAtMiddle_Test_test_info_() {
    *DoubleEndedSplitVectorTest_SplitAtMiddle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e469);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitAtMiddle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DoubleEndedSplitVectorTest(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                390,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                390,
            ),
            unique_ptr_e469::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_SplitAtMiddle_Test>>(
                    TestFactoryImpl::<DoubleEndedSplitVectorTest_SplitAtMiddle_Test>::internal_new_9eb08(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTest_SplitAtMiddle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_AppendCheap_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_AppendCheap_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendCheap_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendCheap_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendCheap_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendCheap_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendCheap_Test),
    pub Setup: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendCheap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_AppendCheap_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_AppendCheap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_AppendCheap_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_AppendCheap_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_AppendCheap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_AppendCheap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_AppendCheap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_AppendCheap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &2,
        );
        let split_off = DoubleEndedSplitVector::<i32>::SplitAt(
            &raw mut vec,
            DoubleEndedSplitVector::<i32>::begin(&raw mut vec).add(1),
        );
        // `Append`s of just split vectors should not allocate.
        let memory_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        DoubleEndedSplitVector::<i32>::Append(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            split_off,
        );
        let used_memory = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ))
        .wrapping_sub(memory_before);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"used_memory".as_ptr(),
                c"0u".as_ptr(),
                &raw const used_memory,
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[0]".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 0),
                &0,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        420,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[1]".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 1),
                &1,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        421,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[2]".as_ptr(),
                c"2".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 2),
                &2,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        422,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_AppendCheap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_AppendCheap_Test_test_info_() {
    *DoubleEndedSplitVectorTest_AppendCheap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bfa5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppendCheap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DoubleEndedSplitVectorTest(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                405,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                405,
            ),
            unique_ptr_bfa5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_AppendCheap_Test>>(
                    TestFactoryImpl::<DoubleEndedSplitVectorTest_AppendCheap_Test>::internal_new_f36a6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTest_AppendCheap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_AppendGeneralCase_Test {
    pub base: DoubleEndedSplitVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVectorTest_AppendGeneralCase_Test_vtable {
    pub destroy: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendGeneralCase_Test),
    pub delete: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendGeneralCase_Test),
    pub SetUp: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendGeneralCase_Test),
    pub TearDown: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendGeneralCase_Test),
    pub TestBody: unsafe fn(*mut DoubleEndedSplitVectorTest_AppendGeneralCase_Test),
    pub Setup:
        unsafe fn(*mut DoubleEndedSplitVectorTest_AppendGeneralCase_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DoubleEndedSplitVectorTest_AppendGeneralCase_Test_VTABLE: rt::Const<(
    rt::VTable<DoubleEndedSplitVectorTest_AppendGeneralCase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleEndedSplitVectorTest_AppendGeneralCase_Test_vtable {
        destroy: DoubleEndedSplitVectorTest_AppendGeneralCase_Test::dtor,
        delete: |p0| unsafe {
            DoubleEndedSplitVectorTest_AppendGeneralCase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DoubleEndedSplitVectorTest_AppendGeneralCase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DoubleEndedSplitVectorTest_AppendGeneralCase_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DoubleEndedSplitVectorTest::ctor(this as *mut DoubleEndedSplitVectorTest);
        *(this as *mut *const rt::Table) =
            &raw const DoubleEndedSplitVectorTest_AppendGeneralCase_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &0,
        );
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut vec),
            &1,
        );
        let mut other = DoubleEndedSplitVector::<i32>::new();
        DoubleEndedSplitVector::<i32>::compiler_insert_Zone_ptr_T_T_600_d4947(
            &raw mut other,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            DoubleEndedSplitVector::<i32>::end(&raw mut other),
            &2,
        );
        // May allocate.
        DoubleEndedSplitVector::<i32>::Append(
            &raw mut vec,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            other,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[0]".as_ptr(),
                c"0".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 0),
                &0,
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
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[1]".as_ptr(),
                c"1".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 1),
                &1,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"vec[2]".as_ptr(),
                c"2".as_ptr(),
                DoubleEndedSplitVector::<i32>::op_index(&raw mut vec, 2),
                &2,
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DoubleEndedSplitVectorTest_AppendGeneralCase_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DoubleEndedSplitVectorTest_AppendGeneralCase_Test_test_info_() {
    *DoubleEndedSplitVectorTest_AppendGeneralCase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DoubleEndedSplitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppendGeneralCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DoubleEndedSplitVectorTest(),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                425,
            ),
            SuiteApiResolver::<DoubleEndedSplitVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/live-range-unittest.cc".as_ptr(),
                425,
            ),
            unique_ptr_56ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DoubleEndedSplitVectorTest_AppendGeneralCase_Test>>(
                    TestFactoryImpl::<DoubleEndedSplitVectorTest_AppendGeneralCase_Test>::internal_new_94aea(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleEndedSplitVectorTest_AppendGeneralCase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DoubleEndedSplitVectorTest::dtor(this as *mut DoubleEndedSplitVectorTest); }
}
