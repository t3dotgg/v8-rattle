// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/scheduler-rpo-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpGTImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::zone::zone_containers::internal_ZoneVector_BasicBlock_ptr_6b328;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_046b_712_0046b, __Cr_make_unique_2898_712_d2898, __Cr_make_unique_2935_712_02935,
    __Cr_make_unique_2ea1_712_22ea1, __Cr_unique_ptr_1d34_a1d34, __Cr_unique_ptr_67e8_367e8,
    __Cr_unique_ptr_8fa4_58fa4, __Cr_unique_ptr_997f_9997f, make_unique_11a7, make_unique_2876, make_unique_2a09,
    make_unique_2ce2, make_unique_319c, make_unique_3b69, make_unique_84b2, make_unique_90ce, make_unique_9c65,
    make_unique_9d5a, make_unique_af40, make_unique_c0a3, make_unique_c259, make_unique_dad2, make_unique_dd53,
    make_unique_e87d, make_unique_e958, make_unique_f983, unique_ptr_124e, unique_ptr_1848, unique_ptr_1a9f,
    unique_ptr_2bd3, unique_ptr_315b, unique_ptr_5791, unique_ptr_5b3d, unique_ptr_73c8, unique_ptr_8c27,
    unique_ptr_9acb, unique_ptr_TestLoop, unique_ptr_a260, unique_ptr_a29d, unique_ptr_af9e, unique_ptr_b89a,
    unique_ptr_be30, unique_ptr_d791, unique_ptr_df83, unique_ptr_ee75,
};
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_BasicBlock_ptr_BasicBlock_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOf_i32_i32, MakePredicateFormatterFromMatcher_750e, PredicateFormatterFromMatcher_2e3d,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_SchedulerRPOTest, SuiteApiResolver_SchedulerRPOTest,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest),
    pub delete: unsafe fn(*mut SchedulerRPOTest),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest),
    pub Setup: unsafe fn(*mut SchedulerRPOTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_vtable {
        destroy: SchedulerRPOTest::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const SchedulerRPOTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn CheckRPONumbers(
        this: *mut Self,
        order: *mut internal_ZoneVector_BasicBlock_ptr_6b328,
        expected: usize,
        loops_allowed: bool,
    ) {
        rt::check!(
            expected == internal_ZoneVector_BasicBlock_ptr_6b328::size(order),
            V8_Fatal,
            c"expected == order->size()"
        );
        for i in 0..internal_ZoneVector_BasicBlock_ptr_6b328::size(order) as i32 {
            rt::check!(
                BasicBlock::rpo_number(*internal_ZoneVector_BasicBlock_ptr_6b328::at(order, i as usize)) == i,
                V8_Fatal,
                c"order->at(i)->rpo_number() == i"
            );
            if !loops_allowed {
                rt::check!(
                    BasicBlock::loop_end(*internal_ZoneVector_BasicBlock_ptr_6b328::at(order, i as usize)).is_null(),
                    V8_Fatal,
                    c"!order->at(i)->loop_end()"
                );
                rt::check!(
                    BasicBlock::loop_header(*internal_ZoneVector_BasicBlock_ptr_6b328::at(order, i as usize)).is_null(),
                    V8_Fatal,
                    c"!order->at(i)->loop_header()"
                );
            }
        }
    }

    #[inline]
    pub unsafe fn CheckLoop(
        this: *mut Self,
        order: *mut internal_ZoneVector_BasicBlock_ptr_6b328,
        blocks: *mut *mut BasicBlock,
        body_size: i32,
    ) {
        let header = *blocks.add(0);
        let end = BasicBlock::loop_end(header);
        rt::check!(!end.is_null(), V8_Fatal, c"end");
        let _cmp = CmpGTImpl_i32_i32(BasicBlock::rpo_number(end), 0);
        rt::check!(_cmp, V8_Fatal, c"end->rpo_number() > 0");
        let _cmp =
            CmpEQImpl_i32_i32(body_size, BasicBlock::rpo_number(end).wrapping_sub(BasicBlock::rpo_number(header)));
        rt::check!(_cmp, V8_Fatal, c"body_size == end->rpo_number() - header->rpo_number()");
        for i in 0..body_size {
            let _cmp =
                CmpGEImpl_i32_i32(BasicBlock::rpo_number(*blocks.offset(i as isize)), BasicBlock::rpo_number(header));
            rt::check!(_cmp, V8_Fatal, c"blocks[i]->rpo_number() >= header->rpo_number()");
            let _cmp =
                CmpLTImpl_i32_i32(BasicBlock::rpo_number(*blocks.offset(i as isize)), BasicBlock::rpo_number(end));
            rt::check!(_cmp, V8_Fatal, c"blocks[i]->rpo_number() < end->rpo_number()");
            rt::check!(
                BasicBlock::LoopContains(header, *blocks.offset(i as isize)),
                V8_Fatal,
                c"header->LoopContains(blocks[i])"
            );
            rt::check!(
                BasicBlock::IsLoopHeader(header) || BasicBlock::loop_header(*blocks.offset(i as isize)) == header,
                V8_Fatal,
                c"header->IsLoopHeader() || blocks[i]->loop_header() == header"
            );
        }
        if BasicBlock::rpo_number(header) > 0 {
            let _cmp = CmpNEImpl_BasicBlock_ptr_BasicBlock_ptr(
                BasicBlock::loop_header(*internal_ZoneVector_BasicBlock_ptr_6b328::at(
                    order,
                    BasicBlock::rpo_number(header).wrapping_sub(1) as usize,
                )),
                header,
            );
            rt::check!(_cmp, V8_Fatal, c"order->at(header->rpo_number() - 1)->loop_header() != header");
        }
        if BasicBlock::rpo_number(end) < internal_ZoneVector_BasicBlock_ptr_6b328::size(order) as i32 {
            let _cmp = CmpNEImpl_BasicBlock_ptr_BasicBlock_ptr(
                BasicBlock::loop_header(*internal_ZoneVector_BasicBlock_ptr_6b328::at(
                    order,
                    BasicBlock::rpo_number(end) as usize,
                )),
                header,
            );
            rt::check!(_cmp, V8_Fatal, c"order->at(end->rpo_number())->loop_header() != header");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_TestLoop {
    pub count: i32,
    pub nodes: *mut *mut BasicBlock,
}

impl SchedulerRPOTest_TestLoop {
    #[inline]
    pub unsafe fn header(this: *mut Self) -> *mut BasicBlock { *(*this).nodes.add(0) }

    #[inline]
    pub unsafe fn last(this: *mut Self) -> *mut BasicBlock {
        *(*this).nodes.offset((*this).count.wrapping_sub(1) as isize)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).nodes.is_null() {
            rt::operator_delete((*this).nodes as *mut rt::c_void);
        }
    }
}

impl SchedulerRPOTest {
    #[inline]
    pub unsafe fn CreateLoop(this: *mut Self, schedule: *mut Schedule, count: i32) -> *mut SchedulerRPOTest_TestLoop {
        let loop_: *mut SchedulerRPOTest_TestLoop = rt::new_at(
            rt::operator_new(size_of::<SchedulerRPOTest_TestLoop>()) as *mut SchedulerRPOTest_TestLoop,
            rt::zeroed!(SchedulerRPOTest_TestLoop),
        );
        (*loop_).count = count;
        (*loop_).nodes = rt::operator_new(rt::array_size::<*mut BasicBlock>(count as usize, 0)) as *mut *mut BasicBlock;
        for i in 0..count {
            *(*loop_).nodes.offset(i as isize) = Schedule::NewBasicBlock(schedule);
            if i > 0 {
                Schedule::AddSuccessorForTesting(
                    schedule,
                    *(*loop_).nodes.offset(i.wrapping_sub(1) as isize),
                    *(*loop_).nodes.offset(i as isize),
                );
            }
        }
        Schedule::AddSuccessorForTesting(
            schedule,
            *(*loop_).nodes.offset(count.wrapping_sub(1) as isize),
            *(*loop_).nodes.add(0),
        );
        loop_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Degenerate1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Degenerate1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_Degenerate1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_Degenerate1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_Degenerate1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_Degenerate1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_Degenerate1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_Degenerate1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_Degenerate1_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTest_Degenerate1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_Degenerate1_Test_vtable {
        destroy: SchedulerRPOTest_Degenerate1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_Degenerate1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_Degenerate1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_Degenerate1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_Degenerate1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 1, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_BasicBlock_ptr_BasicBlock_ptr_i8_ptr_i8_ptr_BasicBlock_ptr_ref_BasicBlock_ptr_0de03(&raw mut gtest_ar, c"schedule.start()".as_ptr(), c"order->at(0)".as_ptr(), &Schedule::start(&raw mut schedule), internal_ZoneVector_BasicBlock_ptr_6b328::at(order, 0));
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SchedulerRPOTest_Degenerate1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_Degenerate1_Test_test_info_() {
    *SchedulerRPOTest_Degenerate1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af9e);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Degenerate1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_af9e::release({
                *t_4.p() = make_unique_c0a3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_Degenerate1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Degenerate2_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Degenerate2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_Degenerate2_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_Degenerate2_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_Degenerate2_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_Degenerate2_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_Degenerate2_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_Degenerate2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_Degenerate2_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTest_Degenerate2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_Degenerate2_Test_vtable {
        destroy: SchedulerRPOTest_Degenerate2_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_Degenerate2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_Degenerate2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_Degenerate2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_Degenerate2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        Schedule::AddGoto(&raw mut schedule, Schedule::start(&raw mut schedule), Schedule::end(&raw mut schedule));
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 2, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_BasicBlock_ptr_BasicBlock_ptr_i8_ptr_i8_ptr_BasicBlock_ptr_ref_BasicBlock_ptr_0de03(&raw mut gtest_ar, c"schedule.start()".as_ptr(), c"order->at(0)".as_ptr(), &Schedule::start(&raw mut schedule), internal_ZoneVector_BasicBlock_ptr_6b328::at(order, 0));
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_BasicBlock_ptr_BasicBlock_ptr_i8_ptr_i8_ptr_BasicBlock_ptr_ref_BasicBlock_ptr_0de03(&raw mut gtest_ar, c"schedule.end()".as_ptr(), c"order->at(1)".as_ptr(), &Schedule::end(&raw mut schedule), internal_ZoneVector_BasicBlock_ptr_6b328::at(order, 1));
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SchedulerRPOTest_Degenerate2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_Degenerate2_Test_test_info_() {
    *SchedulerRPOTest_Degenerate2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a29d);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Degenerate2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_a29d::release({
                *t_4.p() = make_unique_af40();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_Degenerate2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Line_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Line_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_Line_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_Line_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_Line_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_Line_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_Line_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_Line_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_Line_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_Line_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_Line_Test_vtable {
            destroy: SchedulerRPOTest_Line_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_Line_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_Line_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_Line_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerRPOTest_Line_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..10i32 {
            let mut schedule = rt::room!(Schedule);
            Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
            let mut last = Schedule::start(&raw mut schedule);
            for _ in 0..i {
                let block = Schedule::NewBasicBlock(&raw mut schedule);
                BasicBlock::set_deferred(block, (i & 1) != 0);
                Schedule::AddGoto(&raw mut schedule, last, block);
                last = block;
            }
            let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
            SchedulerRPOTest::CheckRPONumbers(
                this as *mut SchedulerRPOTest,
                order,
                1i32.wrapping_add(i) as usize,
                false,
            );
            let mut j: usize = 0;
            while j < Schedule::BasicBlockCount(&raw const schedule) {
                let block = Schedule::GetBlockById(&raw mut schedule, BasicBlock_Id::FromSize(j));
                if BasicBlock::rpo_number(block) >= 0 && BasicBlock::SuccessorCount(block) == 1 {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"block->rpo_number() + 1".as_ptr(),
                            c"block->SuccessorAt(0)->rpo_number()".as_ptr(),
                            &BasicBlock::rpo_number(block).wrapping_add(1),
                            &BasicBlock::rpo_number(BasicBlock::SuccessorAt(block, 0)),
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
                                    c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                    111,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
        }
    }
}

pub static SchedulerRPOTest_Line_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_Line_Test_test_info_() {
    *SchedulerRPOTest_Line_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9acb);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Line".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_9acb::release({
                *t_4.p() = make_unique_84b2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_Line_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_SelfLoop_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_SelfLoop_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_SelfLoop_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_SelfLoop_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_SelfLoop_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_SelfLoop_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_SelfLoop_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_SelfLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_SelfLoop_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_SelfLoop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_SelfLoop_Test_vtable {
            destroy: SchedulerRPOTest_SelfLoop_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_SelfLoop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_SelfLoop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_SelfLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_SelfLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        Schedule::AddSuccessorForTesting(
            &raw mut schedule,
            Schedule::start(&raw mut schedule),
            Schedule::start(&raw mut schedule),
        );
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 1, true);
        let mut loop_: [*mut BasicBlock; 1] = [Schedule::start(&raw mut schedule)];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 1);
    }
}

pub static SchedulerRPOTest_SelfLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_SelfLoop_Test_test_info_() {
    *SchedulerRPOTest_SelfLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_124e);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelfLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_124e::release({
                *t_4.p() = make_unique_c259();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_SelfLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_EntryLoop_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_EntryLoop_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_EntryLoop_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_EntryLoop_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_EntryLoop_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_EntryLoop_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_EntryLoop_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_EntryLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_EntryLoop_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_EntryLoop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_EntryLoop_Test_vtable {
            destroy: SchedulerRPOTest_EntryLoop_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_EntryLoop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_EntryLoop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_EntryLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_EntryLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let body = Schedule::NewBasicBlock(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, Schedule::start(&raw mut schedule), body);
        Schedule::AddSuccessorForTesting(&raw mut schedule, body, Schedule::start(&raw mut schedule));
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 2, true);
        let mut loop_: [*mut BasicBlock; 2] = [Schedule::start(&raw mut schedule), body];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 2);
    }
}

pub static SchedulerRPOTest_EntryLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_EntryLoop_Test_test_info_() {
    *SchedulerRPOTest_EntryLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_67e8_367e8);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EntryLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                126,
            ),
            __Cr_unique_ptr_67e8_367e8::release({
                *t_4.p() = make_unique_3b69();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_EntryLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_EndLoop_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_EndLoop_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_EndLoop_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_EndLoop_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_EndLoop_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_EndLoop_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_EndLoop_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_EndLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_EndLoop_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_EndLoop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_EndLoop_Test_vtable {
            destroy: SchedulerRPOTest_EndLoop_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_EndLoop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_EndLoop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_EndLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_EndLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            2,
        ));
        let _loop1 = rt::guard(&raw mut loop1);
        Schedule::AddSuccessorForTesting(
            &raw mut schedule,
            Schedule::start(&raw mut schedule),
            SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
        );
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 3, true);
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.op_arrow()).nodes,
            (*loop1.op_arrow()).count,
        );
    }
}

pub static SchedulerRPOTest_EndLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_EndLoop_Test_test_info_() {
    *SchedulerRPOTest_EndLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b89a);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EndLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                137,
            ),
            unique_ptr_b89a::release({
                *t_4.p() = make_unique_2876();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_EndLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_EndLoopNested_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_EndLoopNested_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_EndLoopNested_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_EndLoopNested_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_EndLoopNested_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_EndLoopNested_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_EndLoopNested_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_EndLoopNested_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_EndLoopNested_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_EndLoopNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_EndLoopNested_Test_vtable {
        destroy: SchedulerRPOTest_EndLoopNested_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_EndLoopNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_EndLoopNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_EndLoopNested_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_EndLoopNested_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            2,
        ));
        let _loop1 = rt::guard(&raw mut loop1);
        Schedule::AddSuccessorForTesting(
            &raw mut schedule,
            Schedule::start(&raw mut schedule),
            SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
        );
        Schedule::AddSuccessorForTesting(
            &raw mut schedule,
            SchedulerRPOTest_TestLoop::last(loop1.op_arrow()),
            Schedule::start(&raw mut schedule),
        );
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 3, true);
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.op_arrow()).nodes,
            (*loop1.op_arrow()).count,
        );
    }
}

