// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/scheduler-unittest.cc

use crate::lib::memory::{
    UniquePtrSchedulerTestBranchHintFalseTest, UniquePtrSchedulerTestBranchHintTrueTest,
    UniquePtrSchedulerTestBuildScheduleEmptyTest, UniquePtrSchedulerTestBuildScheduleOneParameterTest,
    UniquePtrSchedulerTestCallExceptionTest, UniquePtrSchedulerTestFloatingDeadDiamond1Test,
    UniquePtrSchedulerTestFloatingDeadDiamond2Test, UniquePtrSchedulerTestFloatingDiamond1Test,
    UniquePtrSchedulerTestFloatingDiamond2Test, UniquePtrSchedulerTestFloatingDiamond3Test,
    UniquePtrSchedulerTestFloatingSwitchTest, UniquePtrSchedulerTestLoopedFloatingDiamond1Test,
    UniquePtrSchedulerTestLoopedFloatingDiamond2Test, UniquePtrSchedulerTestLoopedFloatingDiamond3Test,
    UniquePtrSchedulerTestNestedFloatingDiamondWithChainTest, UniquePtrSchedulerTestNestedFloatingDiamondWithLoopTest,
    UniquePtrSchedulerTestNestedFloatingDiamondsTest, UniquePtrSchedulerTestPhisPushedDownToDifferentBranchesTest,
    UniquePtrSchedulerTestSwitchTest, UniquePtrSchedulerTestTailCallTest, UniquePtrSchedulerTestTerminateTest,
    allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, shl_4};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::macros::{Use, use_2};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockControl, Schedule};
use crate::src::compiler::scheduler::{Scheduler, SchedulerFlag};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{GraphAsJSON, as_json_tf_graph};
use crate::src::compiler::verifier::ScheduleVerifier;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_scheduler_test;
use crate::test_::unittests::test_utils::WithZoneMixinTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest {
    pub base: WithZoneMixinTestWithIsolate,
    pub tick_counter: TickCounter,
    pub graph: TFGraph,
    pub common: CommonOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub js: JSOperatorBuilder,
}

