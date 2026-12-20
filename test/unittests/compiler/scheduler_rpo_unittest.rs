// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/scheduler-rpo-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::memory::{
    UniquePtrSchedulerRPOTestDegenerate1Test, UniquePtrSchedulerRPOTestDegenerate2Test,
    UniquePtrSchedulerRPOTestDiamondTest, UniquePtrSchedulerRPOTestEndLoopNestedTest,
    UniquePtrSchedulerRPOTestEndLoopTest, UniquePtrSchedulerRPOTestEntryLoopTest, UniquePtrSchedulerRPOTestLineTest,
    UniquePtrSchedulerRPOTestLoop1Test, UniquePtrSchedulerRPOTestLoop2Test,
    UniquePtrSchedulerRPOTestLoopBackedges1Test, UniquePtrSchedulerRPOTestLoopFollow1Test,
    UniquePtrSchedulerRPOTestLoopFollow2Test, UniquePtrSchedulerRPOTestLoopFollowNTest,
    UniquePtrSchedulerRPOTestLoopMultibackedgeTest, UniquePtrSchedulerRPOTestLoopNTest,
    UniquePtrSchedulerRPOTestLoopNest1Test, UniquePtrSchedulerRPOTestLoopNest2Test,
    UniquePtrSchedulerRPOTestLoopOutedges1Test, UniquePtrSchedulerRPOTestLoopOutedges2Test,
    UniquePtrSchedulerRPOTestLoopOutloops1Test, UniquePtrSchedulerRPOTestNestedLoopFollow1Test,
    UniquePtrSchedulerRPOTestSelfLoopTest, UniquePtrTestLoop, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_2, check_eq, check_ge, check_gt, check_lt, cmp_ne_impl_ptr, v8_fatal};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_scheduler_rpo_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, VariadicMatcher, any_of, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl SchedulerRPOTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLoop {
    pub count: i32,
    pub nodes: *mut *mut BasicBlock,
}

impl TestLoop {
    #[inline]
    pub unsafe fn header(this: *mut Self) -> *mut BasicBlock { *(*this).nodes.add(0) }

    #[inline]
    pub unsafe fn last(this: *mut Self) -> *mut BasicBlock {
        *(*this).nodes.offset((*this).count.wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).nodes.is_null() {
            rt::operator_delete((*this).nodes as *mut rt::c_void);
        }
    }
}