pub static SchedulerRPOTest_EndLoopNested_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_EndLoopNested_Test_test_info_() {
    *SchedulerRPOTest_EndLoopNested_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_315b);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EndLoopNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_315b::release({
                *t_4.p() = __Cr_make_unique_2ea1_712_22ea1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_EndLoopNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Diamond_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Diamond_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_Diamond_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_Diamond_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_Diamond_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_Diamond_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_Diamond_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_Diamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_Diamond_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_Diamond_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_Diamond_Test_vtable {
            destroy: SchedulerRPOTest_Diamond_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_Diamond_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_Diamond_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_Diamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_Diamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let D = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, D);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, D);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 4, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"A->rpo_number()".as_ptr(),
                &0,
                &BasicBlock::rpo_number(A),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_2e3d::call_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_750e(AnyOf_i32_i32(1, 2)),
                c"B->rpo_number()".as_ptr(),
                &BasicBlock::rpo_number(B),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_2e3d::call_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_750e(AnyOf_i32_i32(1, 2)),
                c"C->rpo_number()".as_ptr(),
                &BasicBlock::rpo_number(C),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        174,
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
                c"3".as_ptr(),
                c"D->rpo_number()".as_ptr(),
                &3,
                &BasicBlock::rpo_number(D),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static SchedulerRPOTest_Diamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_Diamond_Test_test_info_() {
    *SchedulerRPOTest_Diamond_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1848);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Diamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_1848::release({
                *t_4.p() = __Cr_make_unique_2898_712_d2898();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_Diamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Loop1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Loop1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_Loop1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_Loop1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_Loop1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_Loop1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_Loop1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_Loop1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_Loop1_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_Loop1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_Loop1_Test_vtable {
            destroy: SchedulerRPOTest_Loop1_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_Loop1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_Loop1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_Loop1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerRPOTest_Loop1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let D = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, D);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 4, true);
        let mut loop_: [*mut BasicBlock; 2] = [B, C];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 2);
    }
}