impl SchedulerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const SCHEDULER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).tick_counter = TickCounter::new();
        TFGraph::construct(
            &raw mut (*this).graph,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
        CommonOperatorBuilder::construct(
            &raw mut (*this).common,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
        JSOperatorBuilder::construct(
            &raw mut (*this).js,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn compute_and_verify_schedule(this: *mut Self, expected: usize) -> *mut Schedule {
        if (*V8_FLAGS.p()).trace_turbo.to_bool() {
            rt::local!(table = SourcePositionTable::construct(Self::graph(this)));
            rt::local!(table2 = NodeOriginTable::construct(Self::graph(this)));
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const GraphAsJSON>(
                    t.live(),
                    &as_json_tf_graph(Self::graph(this), table, table2),
                );
            }
        }
        let schedule = Scheduler::compute_schedule(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            Self::graph(this),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::SplitNodes),
            Self::tick_counter(this),
            std::ptr::null::<ProfileDataFromFile>(),
        );
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_4::<StdoutStream, *const Schedule>(t.live(), schedule) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        ScheduleVerifier::run(schedule);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"GetScheduledNodeCount(schedule)".as_ptr(),
                &raw const expected,
                &Self::get_scheduled_node_count(this, schedule),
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
                        c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        schedule
    }

    #[inline]
    pub unsafe fn get_scheduled_node_count(this: *mut Self, schedule: *const Schedule) -> usize {
        let mut node_count: usize = 0;
        let range = Schedule::rpo_order_const(schedule);
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(range),
            ZoneVector::<*mut BasicBlock>::end_const(range),
        ) {
            node_count = node_count.wrapping_add(BasicBlock::node_count(block));
            if !matches!(BasicBlock::control(block), BasicBlockControl::None) {
                node_count = node_count.wrapping_add(1);
            }
        }
        node_count
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTest),
    pub delete: unsafe fn(*mut SchedulerTest),
    pub set_up: unsafe fn(*mut SchedulerTest),
    pub tear_down: unsafe fn(*mut SchedulerTest),
    pub test_body: unsafe fn(*mut SchedulerTest),
    pub setup: unsafe fn(*mut SchedulerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestVtable {
        destroy: SchedulerTest::destroy,
        delete: |p0| unsafe {
            SchedulerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static HEAP_CONSTANT: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_heap_constant() {
    Operator::construct(
        HEAP_CONSTANT.start(),
        IrOpcodeValue::HeapConstant as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"HeapConstant".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static INT_ADD: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_int_add() {
    Operator::construct(
        INT_ADD.start(),
        IrOpcodeValue::Int32Add as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"Int32Add".as_ptr(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static MOCK_CALL: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_call() {
    Operator::construct(
        MOCK_CALL.start(),
        IrOpcodeValue::Call as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockCall".as_ptr(),
        0,
        0,
        1,
        1,
        1,
        2,
    );
}

pub static MOCK_TAIL_CALL: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_tail_call() {
    Operator::construct(
        MOCK_TAIL_CALL.start(),
        IrOpcodeValue::TailCall as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockTailCall".as_ptr(),
        1,
        1,
        1,
        0,
        0,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBuildScheduleEmptyTest {
    pub base: SchedulerTest,
}

impl SchedulerTestBuildScheduleEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        TFGraph::set_start(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::new_node_2(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 0),
            ),
        );
        TFGraph::set_end(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::new_node_operator_node(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
                TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
            ),
        );
        use_2!(Use::new::<*mut Schedule>(&mut Scheduler::compute_schedule(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            SchedulerTest::graph(this as *mut SchedulerTest),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::NoFlags),
            SchedulerTest::tick_counter(this as *mut SchedulerTest),
            std::ptr::null::<ProfileDataFromFile>()
        )));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestBuildScheduleEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BuildScheduleEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrSchedulerTestBuildScheduleEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestBuildScheduleEmptyTest>>(TestFactoryImplVtable::<SchedulerTestBuildScheduleEmptyTest>::new_scheduler_test_build_schedule_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestBuildScheduleEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_BUILD_SCHEDULE_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBuildScheduleEmptyTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestBuildScheduleEmptyTest),
    pub delete: unsafe fn(*mut SchedulerTestBuildScheduleEmptyTest),
    pub set_up: unsafe fn(*mut SchedulerTestBuildScheduleEmptyTest),
    pub tear_down: unsafe fn(*mut SchedulerTestBuildScheduleEmptyTest),
    pub test_body: unsafe fn(*mut SchedulerTestBuildScheduleEmptyTest),
    pub setup: unsafe fn(*mut SchedulerTestBuildScheduleEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_BUILD_SCHEDULE_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestBuildScheduleEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestBuildScheduleEmptyTestVtable {
        destroy: SchedulerTestBuildScheduleEmptyTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestBuildScheduleEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestBuildScheduleEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBuildScheduleOneParameterTest {
    pub base: SchedulerTest,
}

impl SchedulerTestBuildScheduleOneParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        TFGraph::set_start(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::new_node_2(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 0),
            ),
        );
        let p1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            p1,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        TFGraph::set_end(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::new_node_operator_node(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
                ret_,
            ),
        );
        use_2!(Use::new::<*mut Schedule>(&mut Scheduler::compute_schedule(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            SchedulerTest::graph(this as *mut SchedulerTest),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::NoFlags),
            SchedulerTest::tick_counter(this as *mut SchedulerTest),
            std::ptr::null::<ProfileDataFromFile>()
        )));
    }
}

pub static SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_build_schedule_one_parameter_test_test_info() {
    *SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestBuildScheduleOneParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BuildScheduleOneParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrSchedulerTestBuildScheduleOneParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestBuildScheduleOneParameterTest>>(TestFactoryImplVtable::<SchedulerTestBuildScheduleOneParameterTest>::new_scheduler_test_build_schedule_one_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestBuildScheduleOneParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBuildScheduleOneParameterTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestBuildScheduleOneParameterTest),
    pub delete: unsafe fn(*mut SchedulerTestBuildScheduleOneParameterTest),
    pub set_up: unsafe fn(*mut SchedulerTestBuildScheduleOneParameterTest),
    pub tear_down: unsafe fn(*mut SchedulerTestBuildScheduleOneParameterTest),
    pub test_body: unsafe fn(*mut SchedulerTestBuildScheduleOneParameterTest),
    pub setup: unsafe fn(*mut SchedulerTestBuildScheduleOneParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestBuildScheduleOneParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestBuildScheduleOneParameterTestVtable {
        destroy: SchedulerTestBuildScheduleOneParameterTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestBuildScheduleOneParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestBuildScheduleOneParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_diamond(graph: *mut TFGraph, common: *mut CommonOperatorBuilder, cond: *mut Node) -> *mut Node {
    let tv = TFGraph::new_node_2(graph, CommonOperatorBuilder::int32_constant(common, 6));
    let fv = TFGraph::new_node_2(graph, CommonOperatorBuilder::int32_constant(common, 7));
    let br = TFGraph::new_node_node_operator_node(
        graph,
        CommonOperatorBuilder::branch(common, BranchHint::None, BranchSemantics::Unspecified),
        cond,
        TFGraph::start(graph),
    );
    let t = TFGraph::new_node_operator_node(graph, CommonOperatorBuilder::if_true(common), br);
    let f = TFGraph::new_node_operator_node(graph, CommonOperatorBuilder::if_false(common), br);
    let m = TFGraph::new_node_node_operator_node(graph, CommonOperatorBuilder::merge(common, 2), t, f);
    let phi = TFGraph::new_node_node_node_operator_3(
        graph,
        CommonOperatorBuilder::phi(common, MachineRepresentation::Tagged, 2),
        tv,
        fv,
        m,
    );
    phi
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond1Test {
    pub base: SchedulerTest,
}

impl SchedulerTestFloatingDiamond1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            d1,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 14);
    }
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_diamond1_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestFloatingDiamond1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FloatingDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrSchedulerTestFloatingDiamond1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestFloatingDiamond1Test>>(TestFactoryImplVtable::<SchedulerTestFloatingDiamond1Test>::new_scheduler_test_floating_diamond1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestFloatingDiamond1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestFloatingDiamond1Test),
    pub delete: unsafe fn(*mut SchedulerTestFloatingDiamond1Test),
    pub set_up: unsafe fn(*mut SchedulerTestFloatingDiamond1Test),
    pub tear_down: unsafe fn(*mut SchedulerTestFloatingDiamond1Test),
    pub test_body: unsafe fn(*mut SchedulerTestFloatingDiamond1Test),
    pub setup: unsafe fn(*mut SchedulerTestFloatingDiamond1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestFloatingDiamond1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestFloatingDiamond1TestVtable {
        destroy: SchedulerTestFloatingDiamond1Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestFloatingDiamond1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestFloatingDiamond1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDeadDiamond1Test {
    pub base: SchedulerTest,
}

impl SchedulerTestFloatingDeadDiamond1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            p0,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 5);
    }
}

pub static SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_dead_diamond1_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestFloatingDeadDiamond1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FloatingDeadDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrSchedulerTestFloatingDeadDiamond1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestFloatingDeadDiamond1Test>>(TestFactoryImplVtable::<SchedulerTestFloatingDeadDiamond1Test>::new_scheduler_test_floating_dead_diamond1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestFloatingDeadDiamond1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDeadDiamond1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestFloatingDeadDiamond1Test),
    pub delete: unsafe fn(*mut SchedulerTestFloatingDeadDiamond1Test),
    pub set_up: unsafe fn(*mut SchedulerTestFloatingDeadDiamond1Test),
    pub tear_down: unsafe fn(*mut SchedulerTestFloatingDeadDiamond1Test),
    pub test_body: unsafe fn(*mut SchedulerTestFloatingDeadDiamond1Test),
    pub setup: unsafe fn(*mut SchedulerTestFloatingDeadDiamond1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestFloatingDeadDiamond1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestFloatingDeadDiamond1TestVtable {
        destroy: SchedulerTestFloatingDeadDiamond1Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestFloatingDeadDiamond1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestFloatingDeadDiamond1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDeadDiamond2Test {
    pub base: SchedulerTest,
}

impl SchedulerTestFloatingDeadDiamond2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let g = SchedulerTest::graph(this as *mut SchedulerTest);
        let start =
            TFGraph::new_node_2(g, CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1));
        TFGraph::set_start(g, start);
        let n1 = TFGraph::new_node_operator_node(
            g,
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let n2 = TFGraph::new_node_node_operator_node(
            g,
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            n1,
            start,
        );
        let n3 = TFGraph::new_node_operator_node(
            g,
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            n2,
        );
        let n4 = TFGraph::new_node_operator_node(
            g,
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            n2,
        );
        let n5 = TFGraph::new_node_2(
            g,
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), -100),
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let n6 = TFGraph::new_node_node_node_node_16(
            g,
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            n5,
            start,
            n4,
        );
        let n7 = TFGraph::new_node_2(
            g,
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let n8 = TFGraph::new_node_node_node_node_16(
            g,
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            n7,
            start,
            n3,
        );
        let n9 = TFGraph::new_node_node_operator_node(
            g,
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 2),
            n6,
            n8,
        );
        // Dead nodes
        let n10 = TFGraph::new_node_node_operator_node(
            g,
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            n1,
            n3,
        );
        let n11 = TFGraph::new_node_operator_node(
            g,
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            n10,
        );
        let n12 = TFGraph::new_node_operator_node(
            g,
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            n10,
        );
        let n13 = TFGraph::new_node_node_operator_node(
            g,
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            n11,
            n12,
        );
        TFGraph::new_node_node_node_operator_3(
            g,
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Word32,
                2,
            ),
            n1,
            n7,
            n13,
        );
        TFGraph::set_end(g, n9);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 11);
    }
}

pub static SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_dead_diamond2_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestFloatingDeadDiamond2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FloatingDeadDiamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrSchedulerTestFloatingDeadDiamond2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestFloatingDeadDiamond2Test>>(TestFactoryImplVtable::<SchedulerTestFloatingDeadDiamond2Test>::new_scheduler_test_floating_dead_diamond2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestFloatingDeadDiamond2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDeadDiamond2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestFloatingDeadDiamond2Test),
    pub delete: unsafe fn(*mut SchedulerTestFloatingDeadDiamond2Test),
    pub set_up: unsafe fn(*mut SchedulerTestFloatingDeadDiamond2Test),
    pub tear_down: unsafe fn(*mut SchedulerTestFloatingDeadDiamond2Test),
    pub test_body: unsafe fn(*mut SchedulerTestFloatingDeadDiamond2Test),
    pub setup: unsafe fn(*mut SchedulerTestFloatingDeadDiamond2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestFloatingDeadDiamond2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestFloatingDeadDiamond2TestVtable {
        destroy: SchedulerTestFloatingDeadDiamond2Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestFloatingDeadDiamond2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestFloatingDeadDiamond2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond2Test {
    pub base: SchedulerTest,
}

impl SchedulerTestFloatingDiamond2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let d2 = create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p1,
        );
        let add =
            TFGraph::new_node_node_operator_node(SchedulerTest::graph(this as *mut SchedulerTest), INT_ADD.p(), d1, d2);
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            add,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 25);
    }
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_diamond2_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestFloatingDiamond2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FloatingDiamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    195,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                195,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                195,
            ),
            UniquePtrSchedulerTestFloatingDiamond2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestFloatingDiamond2Test>>(TestFactoryImplVtable::<SchedulerTestFloatingDiamond2Test>::new_scheduler_test_floating_diamond2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestFloatingDiamond2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestFloatingDiamond2Test),
    pub delete: unsafe fn(*mut SchedulerTestFloatingDiamond2Test),
    pub set_up: unsafe fn(*mut SchedulerTestFloatingDiamond2Test),
    pub tear_down: unsafe fn(*mut SchedulerTestFloatingDiamond2Test),
    pub test_body: unsafe fn(*mut SchedulerTestFloatingDiamond2Test),
    pub setup: unsafe fn(*mut SchedulerTestFloatingDiamond2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestFloatingDiamond2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestFloatingDiamond2TestVtable {
        destroy: SchedulerTestFloatingDiamond2Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestFloatingDiamond2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestFloatingDiamond2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond3Test {
    pub base: SchedulerTest,
}

impl SchedulerTestFloatingDiamond3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let d2 = create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p1,
        );
        let add =
            TFGraph::new_node_node_operator_node(SchedulerTest::graph(this as *mut SchedulerTest), INT_ADD.p(), d1, d2);
        let d3 = create_diamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            add,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            d3,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 34);
    }
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_diamond3_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestFloatingDiamond3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FloatingDiamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrSchedulerTestFloatingDiamond3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestFloatingDiamond3Test>>(TestFactoryImplVtable::<SchedulerTestFloatingDiamond3Test>::new_scheduler_test_floating_diamond3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestFloatingDiamond3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond3TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestFloatingDiamond3Test),
    pub delete: unsafe fn(*mut SchedulerTestFloatingDiamond3Test),
    pub set_up: unsafe fn(*mut SchedulerTestFloatingDiamond3Test),
    pub tear_down: unsafe fn(*mut SchedulerTestFloatingDiamond3Test),
    pub test_body: unsafe fn(*mut SchedulerTestFloatingDiamond3Test),
    pub setup: unsafe fn(*mut SchedulerTestFloatingDiamond3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestFloatingDiamond3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestFloatingDiamond3TestVtable {
        destroy: SchedulerTestFloatingDiamond3Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestFloatingDiamond3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestFloatingDiamond3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestNestedFloatingDiamondsTest {
    pub base: SchedulerTest,
}

impl SchedulerTestNestedFloatingDiamondsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let fv = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let map = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SimplifiedOperatorBuilder::load_element(
                SchedulerTest::simplified(this as *mut SchedulerTest),
                &AccessBuilder::for_fixed_array_element(),
            ),
            p0,
            p0,
            start,
            f,
        );
        let br1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            map,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let m1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t1,
            f1,
        );
        let ttrue = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        let ffalse = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            ttrue,
            ffalse,
            m1,
        );
        let m = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            fv,
            phi1,
            m,
        );
        let ephi1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::effect_phi(SchedulerTest::common(this as *mut SchedulerTest), 2),
            start,
            map,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            ephi1,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 24);
    }
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_nested_floating_diamonds_test_test_info() {
    *SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestNestedFloatingDiamondsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedFloatingDiamonds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSchedulerTestNestedFloatingDiamondsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestNestedFloatingDiamondsTest>>(TestFactoryImplVtable::<SchedulerTestNestedFloatingDiamondsTest>::new_scheduler_test_nested_floating_diamonds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestNestedFloatingDiamondsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestNestedFloatingDiamondsTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestNestedFloatingDiamondsTest),
    pub delete: unsafe fn(*mut SchedulerTestNestedFloatingDiamondsTest),
    pub set_up: unsafe fn(*mut SchedulerTestNestedFloatingDiamondsTest),
    pub tear_down: unsafe fn(*mut SchedulerTestNestedFloatingDiamondsTest),
    pub test_body: unsafe fn(*mut SchedulerTestNestedFloatingDiamondsTest),
    pub setup: unsafe fn(*mut SchedulerTestNestedFloatingDiamondsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestNestedFloatingDiamondsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestNestedFloatingDiamondsTestVtable {
        destroy: SchedulerTestNestedFloatingDiamondsTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestNestedFloatingDiamondsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestNestedFloatingDiamondsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestNestedFloatingDiamondWithChainTest {
    pub base: SchedulerTest,
}

impl SchedulerTestNestedFloatingDiamondWithChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br_a1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t_a1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br_a1,
        );
        let f_a1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br_a1,
        );
        let m_a1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t_a1,
            f_a1,
        );
        let phi_a1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p1,
            m_a1,
        );
        let br_b1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p1,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t_b1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br_b1,
        );
        let f_b1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br_b1,
        );
        let m_b1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t_b1,
            f_b1,
        );
        let phi_b1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p1,
            m_b1,
        );
        let br_a2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            phi_b1,
            m_a1,
        );
        let t_a2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br_a2,
        );
        let f_a2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br_a2,
        );
        let m_a2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t_a2,
            f_a2,
        );
        let phi_a2 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            phi_b1,
            c,
            m_a2,
        );
        let br_b2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            phi_a1,
            m_b1,
        );
        let t_b2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br_b2,
        );
        let f_b2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br_b2,
        );
        let m_b2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t_b2,
            f_b2,
        );
        let phi_b2 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            phi_a1,
            c,
            m_b2,
        );
        let add = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            INT_ADD.p(),
            phi_a2,
            phi_b2,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            add,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 37);
    }
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scheduler_test_nested_floating_diamond_with_chain_test_test_info() {
    *SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestNestedFloatingDiamondWithChainTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedFloatingDiamondWithChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                273,
            ),
            UniquePtrSchedulerTestNestedFloatingDiamondWithChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestNestedFloatingDiamondWithChainTest>>(TestFactoryImplVtable::<SchedulerTestNestedFloatingDiamondWithChainTest>::new_scheduler_test_nested_floating_diamond_with_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestNestedFloatingDiamondWithChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestNestedFloatingDiamondWithChainTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithChainTest),
    pub delete: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithChainTest),
    pub set_up: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithChainTest),
    pub tear_down: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithChainTest),
    pub test_body: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithChainTest),
    pub setup: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestNestedFloatingDiamondWithChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestNestedFloatingDiamondWithChainTestVtable {
        destroy: SchedulerTestNestedFloatingDiamondWithChainTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestNestedFloatingDiamondWithChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestNestedFloatingDiamondWithChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestNestedFloatingDiamondWithLoopTest {
    pub base: SchedulerTest,
}

impl SchedulerTestNestedFloatingDiamondWithLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let fv = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let loop_ = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::loop_(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            f,
            start,
        );
        let ind = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let add = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            INT_ADD.p(),
            ind,
            fv,
        );
        let br1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            add,
            loop_,
        );
        let t1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        Node::replace_input(loop_, 1, t1); // close loop.
        Node::replace_input(ind, 1, ind); // close induction variable.
        let m = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f1,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            fv,
            ind,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 21);
    }
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scheduler_test_nested_floating_diamond_with_loop_test_test_info() {
    *SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestNestedFloatingDiamondWithLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedFloatingDiamondWithLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                320,
            ),
            UniquePtrSchedulerTestNestedFloatingDiamondWithLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestNestedFloatingDiamondWithLoopTest>>(TestFactoryImplVtable::<SchedulerTestNestedFloatingDiamondWithLoopTest>::new_scheduler_test_nested_floating_diamond_with_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestNestedFloatingDiamondWithLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestNestedFloatingDiamondWithLoopTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithLoopTest),
    pub delete: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithLoopTest),
    pub set_up: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithLoopTest),
    pub tear_down: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithLoopTest),
    pub test_body: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithLoopTest),
    pub setup: unsafe fn(*mut SchedulerTestNestedFloatingDiamondWithLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestNestedFloatingDiamondWithLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestNestedFloatingDiamondWithLoopTestVtable {
        destroy: SchedulerTestNestedFloatingDiamondWithLoopTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestNestedFloatingDiamondWithLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestNestedFloatingDiamondWithLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestLoopedFloatingDiamond1Test {
    pub base: SchedulerTest,
}

impl SchedulerTestLoopedFloatingDiamond1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let loop_ = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::loop_(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        let ind = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let add =
            TFGraph::new_node_node_operator_node(SchedulerTest::graph(this as *mut SchedulerTest), INT_ADD.p(), ind, c);
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            add,
            loop_,
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let br1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let m1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t1,
            f1,
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            add,
            p0,
            m1,
        );
        Node::replace_input(loop_, 1, t); // close loop.
        Node::replace_input(ind, 1, phi1); // close induction variable.
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            ind,
            start,
            f,
        );
        let end = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ret_,
            f,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 21);
    }
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_looped_floating_diamond1_test_test_info() {
    *SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestLoopedFloatingDiamond1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopedFloatingDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    357,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                357,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                357,
            ),
            UniquePtrSchedulerTestLoopedFloatingDiamond1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestLoopedFloatingDiamond1Test>>(TestFactoryImplVtable::<SchedulerTestLoopedFloatingDiamond1Test>::new_scheduler_test_looped_floating_diamond1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestLoopedFloatingDiamond1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestLoopedFloatingDiamond1TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond1Test),
    pub delete: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond1Test),
    pub set_up: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond1Test),
    pub tear_down: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond1Test),
    pub test_body: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond1Test),
    pub setup: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestLoopedFloatingDiamond1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestLoopedFloatingDiamond1TestVtable {
        destroy: SchedulerTestLoopedFloatingDiamond1Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestLoopedFloatingDiamond1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestLoopedFloatingDiamond1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestLoopedFloatingDiamond2Test {
    pub base: SchedulerTest,
}

impl SchedulerTestLoopedFloatingDiamond2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let loop_ = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::loop_(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        let ind = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let br1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let m1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t1,
            f1,
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            c,
            ind,
            m1,
        );
        let add = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            INT_ADD.p(),
            ind,
            phi1,
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            add,
            loop_,
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        Node::replace_input(loop_, 1, t); // close loop.
        Node::replace_input(ind, 1, add); // close induction variable.
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            ind,
            start,
            f,
        );
        let end = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ret_,
            f,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 21);
    }
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_looped_floating_diamond2_test_test_info() {
    *SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestLoopedFloatingDiamond2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopedFloatingDiamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    393,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                393,
            ),
            UniquePtrSchedulerTestLoopedFloatingDiamond2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestLoopedFloatingDiamond2Test>>(TestFactoryImplVtable::<SchedulerTestLoopedFloatingDiamond2Test>::new_scheduler_test_looped_floating_diamond2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestLoopedFloatingDiamond2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestLoopedFloatingDiamond2TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond2Test),
    pub delete: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond2Test),
    pub set_up: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond2Test),
    pub tear_down: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond2Test),
    pub test_body: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond2Test),
    pub setup: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestLoopedFloatingDiamond2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestLoopedFloatingDiamond2TestVtable {
        destroy: SchedulerTestLoopedFloatingDiamond2Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestLoopedFloatingDiamond2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestLoopedFloatingDiamond2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestLoopedFloatingDiamond3Test {
    pub base: SchedulerTest,
}

impl SchedulerTestLoopedFloatingDiamond3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let loop_ = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::loop_(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        let ind = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let br1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let loop1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::loop_(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            t1,
            start,
        );
        let ind1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let add1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            INT_ADD.p(),
            ind1,
            c,
        );
        let br2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            add1,
            loop1,
        );
        let t2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        let f2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        Node::replace_input(loop1, 1, t2); // close inner loop.
        Node::replace_input(ind1, 1, ind1); // close inner induction variable.
        let m1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            f1,
            f2,
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            c,
            ind1,
            m1,
        );
        let add = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            INT_ADD.p(),
            ind,
            phi1,
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            add,
            loop_,
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        Node::replace_input(loop_, 1, t); // close loop.
        Node::replace_input(ind, 1, add); // close induction variable.
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            ind,
            start,
            f,
        );
        let end = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ret_,
            f,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 29);
    }
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_looped_floating_diamond3_test_test_info() {
    *SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestLoopedFloatingDiamond3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopedFloatingDiamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                430,
            ),
            UniquePtrSchedulerTestLoopedFloatingDiamond3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestLoopedFloatingDiamond3Test>>(TestFactoryImplVtable::<SchedulerTestLoopedFloatingDiamond3Test>::new_scheduler_test_looped_floating_diamond3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestLoopedFloatingDiamond3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestLoopedFloatingDiamond3TestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond3Test),
    pub delete: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond3Test),
    pub set_up: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond3Test),
    pub tear_down: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond3Test),
    pub test_body: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond3Test),
    pub setup: unsafe fn(*mut SchedulerTestLoopedFloatingDiamond3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestLoopedFloatingDiamond3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestLoopedFloatingDiamond3TestVtable {
        destroy: SchedulerTestLoopedFloatingDiamond3Test::destroy,
        delete: |p0| unsafe {
            SchedulerTestLoopedFloatingDiamond3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestLoopedFloatingDiamond3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestPhisPushedDownToDifferentBranchesTest {
    pub base: SchedulerTest,
}

impl SchedulerTestPhisPushedDownToDifferentBranchesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let v1 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        let v2 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        let v3 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 3),
        );
        let v4 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 4),
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let m = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            v1,
            v2,
            m,
        );
        let phi2 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            v3,
            v4,
            m,
        );
        let br2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            p1,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        let f2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        let m2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t2,
            f2,
        );
        let phi3 = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            phi,
            phi2,
            m2,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi3,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 25);
    }
}