impl SchedulerRPOTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const SCHEDULER_RPO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn check_rpo_numbers(
        this: *mut Self,
        order: *mut ZoneVector<*mut BasicBlock>,
        expected: usize,
        loops_allowed: bool,
    ) {
        check!(expected == ZoneVector::<*mut BasicBlock>::size(order), c"expected == order->size()");
        for i in 0..ZoneVector::<*mut BasicBlock>::size(order) as i32 {
            check!(
                BasicBlock::rpo_number(*ZoneVector::<*mut BasicBlock>::at(order, i as usize)) == i,
                c"order->at(i)->rpo_number() == i"
            );
            if !loops_allowed {
                check!(
                    BasicBlock::loop_end(*ZoneVector::<*mut BasicBlock>::at(order, i as usize)).is_null(),
                    c"!order->at(i)->loop_end()"
                );
                check!(
                    BasicBlock::loop_header(*ZoneVector::<*mut BasicBlock>::at(order, i as usize)).is_null(),
                    c"!order->at(i)->loop_header()"
                );
            }
        }
    }

    #[inline]
    pub unsafe fn check_loop(
        this: *mut Self,
        order: *mut ZoneVector<*mut BasicBlock>,
        blocks: *mut *mut BasicBlock,
        body_size: i32,
    ) {
        let header = *blocks.add(0);
        let end = BasicBlock::loop_end(header);
        check_2!(end, c"end");
        check_gt!(BasicBlock::rpo_number(end), 0, c"end->rpo_number() > 0");
        check_eq!(
            body_size,
            BasicBlock::rpo_number(end).wrapping_sub(BasicBlock::rpo_number(header)),
            c"body_size == end->rpo_number() - header->rpo_number()"
        );
        for i in 0..body_size {
            check_ge!(
                BasicBlock::rpo_number(*blocks.offset(i as isize)),
                BasicBlock::rpo_number(header),
                c"blocks[i]->rpo_number() >= header->rpo_number()"
            );
            check_lt!(
                BasicBlock::rpo_number(*blocks.offset(i as isize)),
                BasicBlock::rpo_number(end),
                c"blocks[i]->rpo_number() < end->rpo_number()"
            );
            check!(BasicBlock::loop_contains(header, *blocks.offset(i as isize)), c"header->LoopContains(blocks[i])");
            check!(
                BasicBlock::is_loop_header(header) || BasicBlock::loop_header(*blocks.offset(i as isize)) == header,
                c"header->IsLoopHeader() || blocks[i]->loop_header() == header"
            );
        }
        if BasicBlock::rpo_number(header) > 0 {
            let _cmp = cmp_ne_impl_ptr::<BasicBlock>(
                BasicBlock::loop_header(*ZoneVector::<*mut BasicBlock>::at(
                    order,
                    BasicBlock::rpo_number(header).wrapping_sub(1) as usize,
                )),
                header,
            );
            rt::check!(_cmp, v8_fatal, c"order->at(header->rpo_number() - 1)->loop_header() != header");
        }
        if BasicBlock::rpo_number(end) < ZoneVector::<*mut BasicBlock>::size(order) as i32 {
            let _cmp = cmp_ne_impl_ptr::<BasicBlock>(
                BasicBlock::loop_header(*ZoneVector::<*mut BasicBlock>::at(
                    order,
                    BasicBlock::rpo_number(end) as usize,
                )),
                header,
            );
            rt::check!(_cmp, v8_fatal, c"order->at(end->rpo_number())->loop_header() != header");
        }
    }

    #[inline]
    pub unsafe fn create_loop(this: *mut Self, schedule: *mut Schedule, count: i32) -> *mut TestLoop {
        let loop_ = rt::new_at(rt::operator_new(size_of::<TestLoop>()) as *mut TestLoop, rt::zeroed!(TestLoop));
        (*loop_).count = count;
        (*loop_).nodes = rt::operator_new(rt::array_size::<*mut BasicBlock>(count as usize, 0)) as *mut *mut BasicBlock;
        for i in 0..count {
            *(*loop_).nodes.offset(i as isize) = Schedule::new_basic_block(schedule);
            if i > 0 {
                Schedule::add_successor_for_testing(
                    schedule,
                    *(*loop_).nodes.offset((i - 1) as isize),
                    *(*loop_).nodes.offset(i as isize),
                );
            }
        }
        Schedule::add_successor_for_testing(
            schedule,
            *(*loop_).nodes.offset(count.wrapping_sub(1) as isize),
            *(*loop_).nodes.add(0),
        );
        loop_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest),
    pub delete: unsafe fn(*mut SchedulerRPOTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTest),
    pub setup: unsafe fn(*mut SchedulerRPOTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestVtable {
        destroy: SchedulerRPOTest::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Destroy<(), (), (), 0, 0, 0> for TestLoop {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TestLoop::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestDegenerate1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestDegenerate1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 1, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.start()".as_ptr(),
                c"order->at(0)".as_ptr(),
                &Schedule::start(schedule),
                ZoneVector::<*mut BasicBlock>::at(order, 0),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrSchedulerRPOTestDegenerate1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Degenerate1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrSchedulerRPOTestDegenerate1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestDegenerate1Test>>(
                    TestFactoryImplVtable::<SchedulerRPOTestDegenerate1Test>::new_scheduler_rpo_test_degenerate1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestDegenerate1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_DEGENERATE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestDegenerate1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestDegenerate1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestDegenerate1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestDegenerate1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestDegenerate1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestDegenerate1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestDegenerate1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_DEGENERATE1_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestDegenerate1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestDegenerate1TestVtable {
            destroy: SchedulerRPOTestDegenerate1Test::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestDegenerate1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestDegenerate1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestDegenerate2Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestDegenerate2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        Schedule::add_goto(schedule, Schedule::start(schedule), Schedule::end(schedule));
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 2, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.start()".as_ptr(),
                c"order->at(0)".as_ptr(),
                &Schedule::start(schedule),
                ZoneVector::<*mut BasicBlock>::at(order, 0),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.end()".as_ptr(),
                c"order->at(1)".as_ptr(),
                &Schedule::end(schedule),
                ZoneVector::<*mut BasicBlock>::at(order, 1),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_DEGENERATE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_degenerate2_test_test_info() {
    *SCHEDULER_RPO_TEST_DEGENERATE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestDegenerate2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Degenerate2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrSchedulerRPOTestDegenerate2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestDegenerate2Test>>(
                    TestFactoryImplVtable::<SchedulerRPOTestDegenerate2Test>::new_scheduler_rpo_test_degenerate2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestDegenerate2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_DEGENERATE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestDegenerate2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestDegenerate2Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestDegenerate2Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestDegenerate2Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestDegenerate2Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestDegenerate2Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestDegenerate2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_DEGENERATE2_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestDegenerate2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestDegenerate2TestVtable {
            destroy: SchedulerRPOTestDegenerate2Test::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestDegenerate2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestDegenerate2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLineTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLineTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..10i32 {
            rt::local!(
                schedule = Schedule::construct(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    ),
                    0
                )
            );
            let mut last = Schedule::start(schedule);
            for _ in 0..i {
                let block = Schedule::new_basic_block(schedule);
                BasicBlock::set_deferred(block, (i & 1) != 0);
                Schedule::add_goto(schedule, last, block);
                last = block;
            }
            let order = Scheduler::compute_special_rpo(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                schedule,
            );
            SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, (1 + i) as usize, false);
            let mut j: usize = 0;
            while j < Schedule::basic_block_count(schedule) {
                let block = Schedule::get_block_by_id(schedule, BasicBlockId::from_size(j));
                if BasicBlock::rpo_number(block) >= 0 && BasicBlock::successor_count(block) == 1 {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"block->rpo_number() + 1".as_ptr(),
                            c"block->SuccessorAt(0)->rpo_number()".as_ptr(),
                            &BasicBlock::rpo_number(block).wrapping_add(1),
                            &BasicBlock::rpo_number(BasicBlock::successor_at(block, 0)),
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
                                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                    111,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                j += 1;
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LINE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_line_test_test_info() {
    *SCHEDULER_RPO_TEST_LINE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSchedulerRPOTestLineTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Line".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        94,
                    );
                    t_2.live()
                },
                get_type_id_scheduler_rpo_test(),
                SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    94,
                ),
                SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    94,
                ),
                UniquePtrSchedulerRPOTestLineTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLineTest>>(
                        TestFactoryImplVtable::<SchedulerRPOTestLineTest>::new_scheduler_rpo_test_line_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SchedulerRPOTestLineTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) = &raw const SCHEDULER_RPO_TEST_LINE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLineTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLineTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestLineTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLineTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLineTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLineTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestLineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LINE_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestLineTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestLineTestVtable {
            destroy: SchedulerRPOTestLineTest::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestLineTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestLineTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestSelfLoopTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestSelfLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        Schedule::add_successor_for_testing(schedule, Schedule::start(schedule), Schedule::start(schedule));
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 1, true);
        let mut loop_: [*mut BasicBlock; 1] = [Schedule::start(schedule)];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 1);
    }
}

pub static SCHEDULER_RPO_TEST_SELF_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_self_loop_test_test_info() {
    *SCHEDULER_RPO_TEST_SELF_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestSelfLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelfLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrSchedulerRPOTestSelfLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestSelfLoopTest>>(
                    TestFactoryImplVtable::<SchedulerRPOTestSelfLoopTest>::new_scheduler_rpo_test_self_loop_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestSelfLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_SELF_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestSelfLoopTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestSelfLoopTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestSelfLoopTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestSelfLoopTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestSelfLoopTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestSelfLoopTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestSelfLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_SELF_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestSelfLoopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestSelfLoopTestVtable {
            destroy: SchedulerRPOTestSelfLoopTest::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestSelfLoopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestSelfLoopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestEntryLoopTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestEntryLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let body = Schedule::new_basic_block(schedule);
        Schedule::add_successor_for_testing(schedule, Schedule::start(schedule), body);
        Schedule::add_successor_for_testing(schedule, body, Schedule::start(schedule));
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 2, true);
        let mut loop_: [*mut BasicBlock; 2] = [Schedule::start(schedule), body];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 2);
    }
}

pub static SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_entry_loop_test_test_info() {
    *SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestEntryLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EntryLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrSchedulerRPOTestEntryLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestEntryLoopTest>>(
                    TestFactoryImplVtable::<SchedulerRPOTestEntryLoopTest>::new_scheduler_rpo_test_entry_loop_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestEntryLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestEntryLoopTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestEntryLoopTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestEntryLoopTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestEntryLoopTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestEntryLoopTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestEntryLoopTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestEntryLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestEntryLoopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestEntryLoopTestVtable {
            destroy: SchedulerRPOTestEntryLoopTest::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestEntryLoopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestEntryLoopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestEndLoopTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestEndLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop1 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 2))
        );
        Schedule::add_successor_for_testing(schedule, Schedule::start(schedule), TestLoop::header(loop1.arrow()));
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 3, true);
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.arrow()).nodes,
            (*loop1.arrow()).count,
        );
    }
}