pub static SchedulerRPOTest_Loop1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_Loop1_Test_test_info_() {
    *SchedulerRPOTest_Loop1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a260);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Loop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_a260::release({
                *t_4.p() = make_unique_e958();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_Loop1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Loop2_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_Loop2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_Loop2_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_Loop2_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_Loop2_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_Loop2_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_Loop2_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_Loop2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_Loop2_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_Loop2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_Loop2_Test_vtable {
            destroy: SchedulerRPOTest_Loop2_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_Loop2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_Loop2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_Loop2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerRPOTest_Loop2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let D = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, D);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 4, true);
        let mut loop_: [*mut BasicBlock; 2] = [B, C];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop_ as *mut *mut BasicBlock, 2);
    }
}

pub static SchedulerRPOTest_Loop2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_Loop2_Test_test_info_() {
    *SchedulerRPOTest_Loop2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_997f_9997f);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Loop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                197,
            ),
            __Cr_unique_ptr_997f_9997f::release({
                *t_4.p() = make_unique_f983();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_Loop2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopN_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopN_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopN_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopN_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopN_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopN_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopN_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopN_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_LoopN_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_LoopN_Test_vtable {
            destroy: SchedulerRPOTest_LoopN_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_LoopN_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_LoopN_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_LoopN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerRPOTest_LoopN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..11i32 {
            let mut schedule = rt::room!(Schedule);
            Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
            let A = Schedule::start(&raw mut schedule);
            let B = Schedule::NewBasicBlock(&raw mut schedule);
            let C = Schedule::NewBasicBlock(&raw mut schedule);
            let D = Schedule::NewBasicBlock(&raw mut schedule);
            let E = Schedule::NewBasicBlock(&raw mut schedule);
            let F = Schedule::NewBasicBlock(&raw mut schedule);
            let G = Schedule::end(&raw mut schedule);
            Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
            Schedule::AddSuccessorForTesting(&raw mut schedule, B, C);
            Schedule::AddSuccessorForTesting(&raw mut schedule, C, D);
            Schedule::AddSuccessorForTesting(&raw mut schedule, D, E);
            Schedule::AddSuccessorForTesting(&raw mut schedule, E, F);
            Schedule::AddSuccessorForTesting(&raw mut schedule, F, B);
            Schedule::AddSuccessorForTesting(&raw mut schedule, B, G);
            // Throw in extra backedges from time to time.
            if i == 1 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, B, B);
            }
            if i == 2 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, C, B);
            }
            if i == 3 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, D, B);
            }
            if i == 4 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, E, B);
            }
            if i == 5 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, F, B);
            }
            // Throw in extra loop exits from time to time.
            if i == 6 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, B, G);
            }
            if i == 7 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, C, G);
            }
            if i == 8 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, D, G);
            }
            if i == 9 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, E, G);
            }
            if i == 10 {
                Schedule::AddSuccessorForTesting(&raw mut schedule, F, G);
            }
            let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
            SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 7, true);
            let mut loop_: [*mut BasicBlock; 5] = [B, C, D, E, F];
            SchedulerRPOTest::CheckLoop(
                this as *mut SchedulerRPOTest,
                order,
                &raw mut loop_ as *mut *mut BasicBlock,
                5,
            );
        }
    }
}