pub static SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scheduler_test_phis_pushed_down_to_different_branches_test_test_info() {
    *SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestPhisPushedDownToDifferentBranchesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhisPushedDownToDifferentBranches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                480,
            ),
            UniquePtrSchedulerTestPhisPushedDownToDifferentBranchesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestPhisPushedDownToDifferentBranchesTest>>(TestFactoryImplVtable::<SchedulerTestPhisPushedDownToDifferentBranchesTest>::new_scheduler_test_phis_pushed_down_to_different_branches_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestPhisPushedDownToDifferentBranchesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestPhisPushedDownToDifferentBranchesTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestPhisPushedDownToDifferentBranchesTest),
    pub delete: unsafe fn(*mut SchedulerTestPhisPushedDownToDifferentBranchesTest),
    pub set_up: unsafe fn(*mut SchedulerTestPhisPushedDownToDifferentBranchesTest),
    pub tear_down: unsafe fn(*mut SchedulerTestPhisPushedDownToDifferentBranchesTest),
    pub test_body: unsafe fn(*mut SchedulerTestPhisPushedDownToDifferentBranchesTest),
    pub setup: unsafe fn(*mut SchedulerTestPhisPushedDownToDifferentBranchesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestPhisPushedDownToDifferentBranchesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestPhisPushedDownToDifferentBranchesTestVtable {
        destroy: SchedulerTestPhisPushedDownToDifferentBranchesTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestPhisPushedDownToDifferentBranchesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestPhisPushedDownToDifferentBranchesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBranchHintTrueTest {
    pub base: SchedulerTest,
}

impl SchedulerTestBranchHintTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let tv = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 6),
        );
        let fv = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::True,
                BranchSemantics::Unspecified,
            ),
            p0,
            start,
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let m = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            tv,
            fv,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 14);
        // Make sure the false block is marked as deferred.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, t))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        538,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(t)->deferred()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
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
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, f))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(f)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_branch_hint_true_test_test_info() {
    *SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestBranchHintTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchHintTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                517,
            ),
            UniquePtrSchedulerTestBranchHintTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestBranchHintTrueTest>>(
                    TestFactoryImplVtable::<SchedulerTestBranchHintTrueTest>::new_scheduler_test_branch_hint_true_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestBranchHintTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBranchHintTrueTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestBranchHintTrueTest),
    pub delete: unsafe fn(*mut SchedulerTestBranchHintTrueTest),
    pub set_up: unsafe fn(*mut SchedulerTestBranchHintTrueTest),
    pub tear_down: unsafe fn(*mut SchedulerTestBranchHintTrueTest),
    pub test_body: unsafe fn(*mut SchedulerTestBranchHintTrueTest),
    pub setup: unsafe fn(*mut SchedulerTestBranchHintTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_VTABLE: rt::Const<
    (rt::VTable<SchedulerTestBranchHintTrueTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestBranchHintTrueTestVtable {
        destroy: SchedulerTestBranchHintTrueTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestBranchHintTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestBranchHintTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBranchHintFalseTest {
    pub base: SchedulerTest,
}

impl SchedulerTestBranchHintFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let tv = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 6),
        );
        let fv = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                BranchHint::False,
                BranchSemantics::Unspecified,
            ),
            p0,
            start,
        );
        let t = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_true(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_false(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let m = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            tv,
            fv,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 14);
        // Make sure the true block is marked as deferred.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, t))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        564,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(t)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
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
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, f))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        565,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(f)->deferred()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_branch_hint_false_test_test_info() {
    *SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestBranchHintFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchHintFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    543,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                543,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                543,
            ),
            UniquePtrSchedulerTestBranchHintFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestBranchHintFalseTest>>(TestFactoryImplVtable::<SchedulerTestBranchHintFalseTest>::new_scheduler_test_branch_hint_false_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestBranchHintFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestBranchHintFalseTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestBranchHintFalseTest),
    pub delete: unsafe fn(*mut SchedulerTestBranchHintFalseTest),
    pub set_up: unsafe fn(*mut SchedulerTestBranchHintFalseTest),
    pub tear_down: unsafe fn(*mut SchedulerTestBranchHintFalseTest),
    pub test_body: unsafe fn(*mut SchedulerTestBranchHintFalseTest),
    pub setup: unsafe fn(*mut SchedulerTestBranchHintFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<SchedulerTestBranchHintFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTestBranchHintFalseTestVtable {
        destroy: SchedulerTestBranchHintFalseTest::destroy,
        delete: |p0| unsafe {
            SchedulerTestBranchHintFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SchedulerTestBranchHintFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestCallExceptionTest {
    pub base: SchedulerTest,
}

impl SchedulerTestCallExceptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c1 =
            TFGraph::new_node_operator_node(SchedulerTest::graph(this as *mut SchedulerTest), MOCK_CALL.p(), start);
        let ok1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_success(SchedulerTest::common(this as *mut SchedulerTest)),
            c1,
        );
        let ex1 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_exception(SchedulerTest::common(this as *mut SchedulerTest)),
            c1,
            c1,
        );
        let c2 = TFGraph::new_node_operator_node(SchedulerTest::graph(this as *mut SchedulerTest), MOCK_CALL.p(), ok1);
        let ok2 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_success(SchedulerTest::common(this as *mut SchedulerTest)),
            c2,
        );
        let ex2 = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_exception(SchedulerTest::common(this as *mut SchedulerTest)),
            c2,
            c2,
        );
        let hdl = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ex1,
            ex2,
        );
        let m = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ok2,
            hdl,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Tagged,
                2,
            ),
            c2,
            p0,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            m,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 18);
        // Make sure the exception blocks as well as the handler are deferred.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, ex1))),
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
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        592,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(ex1)->deferred()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, ex2))),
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
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        593,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(ex2)->deferred()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, hdl))),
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
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        594,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(hdl)->deferred()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(Schedule::block(schedule, m))),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        595,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(m)->deferred()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static SCHEDULER_TEST_CALL_EXCEPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_call_exception_test_test_info() {
    *SCHEDULER_TEST_CALL_EXCEPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestCallExceptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrSchedulerTestCallExceptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestCallExceptionTest>>(
                    TestFactoryImplVtable::<SchedulerTestCallExceptionTest>::new_scheduler_test_call_exception_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestCallExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_CALL_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestCallExceptionTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestCallExceptionTest),
    pub delete: unsafe fn(*mut SchedulerTestCallExceptionTest),
    pub set_up: unsafe fn(*mut SchedulerTestCallExceptionTest),
    pub tear_down: unsafe fn(*mut SchedulerTestCallExceptionTest),
    pub test_body: unsafe fn(*mut SchedulerTestCallExceptionTest),
    pub setup: unsafe fn(*mut SchedulerTestCallExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_CALL_EXCEPTION_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerTestCallExceptionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTestCallExceptionTestVtable {
            destroy: SchedulerTestCallExceptionTest::destroy,
            delete: |p0| unsafe {
                SchedulerTestCallExceptionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerTestCallExceptionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestTailCallTest {
    pub base: SchedulerTest,
}

impl SchedulerTestTailCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let call = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            MOCK_TAIL_CALL.p(),
            p0,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            call,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 4);
    }
}

pub static SCHEDULER_TEST_TAIL_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_tail_call_test_test_info() {
    *SCHEDULER_TEST_TAIL_CALL_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSchedulerTestTailCallTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"TailCall".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        599,
                    );
                    t_2.live()
                },
                get_type_id_scheduler_test(),
                SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                    599,
                ),
                SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                    599,
                ),
                UniquePtrSchedulerTestTailCallTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestTailCallTest>>(
                        TestFactoryImplVtable::<SchedulerTestTailCallTest>::new_scheduler_test_tail_call_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SchedulerTestTailCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_TAIL_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestTailCallTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestTailCallTest),
    pub delete: unsafe fn(*mut SchedulerTestTailCallTest),
    pub set_up: unsafe fn(*mut SchedulerTestTailCallTest),
    pub tear_down: unsafe fn(*mut SchedulerTestTailCallTest),
    pub test_body: unsafe fn(*mut SchedulerTestTailCallTest),
    pub setup: unsafe fn(*mut SchedulerTestTailCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_TAIL_CALL_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerTestTailCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTestTailCallTestVtable {
            destroy: SchedulerTestTailCallTest::destroy,
            delete: |p0| unsafe {
                SchedulerTestTailCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerTestTailCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestSwitchTest {
    pub base: SchedulerTest,
}

impl SchedulerTestSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let sw = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::switch(SchedulerTest::common(this as *mut SchedulerTest), 3),
            p0,
            start,
        );
        let c0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_value(SchedulerTest::common(this as *mut SchedulerTest), 0, 0, BranchHint::None),
            sw,
        );
        let v0 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 11),
        );
        let c1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_value(SchedulerTest::common(this as *mut SchedulerTest), 1, 0, BranchHint::None),
            sw,
        );
        let v1 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 22),
        );
        let d = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_default(SchedulerTest::common(this as *mut SchedulerTest), BranchHint::None),
            sw,
        );
        let vd = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 33),
        );
        let m = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 3),
            c0,
            c1,
            d,
        );
        let phi = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Word32,
                3,
            ),
            v0,
            v1,
            vd,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            m,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 17);
    }
}

