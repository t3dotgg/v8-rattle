// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/scheduler-rpo-unittest.cc

use std::ptr;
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
    UniquePtrSchedulerRPOTestSelfLoopTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_2, check_eq, check_ge, check_gt, check_lt, check_ne};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::copies::lib::tuple::TupleI32I32;
use crate::src::zone::zone_containers::BasicBlockVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_scheduler_rpo_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{any_of, expect_that_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest {
    pub base: TestWithZone,
}

rt::derives!(SchedulerRPOTest, base: TestWithZone);

impl SchedulerRPOTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLoop {
    pub count: i32,
    pub nodes: Ptr<Ptr<BasicBlock>>,
}

impl TestLoop {
    #[inline]
    pub unsafe fn header(&self) -> Ptr<BasicBlock> { *self.nodes.add(0) }

    #[inline]
    pub unsafe fn last(&self) -> Ptr<BasicBlock> { *self.nodes.offset(self.count.wrapping_sub(1) as isize) }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.nodes.is_null() {
            rt::operator_delete_array(self.nodes.cast::<rt::c_void>());
        }
    }
}

impl SchedulerRPOTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn check_rpo_numbers(&self, order: Ptr<BasicBlockVector>, expected: usize, loops_allowed: bool) {
        check!(expected == order.size(), c"expected == order->size()");
        for i in 0..order.size() as i32 {
            check!((*order.at_mut(i as usize)).rpo_number() == i, c"order->at(i)->rpo_number() == i");
            if !loops_allowed {
                check!((*order.at_mut(i as usize)).loop_end().is_null(), c"!order->at(i)->loop_end()");
                check!((*order.at_mut(i as usize)).loop_header().is_null(), c"!order->at(i)->loop_header()");
            }
        }
    }

    #[inline]
    pub unsafe fn check_loop(&self, order: Ptr<BasicBlockVector>, blocks: Ptr<Ptr<BasicBlock>>, body_size: i32) {
        let header = *blocks.add(0);
        let end = header.loop_end();
        check_2!(end, c"end");
        check_gt!(end.rpo_number(), 0, c"end->rpo_number() > 0");
        check_eq!(
            body_size,
            end.rpo_number().wrapping_sub(header.rpo_number()),
            c"body_size == end->rpo_number() - header->rpo_number()"
        );
        for i in 0..body_size {
            check_ge!(
                (*blocks.offset(i as isize)).rpo_number(),
                header.rpo_number(),
                c"blocks[i]->rpo_number() >= header->rpo_number()"
            );
            check_lt!(
                (*blocks.offset(i as isize)).rpo_number(),
                end.rpo_number(),
                c"blocks[i]->rpo_number() < end->rpo_number()"
            );
            check!(header.loop_contains(*blocks.offset(i as isize)), c"header->LoopContains(blocks[i])");
            check!(
                header.is_loop_header() || (*blocks.offset(i as isize)).loop_header() == header,
                c"header->IsLoopHeader() || blocks[i]->loop_header() == header"
            );
        }
        if header.rpo_number() > 0 {
            check_ne!(
                (*order.at_mut(header.rpo_number().wrapping_sub(1) as usize)).loop_header(),
                header,
                c"order->at(header->rpo_number() - 1)->loop_header() != header"
            );
        }
        if end.rpo_number() < order.size() as i32 {
            check_ne!(
                (*order.at_mut(end.rpo_number() as usize)).loop_header(),
                header,
                c"order->at(end->rpo_number())->loop_header() != header"
            );
        }
    }

    #[inline]
    pub unsafe fn create_loop(&self, schedule: Ptr<Schedule>, count: i32) -> Ptr<TestLoop> {
        let loop_ = rt::new_at(rt::operator_new(size_of::<TestLoop>()).cast::<TestLoop>(), rt::zeroed!(TestLoop));
        loop_.m().count = count;
        loop_.m().nodes = rt::operator_new_array(rt::array_size::<Ptr<BasicBlock>>(count as usize, 0)).cast();
        for i in 0..count {
            *loop_.nodes.offset(i as isize).m() = schedule.new_basic_block();
            if i > 0 {
                schedule
                    .add_successor_for_testing(*loop_.nodes.offset((i - 1) as isize), *loop_.nodes.offset(i as isize));
            }
        }
        schedule.add_successor_for_testing(*loop_.nodes.offset(count.wrapping_sub(1) as isize), *loop_.nodes.add(0));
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestVtable {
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
pub struct SchedulerRPOTestDegenerate1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestDegenerate1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestDegenerate1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 1, false);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"schedule.start()".p(), c"order->at(0)".p(), Ptr::to(&mut schedule.start()), order.at_mut(0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                    81,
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
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Degenerate1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    77,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                77,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                77,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestDegenerate1Test>(
                    TestFactoryImpl::<SchedulerRPOTestDegenerate1Test>::new_scheduler_rpo_test_degenerate1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestDegenerate1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_DEGENERATE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestDegenerate1TestVtable {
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
pub struct SchedulerRPOTestDegenerate2Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestDegenerate2Test, base: SchedulerRPOTest);

impl SchedulerRPOTestDegenerate2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        schedule.add_goto(schedule.start(), schedule.end());
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 2, false);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"schedule.start()".p(), c"order->at(0)".p(), Ptr::to(&mut schedule.start()), order.at_mut(0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                        90,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"schedule.end()".p(), c"order->at(1)".p(), Ptr::to(&mut schedule.end()), order.at_mut(1)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                    91,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCHEDULER_RPO_TEST_DEGENERATE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_degenerate2_test_test_info() {
    *SCHEDULER_RPO_TEST_DEGENERATE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Degenerate2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    84,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                84,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                84,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestDegenerate2Test>(
                    TestFactoryImpl::<SchedulerRPOTestDegenerate2Test>::new_scheduler_rpo_test_degenerate2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestDegenerate2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_DEGENERATE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestDegenerate2TestVtable {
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
pub struct SchedulerRPOTestLineTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLineTest, base: SchedulerRPOTest);

impl SchedulerRPOTestLineTest {
    pub unsafe fn test_body(&self) {
        for i in 0..10i32 {
            rt::local!(schedule = Schedule::construct(self.zone(), 0));
            let mut last = schedule.start();
            for _ in 0..i {
                let block = schedule.new_basic_block();
                block.set_deferred((i & 1) != 0);
                schedule.add_goto(last, block);
                last = block;
            }
            let order = Scheduler::compute_special_rpo(self.zone(), schedule);
            self.check_rpo_numbers(order, (1 + i) as usize, false);
            let mut j: usize = 0;
            while j < schedule.basic_block_count() {
                let block = schedule.get_block_by_id(BasicBlockId::from_size(j));
                if block.rpo_number() >= 0 && block.successor_count() == 1 {
                    expect_eq_2!(
                        Ptr::to(&mut block.rpo_number().wrapping_add(1)),
                        Ptr::to(&mut block.successor_at(0).rpo_number()),
                        i32,
                        i32,
                        c"block->rpo_number() + 1",
                        c"block->SuccessorAt(0)->rpo_number()",
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
                        111
                    );
                }
                j += 1;
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LINE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_line_test_test_info() {
    *SCHEDULER_RPO_TEST_LINE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Line".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    94,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                94,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                94,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLineTest>(TestFactoryImpl::<
                    SchedulerRPOTestLineTest,
                >::new_scheduler_rpo_test_line_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLineTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LINE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestLineTestVtable {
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
pub struct SchedulerRPOTestSelfLoopTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestSelfLoopTest, base: SchedulerRPOTest);

impl SchedulerRPOTestSelfLoopTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        schedule.add_successor_for_testing(schedule.start(), schedule.start());
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 1, true);
        let mut loop_: [Ptr<BasicBlock>; 1] = [schedule.start()];
        self.check_loop(order, loop_.p().cast(), 1);
    }
}

pub static SCHEDULER_RPO_TEST_SELF_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_self_loop_test_test_info() {
    *SCHEDULER_RPO_TEST_SELF_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SelfLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    117,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                117,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                117,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestSelfLoopTest>(
                    TestFactoryImpl::<SchedulerRPOTestSelfLoopTest>::new_scheduler_rpo_test_self_loop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestSelfLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_SELF_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestSelfLoopTestVtable {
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
pub struct SchedulerRPOTestEntryLoopTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestEntryLoopTest, base: SchedulerRPOTest);

impl SchedulerRPOTestEntryLoopTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let body = schedule.new_basic_block();
        schedule.add_successor_for_testing(schedule.start(), body);
        schedule.add_successor_for_testing(body, schedule.start());
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 2, true);
        let mut loop_: [Ptr<BasicBlock>; 2] = [schedule.start(), body];
        self.check_loop(order, loop_.p().cast(), 2);
    }
}

pub static SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_entry_loop_test_test_info() {
    *SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EntryLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    126,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                126,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                126,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestEntryLoopTest>(
                    TestFactoryImpl::<SchedulerRPOTestEntryLoopTest>::new_scheduler_rpo_test_entry_loop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestEntryLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_ENTRY_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestEntryLoopTestVtable {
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
pub struct SchedulerRPOTestEndLoopTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestEndLoopTest, base: SchedulerRPOTest);

impl SchedulerRPOTestEndLoopTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 2)));
        schedule.add_successor_for_testing(schedule.start(), loop1.header());
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 3, true);
        self.check_loop(order, loop1.nodes, loop1.count);
    }
}

pub static SCHEDULER_RPO_TEST_END_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_end_loop_test_test_info() {
    *SCHEDULER_RPO_TEST_END_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EndLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    137,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                137,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                137,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestEndLoopTest>(
                    TestFactoryImpl::<SchedulerRPOTestEndLoopTest>::new_scheduler_rpo_test_end_loop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestEndLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_END_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestEndLoopTestVtable {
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
pub struct SchedulerRPOTestEndLoopNestedTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestEndLoopNestedTest, base: SchedulerRPOTest);

impl SchedulerRPOTestEndLoopNestedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 2)));
        schedule.add_successor_for_testing(schedule.start(), loop1.header());
        schedule.add_successor_for_testing(loop1.last(), schedule.start());
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 3, true);
        self.check_loop(order, loop1.nodes, loop1.count);
    }
}