pub static SchedulerRPOTest_LoopN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopN_Test_test_info_() {
    *SchedulerRPOTest_LoopN_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8fa4_58fa4);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                216,
            ),
            __Cr_unique_ptr_8fa4_58fa4::release({
                *t_4.p() = make_unique_11a7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopNest1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopNest1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopNest1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopNest1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopNest1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopNest1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopNest1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopNest1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopNest1_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_LoopNest1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_LoopNest1_Test_vtable {
            destroy: SchedulerRPOTest_LoopNest1_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_LoopNest1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_LoopNest1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_LoopNest1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopNest1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let D = Schedule::NewBasicBlock(&raw mut schedule);
        let E = Schedule::NewBasicBlock(&raw mut schedule);
        let F = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, D);
        Schedule::AddSuccessorForTesting(&raw mut schedule, D, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, D, E);
        Schedule::AddSuccessorForTesting(&raw mut schedule, E, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, E, F);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 6, true);
        let mut loop1: [*mut BasicBlock; 4] = [B, C, D, E];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop1 as *mut *mut BasicBlock, 4);
        let mut loop2: [*mut BasicBlock; 2] = [C, D];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop2 as *mut *mut BasicBlock, 2);
    }
}

pub static SchedulerRPOTest_LoopNest1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopNest1_Test_test_info_() {
    *SchedulerRPOTest_LoopNest1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5791);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopNest1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_5791::release({
                *t_4.p() = make_unique_9d5a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopNest1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopNest2_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopNest2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopNest2_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopNest2_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopNest2_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopNest2_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopNest2_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopNest2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopNest2_Test_VTABLE: rt::Const<(rt::VTable<SchedulerRPOTest_LoopNest2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerRPOTest_LoopNest2_Test_vtable {
            destroy: SchedulerRPOTest_LoopNest2_Test::dtor,
            delete: |p0| unsafe {
                SchedulerRPOTest_LoopNest2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerRPOTest_LoopNest2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerRPOTest_LoopNest2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopNest2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let D = Schedule::NewBasicBlock(&raw mut schedule);
        let E = Schedule::NewBasicBlock(&raw mut schedule);
        let F = Schedule::NewBasicBlock(&raw mut schedule);
        let G = Schedule::NewBasicBlock(&raw mut schedule);
        let H = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, D);
        Schedule::AddSuccessorForTesting(&raw mut schedule, D, E);
        Schedule::AddSuccessorForTesting(&raw mut schedule, E, F);
        Schedule::AddSuccessorForTesting(&raw mut schedule, F, G);
        Schedule::AddSuccessorForTesting(&raw mut schedule, G, H);
        Schedule::AddSuccessorForTesting(&raw mut schedule, E, D);
        Schedule::AddSuccessorForTesting(&raw mut schedule, F, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, G, B);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 8, true);
        let mut loop1: [*mut BasicBlock; 6] = [B, C, D, E, F, G];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop1 as *mut *mut BasicBlock, 6);
        let mut loop2: [*mut BasicBlock; 4] = [C, D, E, F];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop2 as *mut *mut BasicBlock, 4);
        let mut loop3: [*mut BasicBlock; 2] = [D, E];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop3 as *mut *mut BasicBlock, 2);
    }
}