pub static SCHEDULER_RPO_TEST_END_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_end_loop_test_test_info() {
    *SCHEDULER_RPO_TEST_END_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestEndLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EndLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                137,
            ),
            UniquePtrSchedulerRPOTestEndLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestEndLoopTest>>(
                    TestFactoryImplVtable::<SchedulerRPOTestEndLoopTest>::new_scheduler_rpo_test_end_loop_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestEndLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_END_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestEndLoopTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestEndLoopTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestEndLoopTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestEndLoopTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestEndLoopTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestEndLoopTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestEndLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_END_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestEndLoopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestEndLoopTestVtable {
            destroy: SchedulerRPOTestEndLoopTest::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestEndLoopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestEndLoopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestEndLoopNestedTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestEndLoopNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop1 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 2))
        );
        Schedule::add_successor_for_testing(schedule, Schedule::start(schedule), TestLoop::header(loop1.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::last(loop1.arrow()), Schedule::start(schedule));
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 3, true);
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.arrow()).nodes,
            (*loop1.arrow()).count,
        );
    }
}

pub static SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_end_loop_nested_test_test_info() {
    *SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestEndLoopNestedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EndLoopNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                146,
            ),
            UniquePtrSchedulerRPOTestEndLoopNestedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestEndLoopNestedTest>>(TestFactoryImplVtable::<SchedulerRPOTestEndLoopNestedTest>::new_scheduler_rpo_test_end_loop_nested_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestEndLoopNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestEndLoopNestedTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestEndLoopNestedTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestEndLoopNestedTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestEndLoopNestedTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestEndLoopNestedTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestEndLoopNestedTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestEndLoopNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestEndLoopNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestEndLoopNestedTestVtable {
        destroy: SchedulerRPOTestEndLoopNestedTest::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestEndLoopNestedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestEndLoopNestedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestDiamondTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let d = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, a, c);
        Schedule::add_successor_for_testing(schedule, b, d);
        Schedule::add_successor_for_testing(schedule, c, d);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 4, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"A->rpo_number()".as_ptr(),
                &0,
                &BasicBlock::rpo_number(a),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<VariadicMatcher<i32>>::call::<i32, VariadicMatcher<i32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<VariadicMatcher<i32>>(any_of::<i32>(1, 2)),
                c"B->rpo_number()".as_ptr(),
                &BasicBlock::rpo_number(b),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<VariadicMatcher<i32>>::call::<i32, VariadicMatcher<i32>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<VariadicMatcher<i32>>(any_of::<i32>(1, 2)),
                c"C->rpo_number()".as_ptr(),
                &BasicBlock::rpo_number(c),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"D->rpo_number()".as_ptr(),
                &3,
                &BasicBlock::rpo_number(d),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_diamond_test_test_info() {
    *SCHEDULER_RPO_TEST_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Diamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrSchedulerRPOTestDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestDiamondTest>>(
                    TestFactoryImplVtable::<SchedulerRPOTestDiamondTest>::new_scheduler_rpo_test_diamond_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestDiamondTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestDiamondTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestDiamondTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestDiamondTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestDiamondTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestDiamondTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_DIAMOND_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestDiamondTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestDiamondTestVtable {
            destroy: SchedulerRPOTestDiamondTest::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestDiamondTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestDiamondTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoop1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoop1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let d = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, b, c);
        Schedule::add_successor_for_testing(schedule, c, b);
        Schedule::add_successor_for_testing(schedule, c, d);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 4, true);
        let mut loop_: [*mut BasicBlock; 2] = [b, c];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP1_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSchedulerRPOTestLoop1Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Loop1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        178,
                    );
                    t_2.live()
                },
                get_type_id_scheduler_rpo_test(),
                SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    178,
                ),
                SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    178,
                ),
                UniquePtrSchedulerRPOTestLoop1Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoop1Test>>(
                        TestFactoryImplVtable::<SchedulerRPOTestLoop1Test>::new_scheduler_rpo_test_loop1_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SchedulerRPOTestLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoop1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoop1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoop1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoop1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoop1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoop1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoop1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP1_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestLoop1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestLoop1TestVtable {
            destroy: SchedulerRPOTestLoop1Test::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestLoop1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestLoop1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoop2Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoop2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let d = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, b, c);
        Schedule::add_successor_for_testing(schedule, c, b);
        Schedule::add_successor_for_testing(schedule, b, d);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 4, true);
        let mut loop_: [*mut BasicBlock; 2] = [b, c];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP2_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSchedulerRPOTestLoop2Test);
            <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Loop2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        197,
                    );
                    t_2.live()
                },
                get_type_id_scheduler_rpo_test(),
                SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    197,
                ),
                SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    197,
                ),
                UniquePtrSchedulerRPOTestLoop2Test::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoop2Test>>(
                        TestFactoryImplVtable::<SchedulerRPOTestLoop2Test>::new_scheduler_rpo_test_loop2_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SchedulerRPOTestLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoop2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoop2Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoop2Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoop2Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoop2Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoop2Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoop2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP2_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestLoop2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestLoop2TestVtable {
            destroy: SchedulerRPOTestLoop2Test::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestLoop2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestLoop2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopNTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopNTest {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..11i32 {
            rt::local!(
                schedule = Schedule::construct(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    ),
                    0
                )
            );
            let a = Schedule::start(schedule);
            let b = Schedule::new_basic_block(schedule);
            let c = Schedule::new_basic_block(schedule);
            let d = Schedule::new_basic_block(schedule);
            let e = Schedule::new_basic_block(schedule);
            let f = Schedule::new_basic_block(schedule);
            let g = Schedule::end(schedule);
            Schedule::add_successor_for_testing(schedule, a, b);
            Schedule::add_successor_for_testing(schedule, b, c);
            Schedule::add_successor_for_testing(schedule, c, d);
            Schedule::add_successor_for_testing(schedule, d, e);
            Schedule::add_successor_for_testing(schedule, e, f);
            Schedule::add_successor_for_testing(schedule, f, b);
            Schedule::add_successor_for_testing(schedule, b, g);
            // Throw in extra backedges from time to time.
            if i == 1 {
                Schedule::add_successor_for_testing(schedule, b, b);
            }
            if i == 2 {
                Schedule::add_successor_for_testing(schedule, c, b);
            }
            if i == 3 {
                Schedule::add_successor_for_testing(schedule, d, b);
            }
            if i == 4 {
                Schedule::add_successor_for_testing(schedule, e, b);
            }
            if i == 5 {
                Schedule::add_successor_for_testing(schedule, f, b);
            }
            // Throw in extra loop exits from time to time.
            if i == 6 {
                Schedule::add_successor_for_testing(schedule, b, g);
            }
            if i == 7 {
                Schedule::add_successor_for_testing(schedule, c, g);
            }
            if i == 8 {
                Schedule::add_successor_for_testing(schedule, d, g);
            }
            if i == 9 {
                Schedule::add_successor_for_testing(schedule, e, g);
            }
            if i == 10 {
                Schedule::add_successor_for_testing(schedule, f, g);
            }
            let order = Scheduler::compute_special_rpo(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                schedule,
            );
            SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 7, true);
            let mut loop_: [*mut BasicBlock; 5] = [b, c, d, e, f];
            SchedulerRPOTest::check_loop(
                this as *mut SchedulerRPOTest,
                order,
                &raw mut loop_ as *mut *mut BasicBlock,
                5,
            );
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_n_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_N_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopNTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"LoopN".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        216,
                    );
                    t_2.live()
                },
                get_type_id_scheduler_rpo_test(),
                SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    216,
                ),
                SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                    216,
                ),
                UniquePtrSchedulerRPOTestLoopNTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopNTest>>(
                        TestFactoryImplVtable::<SchedulerRPOTestLoopNTest>::new_scheduler_rpo_test_loop_n_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SchedulerRPOTestLoopNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopNTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopNTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopNTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopNTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopNTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopNTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_N_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestLoopNTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestLoopNTestVtable {
            destroy: SchedulerRPOTestLoopNTest::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestLoopNTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestLoopNTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopNest1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopNest1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let d = Schedule::new_basic_block(schedule);
        let e = Schedule::new_basic_block(schedule);
        let f = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, b, c);
        Schedule::add_successor_for_testing(schedule, c, d);
        Schedule::add_successor_for_testing(schedule, d, c);
        Schedule::add_successor_for_testing(schedule, d, e);
        Schedule::add_successor_for_testing(schedule, e, b);
        Schedule::add_successor_for_testing(schedule, e, f);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 6, true);
        let mut loop1: [*mut BasicBlock; 4] = [b, c, d, e];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop1 as *mut *mut BasicBlock, 4);
        let mut loop2: [*mut BasicBlock; 2] = [c, d];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop2 as *mut *mut BasicBlock, 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_nest1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopNest1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopNest1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrSchedulerRPOTestLoopNest1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopNest1Test>>(
                    TestFactoryImplVtable::<SchedulerRPOTestLoopNest1Test>::new_scheduler_rpo_test_loop_nest1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopNest1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopNest1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopNest1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopNest1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopNest1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopNest1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopNest1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopNest1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestLoopNest1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestLoopNest1TestVtable {
            destroy: SchedulerRPOTestLoopNest1Test::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestLoopNest1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestLoopNest1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopNest2Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopNest2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let d = Schedule::new_basic_block(schedule);
        let e = Schedule::new_basic_block(schedule);
        let f = Schedule::new_basic_block(schedule);
        let g = Schedule::new_basic_block(schedule);
        let h = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, b, c);
        Schedule::add_successor_for_testing(schedule, c, d);
        Schedule::add_successor_for_testing(schedule, d, e);
        Schedule::add_successor_for_testing(schedule, e, f);
        Schedule::add_successor_for_testing(schedule, f, g);
        Schedule::add_successor_for_testing(schedule, g, h);
        Schedule::add_successor_for_testing(schedule, e, d);
        Schedule::add_successor_for_testing(schedule, f, c);
        Schedule::add_successor_for_testing(schedule, g, b);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 8, true);
        let mut loop1: [*mut BasicBlock; 6] = [b, c, d, e, f, g];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop1 as *mut *mut BasicBlock, 6);
        let mut loop2: [*mut BasicBlock; 4] = [c, d, e, f];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop2 as *mut *mut BasicBlock, 4);
        let mut loop3: [*mut BasicBlock; 2] = [d, e];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop3 as *mut *mut BasicBlock, 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_nest2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopNest2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopNest2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrSchedulerRPOTestLoopNest2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopNest2Test>>(
                    TestFactoryImplVtable::<SchedulerRPOTestLoopNest2Test>::new_scheduler_rpo_test_loop_nest2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopNest2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopNest2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopNest2Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopNest2Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopNest2Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopNest2Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopNest2Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopNest2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTestLoopNest2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTestLoopNest2TestVtable {
            destroy: SchedulerRPOTestLoopNest2Test::destroy,
            delete: |p0| unsafe {
                SchedulerRPOTestLoopNest2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerRPOTestLoopNest2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopFollow1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopFollow1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop1 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 1))
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop2 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 1))
        );
        let a = Schedule::start(schedule);
        let e = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::header(loop1.arrow()), TestLoop::header(loop2.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::last(loop2.arrow()), e);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"schedule.BasicBlockCount()".as_ptr(),
                c"order->size()".as_ptr(),
                &Schedule::basic_block_count(schedule),
                &ZoneVector::<*mut BasicBlock>::size(order),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.arrow()).nodes,
            (*loop1.arrow()).count,
        );
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop2.arrow()).nodes,
            (*loop2.arrow()).count,
        );
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_follow1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopFollow1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopFollow1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrSchedulerRPOTestLoopFollow1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopFollow1Test>>(
                    TestFactoryImplVtable::<SchedulerRPOTestLoopFollow1Test>::new_scheduler_rpo_test_loop_follow1_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopFollow1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopFollow1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopFollow1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopFollow1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopFollow1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopFollow1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopFollow1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopFollow1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTestLoopFollow1TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopFollow1TestVtable {
        destroy: SchedulerRPOTestLoopFollow1Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopFollow1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopFollow1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopFollow2Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopFollow2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop1 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 1))
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop2 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 1))
        );
        let a = Schedule::start(schedule);
        let s = Schedule::new_basic_block(schedule);
        let e = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::header(loop1.arrow()), s);
        Schedule::add_successor_for_testing(schedule, s, TestLoop::header(loop2.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::last(loop2.arrow()), e);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"schedule.BasicBlockCount()".as_ptr(),
                c"order->size()".as_ptr(),
                &Schedule::basic_block_count(schedule),
                &ZoneVector::<*mut BasicBlock>::size(order),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.arrow()).nodes,
            (*loop1.arrow()).count,
        );
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop2.arrow()).nodes,
            (*loop2.arrow()).count,
        );
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_follow2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopFollow2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopFollow2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                339,
            ),
            UniquePtrSchedulerRPOTestLoopFollow2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopFollow2Test>>(
                    TestFactoryImplVtable::<SchedulerRPOTestLoopFollow2Test>::new_scheduler_rpo_test_loop_follow2_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopFollow2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopFollow2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopFollow2Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopFollow2Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopFollow2Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopFollow2Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopFollow2Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopFollow2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTestLoopFollow2TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopFollow2TestVtable {
        destroy: SchedulerRPOTestLoopFollow2Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopFollow2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopFollow2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopFollowNTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopFollowNTest {
    pub unsafe fn test_body(this: *mut Self) {
        for size in 1..5i32 {
            for exit in 0..size {
                rt::local!(
                    schedule = Schedule::construct(
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                        ),
                        0
                    )
                );
                rt::scoped!(
                    UniquePtrTestLoop,
                    loop1 = UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(
                        this as *mut SchedulerRPOTest,
                        schedule,
                        size
                    ))
                );
                rt::scoped!(
                    UniquePtrTestLoop,
                    loop2 = UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(
                        this as *mut SchedulerRPOTest,
                        schedule,
                        size
                    ))
                );
                let a = Schedule::start(schedule);
                let e = Schedule::end(schedule);
                Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
                Schedule::add_successor_for_testing(
                    schedule,
                    *(*loop1.arrow()).nodes.offset(exit as isize),
                    TestLoop::header(loop2.arrow()),
                );
                Schedule::add_successor_for_testing(schedule, *(*loop2.arrow()).nodes.offset(exit as isize), e);
                let order = Scheduler::compute_special_rpo(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                    schedule,
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"schedule.BasicBlockCount()".as_ptr(),
                        c"order->size()".as_ptr(),
                        &Schedule::basic_block_count(schedule),
                        &ZoneVector::<*mut BasicBlock>::size(order),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a_2 = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                375,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a_2);
                        }
                    }
                }
                SchedulerRPOTest::check_loop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop1.arrow()).nodes,
                    (*loop1.arrow()).count,
                );
                SchedulerRPOTest::check_loop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop2.arrow()).nodes,
                    (*loop2.arrow()).count,
                );
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_follow_n_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopFollowNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopFollowN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrSchedulerRPOTestLoopFollowNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopFollowNTest>>(
                    TestFactoryImplVtable::<SchedulerRPOTestLoopFollowNTest>::new_scheduler_rpo_test_loop_follow_n_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopFollowNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopFollowNTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopFollowNTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopFollowNTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopFollowNTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopFollowNTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopFollowNTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopFollowNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestLoopFollowNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopFollowNTestVtable {
        destroy: SchedulerRPOTestLoopFollowNTest::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopFollowNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopFollowNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestNestedLoopFollow1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestNestedLoopFollow1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop1 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 1))
        );
        rt::scoped!(
            UniquePtrTestLoop,
            loop2 =
                UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 1))
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let e = Schedule::end(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, b, TestLoop::header(loop1.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::header(loop1.arrow()), TestLoop::header(loop2.arrow()));
        Schedule::add_successor_for_testing(schedule, TestLoop::last(loop2.arrow()), c);
        Schedule::add_successor_for_testing(schedule, c, e);
        Schedule::add_successor_for_testing(schedule, c, b);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"schedule.BasicBlockCount()".as_ptr(),
                c"order->size()".as_ptr(),
                &Schedule::basic_block_count(schedule),
                &ZoneVector::<*mut BasicBlock>::size(order),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.arrow()).nodes,
            (*loop1.arrow()).count,
        );
        SchedulerRPOTest::check_loop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop2.arrow()).nodes,
            (*loop2.arrow()).count,
        );
        let mut loop3: [*mut BasicBlock; 4] = [b, *(*loop1.arrow()).nodes.add(0), *(*loop2.arrow()).nodes.add(0), c];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop3 as *mut *mut BasicBlock, 4);
    }
}