pub static SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_end_loop_nested_test_test_info() {
    *SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EndLoopNested".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    146,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                146,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                146,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestEndLoopNestedTest>(
                    TestFactoryImpl::<SchedulerRPOTestEndLoopNestedTest>::new_scheduler_rpo_test_end_loop_nested_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestEndLoopNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_END_LOOP_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestEndLoopNestedTestVtable {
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
pub struct SchedulerRPOTestDiamondTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestDiamondTest, base: SchedulerRPOTest);

impl SchedulerRPOTestDiamondTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let d = schedule.end();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(a, c);
        schedule.add_successor_for_testing(b, d);
        schedule.add_successor_for_testing(c, d);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 4, false);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut a.rpo_number()),
            i32,
            i32,
            c"0",
            c"A->rpo_number()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            172
        );
        expect_that_2!(
            Ptr::to(&mut b.rpo_number()),
            any_of::<_, TupleI32I32>(1, 2),
            i32,
            c"B->rpo_number()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            173
        );
        expect_that_2!(
            Ptr::to(&mut c.rpo_number()),
            any_of::<_, TupleI32I32>(1, 2),
            i32,
            c"C->rpo_number()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            174
        );
        expect_eq_2!(
            Ptr::to(&mut 3),
            Ptr::to(&mut d.rpo_number()),
            i32,
            i32,
            c"3",
            c"D->rpo_number()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            175
        );
    }
}