pub static SchedulerRPOTest_LoopNest2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopNest2_Test_test_info_() {
    *SchedulerRPOTest_LoopNest2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b3d);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopNest2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_5b3d::release({
                *t_4.p() = __Cr_make_unique_2935_712_02935();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopNest2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopFollow1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopFollow1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopFollow1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopFollow1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopFollow1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopFollow1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopFollow1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopFollow1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopFollow1_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTest_LoopFollow1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopFollow1_Test_vtable {
        destroy: SchedulerRPOTest_LoopFollow1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopFollow1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopFollow1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopFollow1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopFollow1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            1,
        ));
        let _loop1 = rt::guard(&raw mut loop1);
        let mut loop2 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            1,
        ));
        let _loop2 = rt::guard(&raw mut loop2);
        let A = Schedule::start(&raw mut schedule);
        let E = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, SchedulerRPOTest_TestLoop::header(loop1.op_arrow()));
        Schedule::AddSuccessorForTesting(
            &raw mut schedule,
            SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
            SchedulerRPOTest_TestLoop::header(loop2.op_arrow()),
        );
        Schedule::AddSuccessorForTesting(&raw mut schedule, SchedulerRPOTest_TestLoop::last(loop2.op_arrow()), E);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"schedule.BasicBlockCount()".as_ptr(),
                c"order->size()".as_ptr(),
                &Schedule::BasicBlockCount(&raw const schedule),
                &internal_ZoneVector_BasicBlock_ptr_6b328::size(order),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.op_arrow()).nodes,
            (*loop1.op_arrow()).count,
        );
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop2.op_arrow()).nodes,
            (*loop2.op_arrow()).count,
        );
    }
}

pub static SchedulerRPOTest_LoopFollow1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopFollow1_Test_test_info_() {
    *SchedulerRPOTest_LoopFollow1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1d34_a1d34);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopFollow1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                319,
            ),
            __Cr_unique_ptr_1d34_a1d34::release({
                *t_4.p() = make_unique_319c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopFollow1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopFollow2_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopFollow2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopFollow2_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopFollow2_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopFollow2_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopFollow2_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopFollow2_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopFollow2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopFollow2_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTest_LoopFollow2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopFollow2_Test_vtable {
        destroy: SchedulerRPOTest_LoopFollow2_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopFollow2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopFollow2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopFollow2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopFollow2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            1,
        ));
        let _loop1 = rt::guard(&raw mut loop1);
        let mut loop2 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            1,
        ));
        let _loop2 = rt::guard(&raw mut loop2);
        let A = Schedule::start(&raw mut schedule);
        let S = Schedule::NewBasicBlock(&raw mut schedule);
        let E = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, SchedulerRPOTest_TestLoop::header(loop1.op_arrow()));
        Schedule::AddSuccessorForTesting(&raw mut schedule, SchedulerRPOTest_TestLoop::header(loop1.op_arrow()), S);
        Schedule::AddSuccessorForTesting(&raw mut schedule, S, SchedulerRPOTest_TestLoop::header(loop2.op_arrow()));
        Schedule::AddSuccessorForTesting(&raw mut schedule, SchedulerRPOTest_TestLoop::last(loop2.op_arrow()), E);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"schedule.BasicBlockCount()".as_ptr(),
                c"order->size()".as_ptr(),
                &Schedule::BasicBlockCount(&raw const schedule),
                &internal_ZoneVector_BasicBlock_ptr_6b328::size(order),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.op_arrow()).nodes,
            (*loop1.op_arrow()).count,
        );
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop2.op_arrow()).nodes,
            (*loop2.op_arrow()).count,
        );
    }
}