pub static SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_nested_loop_follow1_test_test_info() {
    *SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestNestedLoopFollow1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedLoopFollow1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrSchedulerRPOTestNestedLoopFollow1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestNestedLoopFollow1Test>>(TestFactoryImplVtable::<SchedulerRPOTestNestedLoopFollow1Test>::new_scheduler_rpo_test_nested_loop_follow1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestNestedLoopFollow1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestNestedLoopFollow1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestNestedLoopFollow1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestNestedLoopFollow1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestNestedLoopFollow1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestNestedLoopFollow1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestNestedLoopFollow1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestNestedLoopFollow1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestNestedLoopFollow1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestNestedLoopFollow1TestVtable {
        destroy: SchedulerRPOTestNestedLoopFollow1Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestNestedLoopFollow1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestNestedLoopFollow1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopBackedges1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopBackedges1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let size: i32 = 8;
        for i in 0..size {
            for j in 0..size {
                rt::local!(
                    schedule = Schedule::construct(
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                        ),
                        0
                    )
                );
                let a = Schedule::start(schedule);
                let e = Schedule::end(schedule);
                rt::scoped!(
                    UniquePtrTestLoop,
                    loop1 = UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(
                        this as *mut SchedulerRPOTest,
                        schedule,
                        size
                    ))
                );
                Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
                Schedule::add_successor_for_testing(schedule, TestLoop::last(loop1.arrow()), e);
                Schedule::add_successor_for_testing(
                    schedule,
                    *(*loop1.arrow()).nodes.offset(i as isize),
                    TestLoop::header(loop1.arrow()),
                );
                Schedule::add_successor_for_testing(schedule, *(*loop1.arrow()).nodes.offset(j as isize), e);
                let order = Scheduler::compute_special_rpo(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                    schedule,
                );
                SchedulerRPOTest::check_rpo_numbers(
                    this as *mut SchedulerRPOTest,
                    order,
                    Schedule::basic_block_count(schedule),
                    true,
                );
                SchedulerRPOTest::check_loop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop1.arrow()).nodes,
                    (*loop1.arrow()).count,
                );
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_backedges1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopBackedges1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopBackedges1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                410,
            ),
            UniquePtrSchedulerRPOTestLoopBackedges1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopBackedges1Test>>(TestFactoryImplVtable::<SchedulerRPOTestLoopBackedges1Test>::new_scheduler_rpo_test_loop_backedges1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopBackedges1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopBackedges1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopBackedges1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopBackedges1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopBackedges1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopBackedges1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopBackedges1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopBackedges1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestLoopBackedges1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopBackedges1TestVtable {
        destroy: SchedulerRPOTestLoopBackedges1Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopBackedges1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopBackedges1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopOutedges1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopOutedges1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let size: i32 = 8;
        for i in 0..size {
            for j in 0..size {
                rt::local!(
                    schedule = Schedule::construct(
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                        ),
                        0
                    )
                );
                let a = Schedule::start(schedule);
                let d = Schedule::new_basic_block(schedule);
                let e = Schedule::end(schedule);
                rt::scoped!(
                    UniquePtrTestLoop,
                    loop1 = UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(
                        this as *mut SchedulerRPOTest,
                        schedule,
                        size
                    ))
                );
                Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
                Schedule::add_successor_for_testing(schedule, TestLoop::last(loop1.arrow()), e);
                Schedule::add_successor_for_testing(
                    schedule,
                    *(*loop1.arrow()).nodes.offset(i as isize),
                    TestLoop::header(loop1.arrow()),
                );
                Schedule::add_successor_for_testing(schedule, *(*loop1.arrow()).nodes.offset(j as isize), d);
                Schedule::add_successor_for_testing(schedule, d, e);
                let order = Scheduler::compute_special_rpo(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                    schedule,
                );
                SchedulerRPOTest::check_rpo_numbers(
                    this as *mut SchedulerRPOTest,
                    order,
                    Schedule::basic_block_count(schedule),
                    true,
                );
                SchedulerRPOTest::check_loop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop1.arrow()).nodes,
                    (*loop1.arrow()).count,
                );
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_outedges1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopOutedges1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopOutedges1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                432,
            ),
            UniquePtrSchedulerRPOTestLoopOutedges1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopOutedges1Test>>(TestFactoryImplVtable::<SchedulerRPOTestLoopOutedges1Test>::new_scheduler_rpo_test_loop_outedges1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopOutedges1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopOutedges1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopOutedges1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopOutedges1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopOutedges1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopOutedges1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopOutedges1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopOutedges1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestLoopOutedges1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopOutedges1TestVtable {
        destroy: SchedulerRPOTestLoopOutedges1Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopOutedges1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopOutedges1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopOutedges2Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopOutedges2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let size: i32 = 8;
        for _ in 0..size {
            rt::local!(
                schedule = Schedule::construct(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    ),
                    0
                )
            );
            let a = Schedule::start(schedule);
            let e = Schedule::end(schedule);
            rt::scoped!(
                UniquePtrTestLoop,
                loop1 = UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(
                    this as *mut SchedulerRPOTest,
                    schedule,
                    size
                ))
            );
            Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
            Schedule::add_successor_for_testing(schedule, TestLoop::last(loop1.arrow()), e);
            for j in 0..size {
                let o = Schedule::new_basic_block(schedule);
                Schedule::add_successor_for_testing(schedule, *(*loop1.arrow()).nodes.offset(j as isize), o);
                Schedule::add_successor_for_testing(schedule, o, e);
            }
            let order = Scheduler::compute_special_rpo(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                schedule,
            );
            SchedulerRPOTest::check_rpo_numbers(
                this as *mut SchedulerRPOTest,
                order,
                Schedule::basic_block_count(schedule),
                true,
            );
            SchedulerRPOTest::check_loop(
                this as *mut SchedulerRPOTest,
                order,
                (*loop1.arrow()).nodes,
                (*loop1.arrow()).count,
            );
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_outedges2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopOutedges2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopOutedges2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                456,
            ),
            UniquePtrSchedulerRPOTestLoopOutedges2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopOutedges2Test>>(TestFactoryImplVtable::<SchedulerRPOTestLoopOutedges2Test>::new_scheduler_rpo_test_loop_outedges2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopOutedges2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopOutedges2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopOutedges2Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopOutedges2Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopOutedges2Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopOutedges2Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopOutedges2Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopOutedges2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestLoopOutedges2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopOutedges2TestVtable {
        destroy: SchedulerRPOTestLoopOutedges2Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopOutedges2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopOutedges2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopOutloops1Test {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopOutloops1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let size: i32 = 8;
        for _ in 0..size {
            rt::local!(
                schedule = Schedule::construct(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    ),
                    0
                )
            );
            let a = Schedule::start(schedule);
            let e = Schedule::end(schedule);
            rt::scoped!(
                UniquePtrTestLoop,
                loop1 = UniquePtrTestLoop::with_p(SchedulerRPOTest::create_loop(
                    this as *mut SchedulerRPOTest,
                    schedule,
                    size
                ))
            );
            Schedule::add_successor_for_testing(schedule, a, TestLoop::header(loop1.arrow()));
            Schedule::add_successor_for_testing(schedule, TestLoop::last(loop1.arrow()), e);
            let loop_n = rt::operator_new(rt::array_size::<*mut TestLoop>(size as usize, 0)) as *mut *mut TestLoop;
            for j in 0..size {
                *loop_n.offset(j as isize) = SchedulerRPOTest::create_loop(this as *mut SchedulerRPOTest, schedule, 2);
                Schedule::add_successor_for_testing(
                    schedule,
                    *(*loop1.arrow()).nodes.offset(j as isize),
                    TestLoop::header(*loop_n.offset(j as isize)),
                );
                Schedule::add_successor_for_testing(schedule, TestLoop::last(*loop_n.offset(j as isize)), e);
            }
            let order = Scheduler::compute_special_rpo(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                schedule,
            );
            SchedulerRPOTest::check_rpo_numbers(
                this as *mut SchedulerRPOTest,
                order,
                Schedule::basic_block_count(schedule),
                true,
            );
            SchedulerRPOTest::check_loop(
                this as *mut SchedulerRPOTest,
                order,
                (*loop1.arrow()).nodes,
                (*loop1.arrow()).count,
            );
            for j in 0..size {
                SchedulerRPOTest::check_loop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (**loop_n.offset(j as isize)).nodes,
                    (**loop_n.offset(j as isize)).count,
                );
                let p = *loop_n.offset(j as isize);
                if !p.is_null() {
                    TestLoop::destroy(p);
                    rt::operator_delete(p as *mut rt::c_void);
                }
            }
            if !loop_n.is_null() {
                rt::operator_delete(loop_n as *mut rt::c_void);
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_outloops1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopOutloops1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopOutloops1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                479,
            ),
            UniquePtrSchedulerRPOTestLoopOutloops1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopOutloops1Test>>(TestFactoryImplVtable::<SchedulerRPOTestLoopOutloops1Test>::new_scheduler_rpo_test_loop_outloops1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopOutloops1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopOutloops1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopOutloops1Test),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopOutloops1Test),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopOutloops1Test),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopOutloops1Test),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopOutloops1Test),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopOutloops1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestLoopOutloops1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopOutloops1TestVtable {
        destroy: SchedulerRPOTestLoopOutloops1Test::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopOutloops1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopOutloops1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopMultibackedgeTest {
    pub base: SchedulerRPOTest,
}

impl SchedulerRPOTestLoopMultibackedgeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let a = Schedule::start(schedule);
        let b = Schedule::new_basic_block(schedule);
        let c = Schedule::new_basic_block(schedule);
        let d = Schedule::new_basic_block(schedule);
        let e = Schedule::new_basic_block(schedule);
        Schedule::add_successor_for_testing(schedule, a, b);
        Schedule::add_successor_for_testing(schedule, b, c);
        Schedule::add_successor_for_testing(schedule, b, d);
        Schedule::add_successor_for_testing(schedule, b, e);
        Schedule::add_successor_for_testing(schedule, c, b);
        Schedule::add_successor_for_testing(schedule, d, b);
        Schedule::add_successor_for_testing(schedule, e, b);
        let order = Scheduler::compute_special_rpo(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            schedule,
        );
        SchedulerRPOTest::check_rpo_numbers(this as *mut SchedulerRPOTest, order, 5, true);
        let mut loop1: [*mut BasicBlock; 4] = [b, c, d, e];
        SchedulerRPOTest::check_loop(this as *mut SchedulerRPOTest, order, &raw mut loop1 as *mut *mut BasicBlock, 4);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_multibackedge_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerRPOTestLoopMultibackedgeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopMultibackedge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                508,
            ),
            UniquePtrSchedulerRPOTestLoopMultibackedgeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerRPOTestLoopMultibackedgeTest>>(TestFactoryImplVtable::<SchedulerRPOTestLoopMultibackedgeTest>::new_scheduler_rpo_test_loop_multibackedge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTestLoopMultibackedgeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerRPOTest::construct(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerRPOTest::destroy(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTestLoopMultibackedgeTestVtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTestLoopMultibackedgeTest),
    pub delete: unsafe fn(*mut SchedulerRPOTestLoopMultibackedgeTest),
    pub set_up: unsafe fn(*mut SchedulerRPOTestLoopMultibackedgeTest),
    pub tear_down: unsafe fn(*mut SchedulerRPOTestLoopMultibackedgeTest),
    pub test_body: unsafe fn(*mut SchedulerRPOTestLoopMultibackedgeTest),
    pub setup: unsafe fn(*mut SchedulerRPOTestLoopMultibackedgeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTestLoopMultibackedgeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTestLoopMultibackedgeTestVtable {
        destroy: SchedulerRPOTestLoopMultibackedgeTest::destroy,
        delete: |p0| unsafe {
            SchedulerRPOTestLoopMultibackedgeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerRPOTestLoopMultibackedgeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