pub static SCHEDULER_RPO_TEST_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_diamond_test_test_info() {
    *SCHEDULER_RPO_TEST_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Diamond".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    156,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                156,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                156,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestDiamondTest>(
                    TestFactoryImpl::<SchedulerRPOTestDiamondTest>::new_scheduler_rpo_test_diamond_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestDiamondTestVtable {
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
pub struct SchedulerRPOTestLoop1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoop1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoop1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let d = schedule.end();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(b, c);
        schedule.add_successor_for_testing(c, b);
        schedule.add_successor_for_testing(c, d);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 4, true);
        let mut loop_: [Ptr<BasicBlock>; 2] = [b, c];
        self.check_loop(order, loop_.p().cast(), 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Loop1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    178,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                178,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                178,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoop1Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoop1Test>::new_scheduler_rpo_test_loop1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoop1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestLoop1TestVtable {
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
pub struct SchedulerRPOTestLoop2Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoop2Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoop2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let d = schedule.end();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(b, c);
        schedule.add_successor_for_testing(c, b);
        schedule.add_successor_for_testing(b, d);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 4, true);
        let mut loop_: [Ptr<BasicBlock>; 2] = [b, c];
        self.check_loop(order, loop_.p().cast(), 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Loop2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    197,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                197,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                197,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoop2Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoop2Test>::new_scheduler_rpo_test_loop2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoop2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestLoop2TestVtable {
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
pub struct SchedulerRPOTestLoopNTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopNTest, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopNTest {
    pub unsafe fn test_body(&self) {
        for i in 0..11i32 {
            rt::local!(schedule = Schedule::construct(self.zone(), 0));
            let a = schedule.start();
            let b = schedule.new_basic_block();
            let c = schedule.new_basic_block();
            let d = schedule.new_basic_block();
            let e = schedule.new_basic_block();
            let f = schedule.new_basic_block();
            let g = schedule.end();
            schedule.add_successor_for_testing(a, b);
            schedule.add_successor_for_testing(b, c);
            schedule.add_successor_for_testing(c, d);
            schedule.add_successor_for_testing(d, e);
            schedule.add_successor_for_testing(e, f);
            schedule.add_successor_for_testing(f, b);
            schedule.add_successor_for_testing(b, g);
            // Throw in extra backedges from time to time.
            if i == 1 {
                schedule.add_successor_for_testing(b, b);
            }
            if i == 2 {
                schedule.add_successor_for_testing(c, b);
            }
            if i == 3 {
                schedule.add_successor_for_testing(d, b);
            }
            if i == 4 {
                schedule.add_successor_for_testing(e, b);
            }
            if i == 5 {
                schedule.add_successor_for_testing(f, b);
            }
            // Throw in extra loop exits from time to time.
            if i == 6 {
                schedule.add_successor_for_testing(b, g);
            }
            if i == 7 {
                schedule.add_successor_for_testing(c, g);
            }
            if i == 8 {
                schedule.add_successor_for_testing(d, g);
            }
            if i == 9 {
                schedule.add_successor_for_testing(e, g);
            }
            if i == 10 {
                schedule.add_successor_for_testing(f, g);
            }
            let order = Scheduler::compute_special_rpo(self.zone(), schedule);
            self.check_rpo_numbers(order, 7, true);
            let mut loop_: [Ptr<BasicBlock>; 5] = [b, c, d, e, f];
            self.check_loop(order, loop_.p().cast(), 5);
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_n_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopN".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    216,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                216,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                216,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopNTest>(
                    TestFactoryImpl::<SchedulerRPOTestLoopNTest>::new_scheduler_rpo_test_loop_n_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestLoopNTestVtable {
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
pub struct SchedulerRPOTestLoopNest1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopNest1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopNest1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let d = schedule.new_basic_block();
        let e = schedule.new_basic_block();
        let f = schedule.end();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(b, c);
        schedule.add_successor_for_testing(c, d);
        schedule.add_successor_for_testing(d, c);
        schedule.add_successor_for_testing(d, e);
        schedule.add_successor_for_testing(e, b);
        schedule.add_successor_for_testing(e, f);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 6, true);
        let mut loop1: [Ptr<BasicBlock>; 4] = [b, c, d, e];
        self.check_loop(order, loop1.p().cast(), 4);
        let mut loop2: [Ptr<BasicBlock>; 2] = [c, d];
        self.check_loop(order, loop2.p().cast(), 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_nest1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopNest1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    256,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                256,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                256,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopNest1Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopNest1Test>::new_scheduler_rpo_test_loop_nest1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopNest1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_NEST1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestLoopNest1TestVtable {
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
pub struct SchedulerRPOTestLoopNest2Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopNest2Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopNest2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let d = schedule.new_basic_block();
        let e = schedule.new_basic_block();
        let f = schedule.new_basic_block();
        let g = schedule.new_basic_block();
        let h = schedule.end();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(b, c);
        schedule.add_successor_for_testing(c, d);
        schedule.add_successor_for_testing(d, e);
        schedule.add_successor_for_testing(e, f);
        schedule.add_successor_for_testing(f, g);
        schedule.add_successor_for_testing(g, h);
        schedule.add_successor_for_testing(e, d);
        schedule.add_successor_for_testing(f, c);
        schedule.add_successor_for_testing(g, b);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 8, true);
        let mut loop1: [Ptr<BasicBlock>; 6] = [b, c, d, e, f, g];
        self.check_loop(order, loop1.p().cast(), 6);
        let mut loop2: [Ptr<BasicBlock>; 4] = [c, d, e, f];
        self.check_loop(order, loop2.p().cast(), 4);
        let mut loop3: [Ptr<BasicBlock>; 2] = [d, e];
        self.check_loop(order, loop3.p().cast(), 2);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_nest2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopNest2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    283,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                283,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                283,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopNest2Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopNest2Test>::new_scheduler_rpo_test_loop_nest2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopNest2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_NEST2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerRPOTestLoopNest2TestVtable {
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
pub struct SchedulerRPOTestLoopFollow1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopFollow1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopFollow1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 1)));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop2 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 1)));
        let a = schedule.start();
        let e = schedule.end();
        schedule.add_successor_for_testing(a, loop1.header());
        schedule.add_successor_for_testing(loop1.header(), loop2.header());
        schedule.add_successor_for_testing(loop2.last(), e);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        expect_eq!(
            Ptr::to(&mut schedule.basic_block_count()),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"schedule.BasicBlockCount()",
            c"order->size()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            334
        );
        self.check_loop(order, loop1.nodes, loop1.count);
        self.check_loop(order, loop2.nodes, loop2.count);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_follow1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopFollow1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    319,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                319,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                319,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopFollow1Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopFollow1Test>::new_scheduler_rpo_test_loop_follow1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopFollow1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_FOLLOW1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopFollow1TestVtable {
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
pub struct SchedulerRPOTestLoopFollow2Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopFollow2Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopFollow2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 1)));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop2 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 1)));
        let a = schedule.start();
        let s = schedule.new_basic_block();
        let e = schedule.end();
        schedule.add_successor_for_testing(a, loop1.header());
        schedule.add_successor_for_testing(loop1.header(), s);
        schedule.add_successor_for_testing(s, loop2.header());
        schedule.add_successor_for_testing(loop2.last(), e);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        expect_eq!(
            Ptr::to(&mut schedule.basic_block_count()),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"schedule.BasicBlockCount()",
            c"order->size()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            356
        );
        self.check_loop(order, loop1.nodes, loop1.count);
        self.check_loop(order, loop2.nodes, loop2.count);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_follow2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopFollow2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    339,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                339,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                339,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopFollow2Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopFollow2Test>::new_scheduler_rpo_test_loop_follow2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopFollow2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_FOLLOW2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopFollow2TestVtable {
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
pub struct SchedulerRPOTestLoopFollowNTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopFollowNTest, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopFollowNTest {
    pub unsafe fn test_body(&self) {
        for size in 1..5i32 {
            for exit in 0..size {
                rt::local!(schedule = Schedule::construct(self.zone(), 0));
                rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, size)));
                rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop2 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, size)));
                let a = schedule.start();
                let e = schedule.end();
                schedule.add_successor_for_testing(a, loop1.header());
                schedule.add_successor_for_testing(*loop1.nodes.offset(exit as isize), loop2.header());
                schedule.add_successor_for_testing(*loop2.nodes.offset(exit as isize), e);
                let order = Scheduler::compute_special_rpo(self.zone(), schedule);
                expect_eq!(
                    Ptr::to(&mut schedule.basic_block_count()),
                    Ptr::to(&mut order.size()),
                    usize,
                    usize,
                    c"schedule.BasicBlockCount()",
                    c"order->size()",
                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
                    375
                );
                self.check_loop(order, loop1.nodes, loop1.count);
                self.check_loop(order, loop2.nodes, loop2.count);
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_follow_n_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopFollowN".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    361,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                361,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                361,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopFollowNTest>(
                    TestFactoryImpl::<SchedulerRPOTestLoopFollowNTest>::new_scheduler_rpo_test_loop_follow_n_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopFollowNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_FOLLOW_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopFollowNTestVtable {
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
pub struct SchedulerRPOTestNestedLoopFollow1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestNestedLoopFollow1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestNestedLoopFollow1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 1)));
        rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop2 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, 1)));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let e = schedule.end();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(b, loop1.header());
        schedule.add_successor_for_testing(loop1.header(), loop2.header());
        schedule.add_successor_for_testing(loop2.last(), c);
        schedule.add_successor_for_testing(c, e);
        schedule.add_successor_for_testing(c, b);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        expect_eq!(
            Ptr::to(&mut schedule.basic_block_count()),
            Ptr::to(&mut order.size()),
            usize,
            usize,
            c"schedule.BasicBlockCount()",
            c"order->size()",
            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc",
            402
        );
        self.check_loop(order, loop1.nodes, loop1.count);
        self.check_loop(order, loop2.nodes, loop2.count);
        let mut loop3: [Ptr<BasicBlock>; 4] = [b, *loop1.nodes.add(0), *loop2.nodes.add(0), c];
        self.check_loop(order, loop3.p().cast(), 4);
    }
}