pub static SchedulerRPOTest_LoopFollow2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopFollow2_Test_test_info_() {
    *SchedulerRPOTest_LoopFollow2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c27);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopFollow2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                339,
            ),
            unique_ptr_8c27::release({
                *t_4.p() = make_unique_dad2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopFollow2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopFollowN_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopFollowN_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopFollowN_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopFollowN_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopFollowN_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopFollowN_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopFollowN_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopFollowN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopFollowN_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerRPOTest_LoopFollowN_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopFollowN_Test_vtable {
        destroy: SchedulerRPOTest_LoopFollowN_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopFollowN_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopFollowN_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopFollowN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopFollowN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for size in 1..5i32 {
            for exit in 0..size {
                let mut schedule = rt::room!(Schedule);
                Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
                let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
                    this as *mut SchedulerRPOTest,
                    &raw mut schedule,
                    size,
                ));
                let _loop1 = rt::guard(&raw mut loop1);
                let mut loop2 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
                    this as *mut SchedulerRPOTest,
                    &raw mut schedule,
                    size,
                ));
                let _loop2 = rt::guard(&raw mut loop2);
                let A = Schedule::start(&raw mut schedule);
                let E = Schedule::end(&raw mut schedule);
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    A,
                    SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    *(*loop1.op_arrow()).nodes.offset(exit as isize),
                    SchedulerRPOTest_TestLoop::header(loop2.op_arrow()),
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    *(*loop2.op_arrow()).nodes.offset(exit as isize),
                    E,
                );
                let order =
                    Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"schedule.BasicBlockCount()".as_ptr(),
                        c"order->size()".as_ptr(),
                        &Schedule::BasicBlockCount(&raw const schedule),
                        &internal_ZoneVector_BasicBlock_ptr_6b328::size(order),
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
                                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                                375,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                SchedulerRPOTest::CheckLoop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop1.op_arrow()).nodes,
                    (*loop1.op_arrow()).count,
                );
                SchedulerRPOTest::CheckLoop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop2.op_arrow()).nodes,
                    (*loop2.op_arrow()).count,
                );
            }
        }
    }
}

pub static SchedulerRPOTest_LoopFollowN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopFollowN_Test_test_info_() {
    *SchedulerRPOTest_LoopFollowN_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d791);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopFollowN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_d791::release({
                *t_4.p() = make_unique_9c65();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopFollowN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_NestedLoopFollow1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_NestedLoopFollow1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_NestedLoopFollow1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_NestedLoopFollow1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_NestedLoopFollow1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_NestedLoopFollow1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_NestedLoopFollow1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_NestedLoopFollow1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_NestedLoopFollow1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_NestedLoopFollow1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_NestedLoopFollow1_Test_vtable {
        destroy: SchedulerRPOTest_NestedLoopFollow1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_NestedLoopFollow1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_NestedLoopFollow1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_NestedLoopFollow1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_NestedLoopFollow1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            1,
        ));
        let _loop1 = rt::guard(&raw mut loop1);
        let mut loop2 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
            this as *mut SchedulerRPOTest,
            &raw mut schedule,
            1,
        ));
        let _loop2 = rt::guard(&raw mut loop2);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let E = Schedule::end(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, SchedulerRPOTest_TestLoop::header(loop1.op_arrow()));
        Schedule::AddSuccessorForTesting(
            &raw mut schedule,
            SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
            SchedulerRPOTest_TestLoop::header(loop2.op_arrow()),
        );
        Schedule::AddSuccessorForTesting(&raw mut schedule, SchedulerRPOTest_TestLoop::last(loop2.op_arrow()), C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, E);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, B);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"schedule.BasicBlockCount()".as_ptr(),
                c"order->size()".as_ptr(),
                &Schedule::BasicBlockCount(&raw const schedule),
                &internal_ZoneVector_BasicBlock_ptr_6b328::size(order),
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
                        c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop1.op_arrow()).nodes,
            (*loop1.op_arrow()).count,
        );
        SchedulerRPOTest::CheckLoop(
            this as *mut SchedulerRPOTest,
            order,
            (*loop2.op_arrow()).nodes,
            (*loop2.op_arrow()).count,
        );
        let mut loop3: [*mut BasicBlock; 4] =
            [B, *(*loop1.op_arrow()).nodes.add(0), *(*loop2.op_arrow()).nodes.add(0), C];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop3 as *mut *mut BasicBlock, 4);
    }
}

pub static SchedulerRPOTest_NestedLoopFollow1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_NestedLoopFollow1_Test_test_info_() {
    *SchedulerRPOTest_NestedLoopFollow1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df83);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedLoopFollow1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_df83::release({
                *t_4.p() = make_unique_e87d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_NestedLoopFollow1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopBackedges1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopBackedges1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopBackedges1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopBackedges1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopBackedges1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopBackedges1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopBackedges1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopBackedges1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopBackedges1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_LoopBackedges1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopBackedges1_Test_vtable {
        destroy: SchedulerRPOTest_LoopBackedges1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopBackedges1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopBackedges1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopBackedges1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopBackedges1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let size: i32 = 8;
        for i in 0..size {
            for j in 0..size {
                let mut schedule = rt::room!(Schedule);
                Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
                let A = Schedule::start(&raw mut schedule);
                let E = Schedule::end(&raw mut schedule);
                let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
                    this as *mut SchedulerRPOTest,
                    &raw mut schedule,
                    size,
                ));
                let _loop1 = rt::guard(&raw mut loop1);
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    A,
                    SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    SchedulerRPOTest_TestLoop::last(loop1.op_arrow()),
                    E,
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    *(*loop1.op_arrow()).nodes.offset(i as isize),
                    SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
                );
                Schedule::AddSuccessorForTesting(&raw mut schedule, *(*loop1.op_arrow()).nodes.offset(j as isize), E);
                let order =
                    Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
                SchedulerRPOTest::CheckRPONumbers(
                    this as *mut SchedulerRPOTest,
                    order,
                    Schedule::BasicBlockCount(&raw const schedule),
                    true,
                );
                SchedulerRPOTest::CheckLoop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop1.op_arrow()).nodes,
                    (*loop1.op_arrow()).count,
                );
            }
        }
    }
}