pub static SCHEDULER_TEST_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_switch_test_test_info() {
    *SCHEDULER_TEST_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestSwitchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Switch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    613,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                613,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                613,
            ),
            UniquePtrSchedulerTestSwitchTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<SchedulerTestSwitchTest>>(TestFactoryImplVtable::<
                        SchedulerTestSwitchTest,
                    >::new_scheduler_test_switch_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) = &raw const SCHEDULER_TEST_SWITCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestSwitchTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestSwitchTest),
    pub delete: unsafe fn(*mut SchedulerTestSwitchTest),
    pub set_up: unsafe fn(*mut SchedulerTestSwitchTest),
    pub tear_down: unsafe fn(*mut SchedulerTestSwitchTest),
    pub test_body: unsafe fn(*mut SchedulerTestSwitchTest),
    pub setup: unsafe fn(*mut SchedulerTestSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_SWITCH_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerTestSwitchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTestSwitchTestVtable {
            destroy: SchedulerTestSwitchTest::destroy,
            delete: |p0| unsafe {
                SchedulerTestSwitchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerTestSwitchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingSwitchTest {
    pub base: SchedulerTest,
}

impl SchedulerTestFloatingSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let sw = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::switch(SchedulerTest::common(this as *mut SchedulerTest), 3),
            p0,
            start,
        );
        let c0 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_value(SchedulerTest::common(this as *mut SchedulerTest), 0, 0, BranchHint::None),
            sw,
        );
        let v0 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 11),
        );
        let c1 = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_value(SchedulerTest::common(this as *mut SchedulerTest), 1, 0, BranchHint::None),
            sw,
        );
        let v1 = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 22),
        );
        let d = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::if_default(SchedulerTest::common(this as *mut SchedulerTest), BranchHint::None),
            sw,
        );
        let vd = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 33),
        );
        let m = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::merge(SchedulerTest::common(this as *mut SchedulerTest), 3),
            c0,
            c1,
            d,
        );
        let phi = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                MachineRepresentation::Word32,
                3,
            ),
            v0,
            v1,
            vd,
            m,
        );
        let zero = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::int32_constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::return_(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 17);
    }
}