pub static SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_nested_loop_follow1_test_test_info() {
    *SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedLoopFollow1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 382)).0), get_type_id_scheduler_rpo_test(), SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(), 382), SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(), 382), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestNestedLoopFollow1Test>(TestFactoryImpl::<SchedulerRPOTestNestedLoopFollow1Test>::new_scheduler_rpo_test_nested_loop_follow1_test())).0).release().cast())
    };
}

impl SchedulerRPOTestNestedLoopFollow1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_RPO_TEST_NESTED_LOOP_FOLLOW1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestNestedLoopFollow1TestVtable {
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
pub struct SchedulerRPOTestLoopBackedges1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopBackedges1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopBackedges1Test {
    pub unsafe fn test_body(&self) {
        let size: i32 = 8;
        for i in 0..size {
            for j in 0..size {
                rt::local!(schedule = Schedule::construct(self.zone(), 0));
                let a = schedule.start();
                let e = schedule.end();
                rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, size)));
                schedule.add_successor_for_testing(a, loop1.header());
                schedule.add_successor_for_testing(loop1.last(), e);
                schedule.add_successor_for_testing(*loop1.nodes.offset(i as isize), loop1.header());
                schedule.add_successor_for_testing(*loop1.nodes.offset(j as isize), e);
                let order = Scheduler::compute_special_rpo(self.zone(), schedule);
                self.check_rpo_numbers(order, schedule.basic_block_count(), true);
                self.check_loop(order, loop1.nodes, loop1.count);
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_backedges1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopBackedges1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    410,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                410,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                410,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopBackedges1Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopBackedges1Test>::new_scheduler_rpo_test_loop_backedges1_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopBackedges1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_BACKEDGES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopBackedges1TestVtable {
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
pub struct SchedulerRPOTestLoopOutedges1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopOutedges1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopOutedges1Test {
    pub unsafe fn test_body(&self) {
        let size: i32 = 8;
        for i in 0..size {
            for j in 0..size {
                rt::local!(schedule = Schedule::construct(self.zone(), 0));
                let a = schedule.start();
                let d = schedule.new_basic_block();
                let e = schedule.end();
                rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, size)));
                schedule.add_successor_for_testing(a, loop1.header());
                schedule.add_successor_for_testing(loop1.last(), e);
                schedule.add_successor_for_testing(*loop1.nodes.offset(i as isize), loop1.header());
                schedule.add_successor_for_testing(*loop1.nodes.offset(j as isize), d);
                schedule.add_successor_for_testing(d, e);
                let order = Scheduler::compute_special_rpo(self.zone(), schedule);
                self.check_rpo_numbers(order, schedule.basic_block_count(), true);
                self.check_loop(order, loop1.nodes, loop1.count);
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_outedges1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopOutedges1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    432,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                432,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                432,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopOutedges1Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopOutedges1Test>::new_scheduler_rpo_test_loop_outedges1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopOutedges1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_OUTEDGES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopOutedges1TestVtable {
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
pub struct SchedulerRPOTestLoopOutedges2Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopOutedges2Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopOutedges2Test {
    pub unsafe fn test_body(&self) {
        let size: i32 = 8;
        for _ in 0..size {
            rt::local!(schedule = Schedule::construct(self.zone(), 0));
            let a = schedule.start();
            let e = schedule.end();
            rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, size)));
            schedule.add_successor_for_testing(a, loop1.header());
            schedule.add_successor_for_testing(loop1.last(), e);
            for j in 0..size {
                let o = schedule.new_basic_block();
                schedule.add_successor_for_testing(*loop1.nodes.offset(j as isize), o);
                schedule.add_successor_for_testing(o, e);
            }
            let order = Scheduler::compute_special_rpo(self.zone(), schedule);
            self.check_rpo_numbers(order, schedule.basic_block_count(), true);
            self.check_loop(order, loop1.nodes, loop1.count);
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_outedges2_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopOutedges2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    456,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                456,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                456,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopOutedges2Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopOutedges2Test>::new_scheduler_rpo_test_loop_outedges2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopOutedges2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_OUTEDGES2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopOutedges2TestVtable {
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
pub struct SchedulerRPOTestLoopOutloops1Test {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopOutloops1Test, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopOutloops1Test {
    pub unsafe fn test_body(&self) {
        let size: i32 = 8;
        for _ in 0..size {
            rt::local!(schedule = Schedule::construct(self.zone(), 0));
            let a = schedule.start();
            let e = schedule.end();
            rt::scoped!(unique_ptr<TestLoop, default_delete<TestLoop>>, loop1 = unique_ptr::<TestLoop, default_delete<TestLoop>>::with_ptr(self.create_loop(schedule, size)));
            schedule.add_successor_for_testing(a, loop1.header());
            schedule.add_successor_for_testing(loop1.last(), e);
            let loop_n =
                rt::operator_new_array(rt::array_size::<Ptr<TestLoop>>(size as usize, 0)).cast::<Ptr<TestLoop>>();
            for j in 0..size {
                *loop_n.offset(j as isize).m() = self.create_loop(schedule, 2);
                schedule
                    .add_successor_for_testing(*loop1.nodes.offset(j as isize), (*loop_n.offset(j as isize)).header());
                schedule.add_successor_for_testing((*loop_n.offset(j as isize)).last(), e);
            }
            let order = Scheduler::compute_special_rpo(self.zone(), schedule);
            self.check_rpo_numbers(order, schedule.basic_block_count(), true);
            self.check_loop(order, loop1.nodes, loop1.count);
            for j in 0..size {
                self.check_loop(order, (*loop_n.offset(j as isize)).nodes, (*loop_n.offset(j as isize)).count);
                let p = *loop_n.offset(j as isize);
                if !p.is_null() {
                    p.destroy();
                    rt::operator_delete(p.cast::<rt::c_void>());
                }
            }
            if !loop_n.is_null() {
                rt::operator_delete_array(loop_n.cast::<rt::c_void>());
            }
        }
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_outloops1_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopOutloops1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    479,
                ))
                .0,
            ),
            get_type_id_scheduler_rpo_test(),
            SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                479,
            ),
            SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(),
                479,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopOutloops1Test>(
                    TestFactoryImpl::<SchedulerRPOTestLoopOutloops1Test>::new_scheduler_rpo_test_loop_outloops1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerRPOTestLoopOutloops1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_OUTLOOPS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopOutloops1TestVtable {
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
pub struct SchedulerRPOTestLoopMultibackedgeTest {
    pub base: SchedulerRPOTest,
}

rt::derives!(SchedulerRPOTestLoopMultibackedgeTest, base: SchedulerRPOTest);

impl SchedulerRPOTestLoopMultibackedgeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let a = schedule.start();
        let b = schedule.new_basic_block();
        let c = schedule.new_basic_block();
        let d = schedule.new_basic_block();
        let e = schedule.new_basic_block();
        schedule.add_successor_for_testing(a, b);
        schedule.add_successor_for_testing(b, c);
        schedule.add_successor_for_testing(b, d);
        schedule.add_successor_for_testing(b, e);
        schedule.add_successor_for_testing(c, b);
        schedule.add_successor_for_testing(d, b);
        schedule.add_successor_for_testing(e, b);
        let order = Scheduler::compute_special_rpo(self.zone(), schedule);
        self.check_rpo_numbers(order, 5, true);
        let mut loop1: [Ptr<BasicBlock>; 4] = [b, c, d, e];
        self.check_loop(order, loop1.p().cast(), 4);
    }
}

pub static SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_rpo_test_loop_multibackedge_test_test_info() {
    *SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerRPOTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopMultibackedge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 508)).0), get_type_id_scheduler_rpo_test(), SuiteApiResolver::<SchedulerRPOTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(), 508), SuiteApiResolver::<SchedulerRPOTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".p(), 508), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerRPOTestLoopMultibackedgeTest>(TestFactoryImpl::<SchedulerRPOTestLoopMultibackedgeTest>::new_scheduler_rpo_test_loop_multibackedge_test())).0).release().cast())
    };
}

impl SchedulerRPOTestLoopMultibackedgeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerRPOTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_RPO_TEST_LOOP_MULTIBACKEDGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerRPOTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerRPOTestLoopMultibackedgeTestVtable {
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