pub static SchedulerRPOTest_LoopBackedges1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopBackedges1_Test_test_info_() {
    *SchedulerRPOTest_LoopBackedges1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73c8);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopBackedges1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                410,
            ),
            unique_ptr_73c8::release({
                *t_4.p() = make_unique_2a09();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopBackedges1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopOutedges1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopOutedges1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopOutedges1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopOutedges1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopOutedges1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopOutedges1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopOutedges1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopOutedges1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopOutedges1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_LoopOutedges1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopOutedges1_Test_vtable {
        destroy: SchedulerRPOTest_LoopOutedges1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopOutedges1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopOutedges1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopOutedges1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopOutedges1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let size: i32 = 8;
        for i in 0..size {
            for j in 0..size {
                let mut schedule = rt::room!(Schedule);
                Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
                let A = Schedule::start(&raw mut schedule);
                let D = Schedule::NewBasicBlock(&raw mut schedule);
                let E = Schedule::end(&raw mut schedule);
                let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
                    this as *mut SchedulerRPOTest,
                    &raw mut schedule,
                    size,
                ));
                let _loop1 = rt::guard(&raw mut loop1);
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    A,
                    SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    SchedulerRPOTest_TestLoop::last(loop1.op_arrow()),
                    E,
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    *(*loop1.op_arrow()).nodes.offset(i as isize),
                    SchedulerRPOTest_TestLoop::header(loop1.op_arrow()),
                );
                Schedule::AddSuccessorForTesting(&raw mut schedule, *(*loop1.op_arrow()).nodes.offset(j as isize), D);
                Schedule::AddSuccessorForTesting(&raw mut schedule, D, E);
                let order =
                    Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
                SchedulerRPOTest::CheckRPONumbers(
                    this as *mut SchedulerRPOTest,
                    order,
                    Schedule::BasicBlockCount(&raw const schedule),
                    true,
                );
                SchedulerRPOTest::CheckLoop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (*loop1.op_arrow()).nodes,
                    (*loop1.op_arrow()).count,
                );
            }
        }
    }
}

pub static SchedulerRPOTest_LoopOutedges1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopOutedges1_Test_test_info_() {
    *SchedulerRPOTest_LoopOutedges1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a9f);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopOutedges1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_1a9f::release({
                *t_4.p() = make_unique_dd53();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopOutedges1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopOutedges2_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopOutedges2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopOutedges2_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopOutedges2_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopOutedges2_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopOutedges2_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopOutedges2_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopOutedges2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopOutedges2_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_LoopOutedges2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopOutedges2_Test_vtable {
        destroy: SchedulerRPOTest_LoopOutedges2_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopOutedges2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopOutedges2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopOutedges2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopOutedges2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let size: i32 = 8;
        for _ in 0..size {
            let mut schedule = rt::room!(Schedule);
            Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
            let A = Schedule::start(&raw mut schedule);
            let E = Schedule::end(&raw mut schedule);
            let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
                this as *mut SchedulerRPOTest,
                &raw mut schedule,
                size,
            ));
            let _loop1 = rt::guard(&raw mut loop1);
            Schedule::AddSuccessorForTesting(&raw mut schedule, A, SchedulerRPOTest_TestLoop::header(loop1.op_arrow()));
            Schedule::AddSuccessorForTesting(&raw mut schedule, SchedulerRPOTest_TestLoop::last(loop1.op_arrow()), E);
            for j in 0..size {
                let O = Schedule::NewBasicBlock(&raw mut schedule);
                Schedule::AddSuccessorForTesting(&raw mut schedule, *(*loop1.op_arrow()).nodes.offset(j as isize), O);
                Schedule::AddSuccessorForTesting(&raw mut schedule, O, E);
            }
            let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
            SchedulerRPOTest::CheckRPONumbers(
                this as *mut SchedulerRPOTest,
                order,
                Schedule::BasicBlockCount(&raw const schedule),
                true,
            );
            SchedulerRPOTest::CheckLoop(
                this as *mut SchedulerRPOTest,
                order,
                (*loop1.op_arrow()).nodes,
                (*loop1.op_arrow()).count,
            );
        }
    }
}