pub static SCHEDULER_TEST_FLOATING_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_switch_test_test_info() {
    *SCHEDULER_TEST_FLOATING_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSchedulerTestFloatingSwitchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FloatingSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    638,
                );
                t_2.live()
            },
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                638,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                638,
            ),
            UniquePtrSchedulerTestFloatingSwitchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestFloatingSwitchTest>>(
                    TestFactoryImplVtable::<SchedulerTestFloatingSwitchTest>::new_scheduler_test_floating_switch_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTestFloatingSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_FLOATING_SWITCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingSwitchTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestFloatingSwitchTest),
    pub delete: unsafe fn(*mut SchedulerTestFloatingSwitchTest),
    pub set_up: unsafe fn(*mut SchedulerTestFloatingSwitchTest),
    pub tear_down: unsafe fn(*mut SchedulerTestFloatingSwitchTest),
    pub test_body: unsafe fn(*mut SchedulerTestFloatingSwitchTest),
    pub setup: unsafe fn(*mut SchedulerTestFloatingSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_FLOATING_SWITCH_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerTestFloatingSwitchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTestFloatingSwitchTestVtable {
            destroy: SchedulerTestFloatingSwitchTest::destroy,
            delete: |p0| unsafe {
                SchedulerTestFloatingSwitchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerTestFloatingSwitchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestTerminateTest {
    pub base: SchedulerTest,
}

impl SchedulerTestTerminateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::set_start(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let loop_ = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::loop_(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        Node::replace_input(loop_, 1, loop_); // self loop, NTL.
        let effect = TFGraph::new_node_node_node_operator_3(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::effect_phi(SchedulerTest::common(this as *mut SchedulerTest), 2),
            start,
            start,
            loop_,
        );
        Node::replace_input(effect, 1, effect); // self loop.
        let terminate = TFGraph::new_node_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::terminate(SchedulerTest::common(this as *mut SchedulerTest)),
            effect,
            loop_,
        );
        let end = TFGraph::new_node_operator_node(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::end(SchedulerTest::common(this as *mut SchedulerTest), 1),
            terminate,
        );
        TFGraph::set_end(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::compute_and_verify_schedule(this as *mut SchedulerTest, 6);
        let block = Schedule::block(schedule, loop_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"block".as_ptr(),
                c"schedule->block(effect)".as_ptr(),
                &raw const block,
                &Schedule::block(schedule, effect),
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
                        c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                        679,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_i32(
                &raw mut gtest_ar,
                c"block->rpo_number()".as_ptr(),
                c"0".as_ptr(),
                &BasicBlock::rpo_number(block),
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
                        c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULER_TEST_TERMINATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_terminate_test_test_info() {
    *SCHEDULER_TEST_TERMINATE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrSchedulerTestTerminateTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Terminate".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        663,
                    );
                    t_2.live()
                },
                get_type_id_scheduler_test(),
                SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                    663,
                ),
                SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                    663,
                ),
                UniquePtrSchedulerTestTerminateTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<SchedulerTestTerminateTest>>(
                        TestFactoryImplVtable::<SchedulerTestTerminateTest>::new_scheduler_test_terminate_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SchedulerTestTerminateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SchedulerTest::construct(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULER_TEST_TERMINATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SchedulerTest::destroy(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestTerminateTestVtable {
    pub destroy: unsafe fn(*mut SchedulerTestTerminateTest),
    pub delete: unsafe fn(*mut SchedulerTestTerminateTest),
    pub set_up: unsafe fn(*mut SchedulerTestTerminateTest),
    pub tear_down: unsafe fn(*mut SchedulerTestTerminateTest),
    pub test_body: unsafe fn(*mut SchedulerTestTerminateTest),
    pub setup: unsafe fn(*mut SchedulerTestTerminateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULER_TEST_TERMINATE_TEST_VTABLE: rt::Const<(rt::VTable<SchedulerTestTerminateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTestTerminateTestVtable {
            destroy: SchedulerTestTerminateTest::destroy,
            delete: |p0| unsafe {
                SchedulerTestTerminateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SchedulerTestTerminateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