pub static SchedulerRPOTest_LoopOutedges2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopOutedges2_Test_test_info_() {
    *SchedulerRPOTest_LoopOutedges2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee75);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopOutedges2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                456,
            ),
            unique_ptr_ee75::release({
                *t_4.p() = make_unique_2ce2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopOutedges2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopOutloops1_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopOutloops1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopOutloops1_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopOutloops1_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopOutloops1_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopOutloops1_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopOutloops1_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopOutloops1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopOutloops1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_LoopOutloops1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopOutloops1_Test_vtable {
        destroy: SchedulerRPOTest_LoopOutloops1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopOutloops1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopOutloops1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopOutloops1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopOutloops1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let size: i32 = 8;
        for _ in 0..size {
            let mut schedule = rt::room!(Schedule);
            Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
            let A = Schedule::start(&raw mut schedule);
            let E = Schedule::end(&raw mut schedule);
            let mut loop1 = unique_ptr_TestLoop::new_default_delete_TestLoop_0(SchedulerRPOTest::CreateLoop(
                this as *mut SchedulerRPOTest,
                &raw mut schedule,
                size,
            ));
            let _loop1 = rt::guard(&raw mut loop1);
            Schedule::AddSuccessorForTesting(&raw mut schedule, A, SchedulerRPOTest_TestLoop::header(loop1.op_arrow()));
            Schedule::AddSuccessorForTesting(&raw mut schedule, SchedulerRPOTest_TestLoop::last(loop1.op_arrow()), E);
            let loopN = rt::operator_new(rt::array_size::<*mut SchedulerRPOTest_TestLoop>(size as usize, 0))
                as *mut *mut SchedulerRPOTest_TestLoop;
            for j in 0..size {
                *loopN.offset(j as isize) =
                    SchedulerRPOTest::CreateLoop(this as *mut SchedulerRPOTest, &raw mut schedule, 2);
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    *(*loop1.op_arrow()).nodes.offset(j as isize),
                    SchedulerRPOTest_TestLoop::header(*loopN.offset(j as isize)),
                );
                Schedule::AddSuccessorForTesting(
                    &raw mut schedule,
                    SchedulerRPOTest_TestLoop::last(*loopN.offset(j as isize)),
                    E,
                );
            }
            let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
            SchedulerRPOTest::CheckRPONumbers(
                this as *mut SchedulerRPOTest,
                order,
                Schedule::BasicBlockCount(&raw const schedule),
                true,
            );
            SchedulerRPOTest::CheckLoop(
                this as *mut SchedulerRPOTest,
                order,
                (*loop1.op_arrow()).nodes,
                (*loop1.op_arrow()).count,
            );
            for j in 0..size {
                SchedulerRPOTest::CheckLoop(
                    this as *mut SchedulerRPOTest,
                    order,
                    (**loopN.offset(j as isize)).nodes,
                    (**loopN.offset(j as isize)).count,
                );
                let p_2 = *loopN.offset(j as isize);
                if !p_2.is_null() {
                    SchedulerRPOTest_TestLoop::dtor(p_2);
                    rt::operator_delete(p_2 as *mut rt::c_void);
                }
            }
            if !loopN.is_null() {
                rt::operator_delete(loopN as *mut rt::c_void);
            }
        }
    }
}

pub static SchedulerRPOTest_LoopOutloops1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopOutloops1_Test_test_info_() {
    *SchedulerRPOTest_LoopOutloops1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bd3);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopOutloops1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                479,
            ),
            unique_ptr_2bd3::release({
                *t_4.p() = __Cr_make_unique_046b_712_0046b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopOutloops1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopMultibackedge_Test {
    pub base: SchedulerRPOTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerRPOTest_LoopMultibackedge_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerRPOTest_LoopMultibackedge_Test),
    pub delete: unsafe fn(*mut SchedulerRPOTest_LoopMultibackedge_Test),
    pub SetUp: unsafe fn(*mut SchedulerRPOTest_LoopMultibackedge_Test),
    pub TearDown: unsafe fn(*mut SchedulerRPOTest_LoopMultibackedge_Test),
    pub TestBody: unsafe fn(*mut SchedulerRPOTest_LoopMultibackedge_Test),
    pub Setup: unsafe fn(*mut SchedulerRPOTest_LoopMultibackedge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerRPOTest_LoopMultibackedge_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerRPOTest_LoopMultibackedge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerRPOTest_LoopMultibackedge_Test_vtable {
        destroy: SchedulerRPOTest_LoopMultibackedge_Test::dtor,
        delete: |p0| unsafe {
            SchedulerRPOTest_LoopMultibackedge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerRPOTest_LoopMultibackedge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerRPOTest_LoopMultibackedge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerRPOTest::ctor(this as *mut SchedulerRPOTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerRPOTest_LoopMultibackedge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = rt::room!(Schedule);
        Schedule::ctor(&raw mut schedule, TestWithZone::zone(this as *mut TestWithZone), 0);
        let A = Schedule::start(&raw mut schedule);
        let B = Schedule::NewBasicBlock(&raw mut schedule);
        let C = Schedule::NewBasicBlock(&raw mut schedule);
        let D = Schedule::NewBasicBlock(&raw mut schedule);
        let E = Schedule::NewBasicBlock(&raw mut schedule);
        Schedule::AddSuccessorForTesting(&raw mut schedule, A, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, C);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, D);
        Schedule::AddSuccessorForTesting(&raw mut schedule, B, E);
        Schedule::AddSuccessorForTesting(&raw mut schedule, C, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, D, B);
        Schedule::AddSuccessorForTesting(&raw mut schedule, E, B);
        let order = Scheduler::ComputeSpecialRPO(TestWithZone::zone(this as *mut TestWithZone), &raw mut schedule);
        SchedulerRPOTest::CheckRPONumbers(this as *mut SchedulerRPOTest, order, 5, true);
        let mut loop1: [*mut BasicBlock; 4] = [B, C, D, E];
        SchedulerRPOTest::CheckLoop(this as *mut SchedulerRPOTest, order, &raw mut loop1 as *mut *mut BasicBlock, 4);
    }
}

pub static SchedulerRPOTest_LoopMultibackedge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerRPOTest_LoopMultibackedge_Test_test_info_() {
    *SchedulerRPOTest_LoopMultibackedge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be30);
        string::ctor_0(t_1.p(), c"SchedulerRPOTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopMultibackedge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            GetTypeId_SchedulerRPOTest(),
            SuiteApiResolver_SchedulerRPOTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver_SchedulerRPOTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-rpo-unittest.cc".as_ptr(),
                508,
            ),
            unique_ptr_be30::release({
                *t_4.p() = make_unique_90ce();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerRPOTest_LoopMultibackedge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerRPOTest::dtor(this as *mut SchedulerRPOTest); }
}
