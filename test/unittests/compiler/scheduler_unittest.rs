// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/scheduler-unittest.cc

use std::ptr;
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
use crate::lib::ostream::{ostream, shl_3};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::macros::{Use, use_};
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
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_scheduler_test;
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false, expect_false_2,
    expect_ge_4, expect_true, expect_true_2,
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
pub struct SchedulerTest {
    pub base: TestWithIsolateAndZone,
    pub tick_counter: TickCounter,
    pub graph: TFGraph,
    pub common: CommonOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub js: JSOperatorBuilder,
}

rt::derives!(SchedulerTest, base: TestWithIsolateAndZone);

impl SchedulerTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_VTABLE));
        self.m().tick_counter = TickCounter::new();
        self.graph.construct(self.zone());
        self.common.construct(self.zone());
        self.simplified.construct(self.zone());
        self.js.construct(self.zone());
    }

    #[inline]
    pub unsafe fn compute_and_verify_schedule(&self, expected: usize) -> Ptr<Schedule> {
        if V8_FLAGS.trace_turbo.to_value() {
            rt::local!(table = SourcePositionTable::construct(self.graph()));
            rt::local!(table2 = NodeOriginTable::construct(self.graph()));
            rt::object!(t = StdoutStream::construct());
            shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(self.graph(), table, table2)));
        }
        let schedule = Scheduler::compute_schedule(
            self.zone(),
            self.graph(),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::SplitNodes),
            self.tick_counter(),
            Ptr::null(),
        );
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(t, schedule).cast::<ostream>().shl(Some(endl_plain));
        }
        ScheduleVerifier::run(schedule);
        expect_eq!(
            expected.p(),
            Ptr::to(&mut self.get_scheduled_node_count(schedule)),
            usize,
            usize,
            c"expected",
            c"GetScheduledNodeCount(schedule)",
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            50
        );
        schedule
    }

    #[inline]
    pub unsafe fn get_scheduled_node_count(&self, schedule: Ptr<Schedule>) -> usize {
        let mut node_count: usize = 0;
        let range = schedule.rpo_order();
        for block in rt::values(range.begin(), range.end()) {
            node_count = node_count.wrapping_add(block.node_count());
            if !matches!(block.control(), BasicBlockControl::None) {
                node_count = node_count.wrapping_add(1);
            }
        }
        node_count
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph.p() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common.p() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.tick_counter.p() }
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
    type_info: ptr::null(),
    slots: SchedulerTestVtable {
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

pub static HEAP_CONSTANT: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_heap_constant() {
    HEAP_CONSTANT.start().construct(
        IrOpcodeValue::HeapConstant as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"HeapConstant".p(),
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
    INT_ADD.start().construct(
        IrOpcodeValue::Int32Add as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"Int32Add".p(),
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
    MOCK_CALL.start().construct(
        IrOpcodeValue::Call as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockCall".p(),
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
    MOCK_TAIL_CALL.start().construct(
        IrOpcodeValue::TailCall as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockTailCall".p(),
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

rt::derives!(SchedulerTestBuildScheduleEmptyTest, base: SchedulerTest);

impl SchedulerTestBuildScheduleEmptyTest {
    pub unsafe fn test_body(&self) {
        self.graph().set_start(self.graph().new_node_2(self.common().start(0)));
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), self.graph().start()));
        use_!(Use::new(Ptr::to(&mut Scheduler::compute_schedule(
            self.zone(),
            self.graph(),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::NoFlags),
            self.tick_counter(),
            Ptr::null()
        ))));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BuildScheduleEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 92), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestBuildScheduleEmptyTest>(TestFactoryImpl::<SchedulerTestBuildScheduleEmptyTest>::new_scheduler_test_build_schedule_empty_test())).0).release().cast())
    };
}

impl SchedulerTestBuildScheduleEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_BUILD_SCHEDULE_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestBuildScheduleEmptyTestVtable {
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
pub struct SchedulerTestBuildScheduleOneParameterTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestBuildScheduleOneParameterTest, base: SchedulerTest);

impl SchedulerTestBuildScheduleOneParameterTest {
    pub unsafe fn test_body(&self) {
        self.graph().set_start(self.graph().new_node_2(self.common().start(0)));
        let p1 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), self.graph().start());
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            zero,
            p1,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), ret_));
        use_!(Use::new(Ptr::to(&mut Scheduler::compute_schedule(
            self.zone(),
            self.graph(),
            <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(SchedulerFlag::NoFlags),
            self.tick_counter(),
            Ptr::null()
        ))));
    }
}

pub static SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_build_schedule_one_parameter_test_test_info() {
    *SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BuildScheduleOneParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 100), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestBuildScheduleOneParameterTest>(TestFactoryImpl::<SchedulerTestBuildScheduleOneParameterTest>::new_scheduler_test_build_schedule_one_parameter_test())).0).release().cast())
    };
}

impl SchedulerTestBuildScheduleOneParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_BUILD_SCHEDULE_ONE_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestBuildScheduleOneParameterTestVtable {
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

pub unsafe fn create_diamond(graph: Ptr<TFGraph>, common: Ptr<CommonOperatorBuilder>, cond: Ptr<Node>) -> Ptr<Node> {
    let tv = graph.new_node_2(common.int32_constant(6));
    let fv = graph.new_node_2(common.int32_constant(7));
    let br =
        graph.new_node_with_2_nodes(common.branch(BranchHint::None, BranchSemantics::Unspecified), cond, graph.start());
    let t = graph.new_node_with_node(common.if_true(), br);
    let f = graph.new_node_with_node(common.if_false(), br);
    let m = graph.new_node_with_2_nodes(common.merge(2), t, f);
    let phi = graph.new_node_with_3_nodes(common.phi(MachineRepresentation::Tagged, 2), tv, fv, m);
    phi
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTestFloatingDiamond1Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestFloatingDiamond1Test, base: SchedulerTest);

impl SchedulerTestFloatingDiamond1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let d1 = create_diamond(self.graph(), self.common(), p0);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, d1, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(14);
    }
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_diamond1_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FloatingDiamond1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    132,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                132,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                132,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestFloatingDiamond1Test>(
                    TestFactoryImpl::<SchedulerTestFloatingDiamond1Test>::new_scheduler_test_floating_diamond1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestFloatingDiamond1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_FLOATING_DIAMOND1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestFloatingDiamond1TestVtable {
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
pub struct SchedulerTestFloatingDeadDiamond1Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestFloatingDeadDiamond1Test, base: SchedulerTest);

impl SchedulerTestFloatingDeadDiamond1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        create_diamond(self.graph(), self.common(), p0);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, p0, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(5);
    }
}

pub static SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_dead_diamond1_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"FloatingDeadDiamond1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 147), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestFloatingDeadDiamond1Test>(TestFactoryImpl::<SchedulerTestFloatingDeadDiamond1Test>::new_scheduler_test_floating_dead_diamond1_test())).0).release().cast())
    };
}

impl SchedulerTestFloatingDeadDiamond1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_FLOATING_DEAD_DIAMOND1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestFloatingDeadDiamond1TestVtable {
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
pub struct SchedulerTestFloatingDeadDiamond2Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestFloatingDeadDiamond2Test, base: SchedulerTest);

impl SchedulerTestFloatingDeadDiamond2Test {
    pub unsafe fn test_body(&self) {
        let g = self.graph();
        let start = g.new_node_2(self.common().start(1));
        g.set_start(start);
        let n1 = g.new_node_with_node(self.common().parameter(1, Ptr::null()), start);
        let n2 =
            g.new_node_with_2_nodes(self.common().branch(BranchHint::None, BranchSemantics::Unspecified), n1, start);
        let n3 = g.new_node_with_node(self.common().if_true(), n2);
        let n4 = g.new_node_with_node(self.common().if_false(), n2);
        let n5 = g.new_node_2(self.common().int32_constant(-100));
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let n6 = g.new_node_with_4_nodes(self.common().return_(1), zero, n5, start, n4);
        let n7 = g.new_node_2(self.common().int32_constant(0));
        let n8 = g.new_node_with_4_nodes(self.common().return_(1), zero, n7, start, n3);
        let n9 = g.new_node_with_2_nodes(self.common().end(2), n6, n8);
        // Dead nodes
        let n10 = g.new_node_with_2_nodes(self.common().branch(BranchHint::None, BranchSemantics::Unspecified), n1, n3);
        let n11 = g.new_node_with_node(self.common().if_true(), n10);
        let n12 = g.new_node_with_node(self.common().if_false(), n10);
        let n13 = g.new_node_with_2_nodes(self.common().merge(2), n11, n12);
        g.new_node_with_3_nodes(self.common().phi(MachineRepresentation::Word32, 2), n1, n7, n13);
        g.set_end(n9);
        self.compute_and_verify_schedule(11);
    }
}

pub static SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_dead_diamond2_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"FloatingDeadDiamond2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 163), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestFloatingDeadDiamond2Test>(TestFactoryImpl::<SchedulerTestFloatingDeadDiamond2Test>::new_scheduler_test_floating_dead_diamond2_test())).0).release().cast())
    };
}

impl SchedulerTestFloatingDeadDiamond2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_FLOATING_DEAD_DIAMOND2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestFloatingDeadDiamond2TestVtable {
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
pub struct SchedulerTestFloatingDiamond2Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestFloatingDiamond2Test, base: SchedulerTest);

impl SchedulerTestFloatingDiamond2Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let p1 = self.graph().new_node_with_node(self.common().parameter(1, Ptr::null()), start);
        let d1 = create_diamond(self.graph(), self.common(), p0);
        let d2 = create_diamond(self.graph(), self.common(), p1);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), d1, d2);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, add, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(25);
    }
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_diamond2_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FloatingDiamond2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    195,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                195,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                195,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestFloatingDiamond2Test>(
                    TestFactoryImpl::<SchedulerTestFloatingDiamond2Test>::new_scheduler_test_floating_diamond2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestFloatingDiamond2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_FLOATING_DIAMOND2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestFloatingDiamond2TestVtable {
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
pub struct SchedulerTestFloatingDiamond3Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestFloatingDiamond3Test, base: SchedulerTest);

impl SchedulerTestFloatingDiamond3Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let p1 = self.graph().new_node_with_node(self.common().parameter(1, Ptr::null()), start);
        let d1 = create_diamond(self.graph(), self.common(), p0);
        let d2 = create_diamond(self.graph(), self.common(), p1);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), d1, d2);
        let d3 = create_diamond(self.graph(), self.common(), add);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, d3, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(34);
    }
}

pub static SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_diamond3_test_test_info() {
    *SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FloatingDiamond3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    214,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                214,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                214,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestFloatingDiamond3Test>(
                    TestFactoryImpl::<SchedulerTestFloatingDiamond3Test>::new_scheduler_test_floating_diamond3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestFloatingDiamond3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_FLOATING_DIAMOND3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestFloatingDiamond3TestVtable {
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
pub struct SchedulerTestNestedFloatingDiamondsTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestNestedFloatingDiamondsTest, base: SchedulerTest);

impl SchedulerTestNestedFloatingDiamondsTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let fv = self.graph().new_node_2(self.common().int32_constant(7));
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        let map = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element())),
            p0,
            p0,
            start,
            f,
        );
        let br1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            map,
            self.graph().start(),
        );
        let t1 = self.graph().new_node_with_node(self.common().if_true(), br1);
        let f1 = self.graph().new_node_with_node(self.common().if_false(), br1);
        let m1 = self.graph().new_node_with_2_nodes(self.common().merge(2), t1, f1);
        let ttrue = self.graph().new_node_2(self.common().int32_constant(1));
        let ffalse = self.graph().new_node_2(self.common().int32_constant(0));
        let phi1 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), ttrue, ffalse, m1);
        let m = self.graph().new_node_with_2_nodes(self.common().merge(2), t, f);
        let phi = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), fv, phi1, m);
        let ephi1 = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), start, map, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, ephi1, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(24);
    }
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_nested_floating_diamonds_test_test_info() {
    *SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedFloatingDiamonds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 234), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestNestedFloatingDiamondsTest>(TestFactoryImpl::<SchedulerTestNestedFloatingDiamondsTest>::new_scheduler_test_nested_floating_diamonds_test())).0).release().cast())
    };
}

impl SchedulerTestNestedFloatingDiamondsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_NESTED_FLOATING_DIAMONDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestNestedFloatingDiamondsTestVtable {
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
pub struct SchedulerTestNestedFloatingDiamondWithChainTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestNestedFloatingDiamondWithChainTest, base: SchedulerTest);

impl SchedulerTestNestedFloatingDiamondWithChainTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let p1 = self.graph().new_node_with_node(self.common().parameter(1, Ptr::null()), start);
        let c = self.graph().new_node_2(self.common().int32_constant(7));
        let br_a1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t_a1 = self.graph().new_node_with_node(self.common().if_true(), br_a1);
        let f_a1 = self.graph().new_node_with_node(self.common().if_false(), br_a1);
        let m_a1 = self.graph().new_node_with_2_nodes(self.common().merge(2), t_a1, f_a1);
        let phi_a1 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p1, m_a1);
        let br_b1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p1,
            self.graph().start(),
        );
        let t_b1 = self.graph().new_node_with_node(self.common().if_true(), br_b1);
        let f_b1 = self.graph().new_node_with_node(self.common().if_false(), br_b1);
        let m_b1 = self.graph().new_node_with_2_nodes(self.common().merge(2), t_b1, f_b1);
        let phi_b1 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p1, m_b1);
        let br_a2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            phi_b1,
            m_a1,
        );
        let t_a2 = self.graph().new_node_with_node(self.common().if_true(), br_a2);
        let f_a2 = self.graph().new_node_with_node(self.common().if_false(), br_a2);
        let m_a2 = self.graph().new_node_with_2_nodes(self.common().merge(2), t_a2, f_a2);
        let phi_a2 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), phi_b1, c, m_a2);
        let br_b2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            phi_a1,
            m_b1,
        );
        let t_b2 = self.graph().new_node_with_node(self.common().if_true(), br_b2);
        let f_b2 = self.graph().new_node_with_node(self.common().if_false(), br_b2);
        let m_b2 = self.graph().new_node_with_2_nodes(self.common().merge(2), t_b2, f_b2);
        let phi_b2 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), phi_a1, c, m_b2);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), phi_a2, phi_b2);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, add, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(37);
    }
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_scheduler_test_nested_floating_diamond_with_chain_test_test_info() {
    *SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedFloatingDiamondWithChain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 273)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 273), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestNestedFloatingDiamondWithChainTest>(TestFactoryImpl::<SchedulerTestNestedFloatingDiamondWithChainTest>::new_scheduler_test_nested_floating_diamond_with_chain_test())).0).release().cast())
    };
}

impl SchedulerTestNestedFloatingDiamondWithChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestNestedFloatingDiamondWithChainTestVtable {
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
pub struct SchedulerTestNestedFloatingDiamondWithLoopTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestNestedFloatingDiamondWithLoopTest, base: SchedulerTest);

impl SchedulerTestNestedFloatingDiamondWithLoopTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let fv = self.graph().new_node_2(self.common().int32_constant(7));
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        let loop_ =
            self.graph().new_node_with_2_nodes(self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())), f, start);
        let ind =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p0, loop_);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), ind, fv);
        let br1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            add,
            loop_,
        );
        let t1 = self.graph().new_node_with_node(self.common().if_true(), br1);
        let f1 = self.graph().new_node_with_node(self.common().if_false(), br1);
        loop_.replace_input(1, t1); // close loop.
        ind.replace_input(1, ind); // close induction variable.
        let m = self.graph().new_node_with_2_nodes(self.common().merge(2), t, f1);
        let phi = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), fv, ind, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(21);
    }
}

pub static SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_scheduler_test_nested_floating_diamond_with_loop_test_test_info() {
    *SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedFloatingDiamondWithLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 320)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 320), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 320), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestNestedFloatingDiamondWithLoopTest>(TestFactoryImpl::<SchedulerTestNestedFloatingDiamondWithLoopTest>::new_scheduler_test_nested_floating_diamond_with_loop_test())).0).release().cast())
    };
}

impl SchedulerTestNestedFloatingDiamondWithLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_NESTED_FLOATING_DIAMOND_WITH_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestNestedFloatingDiamondWithLoopTestVtable {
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
pub struct SchedulerTestLoopedFloatingDiamond1Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestLoopedFloatingDiamond1Test, base: SchedulerTest);

impl SchedulerTestLoopedFloatingDiamond1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let c = self.graph().new_node_2(self.common().int32_constant(7));
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            start,
            start,
        );
        let ind =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p0, loop_);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), ind, c);
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            add,
            loop_,
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        let br1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t1 = self.graph().new_node_with_node(self.common().if_true(), br1);
        let f1 = self.graph().new_node_with_node(self.common().if_false(), br1);
        let m1 = self.graph().new_node_with_2_nodes(self.common().merge(2), t1, f1);
        let phi1 = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), add, p0, m1);
        loop_.replace_input(1, t); // close loop.
        ind.replace_input(1, phi1); // close induction variable.
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, ind, start, f);
        let end = self.graph().new_node_with_2_nodes(self.common().end(2), ret_, f);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(21);
    }
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_looped_floating_diamond1_test_test_info() {
    *SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopedFloatingDiamond1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 357)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 357), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 357), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestLoopedFloatingDiamond1Test>(TestFactoryImpl::<SchedulerTestLoopedFloatingDiamond1Test>::new_scheduler_test_looped_floating_diamond1_test())).0).release().cast())
    };
}

impl SchedulerTestLoopedFloatingDiamond1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestLoopedFloatingDiamond1TestVtable {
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
pub struct SchedulerTestLoopedFloatingDiamond2Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestLoopedFloatingDiamond2Test, base: SchedulerTest);

impl SchedulerTestLoopedFloatingDiamond2Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let c = self.graph().new_node_2(self.common().int32_constant(7));
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            start,
            start,
        );
        let ind =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p0, loop_);
        let br1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t1 = self.graph().new_node_with_node(self.common().if_true(), br1);
        let f1 = self.graph().new_node_with_node(self.common().if_false(), br1);
        let m1 = self.graph().new_node_with_2_nodes(self.common().merge(2), t1, f1);
        let phi1 = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), c, ind, m1);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), ind, phi1);
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            add,
            loop_,
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        loop_.replace_input(1, t); // close loop.
        ind.replace_input(1, add); // close induction variable.
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, ind, start, f);
        let end = self.graph().new_node_with_2_nodes(self.common().end(2), ret_, f);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(21);
    }
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_looped_floating_diamond2_test_test_info() {
    *SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopedFloatingDiamond2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 393)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 393), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 393), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestLoopedFloatingDiamond2Test>(TestFactoryImpl::<SchedulerTestLoopedFloatingDiamond2Test>::new_scheduler_test_looped_floating_diamond2_test())).0).release().cast())
    };
}

impl SchedulerTestLoopedFloatingDiamond2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestLoopedFloatingDiamond2TestVtable {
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
pub struct SchedulerTestLoopedFloatingDiamond3Test {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestLoopedFloatingDiamond3Test, base: SchedulerTest);

impl SchedulerTestLoopedFloatingDiamond3Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let c = self.graph().new_node_2(self.common().int32_constant(7));
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            start,
            start,
        );
        let ind =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p0, loop_);
        let br1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t1 = self.graph().new_node_with_node(self.common().if_true(), br1);
        let f1 = self.graph().new_node_with_node(self.common().if_false(), br1);
        let loop1 =
            self.graph().new_node_with_2_nodes(self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())), t1, start);
        let ind1 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p0, loop_);
        let add1 = self.graph().new_node_with_2_nodes(INT_ADD.p(), ind1, c);
        let br2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            add1,
            loop1,
        );
        let t2 = self.graph().new_node_with_node(self.common().if_true(), br2);
        let f2 = self.graph().new_node_with_node(self.common().if_false(), br2);
        loop1.replace_input(1, t2); // close inner loop.
        ind1.replace_input(1, ind1); // close inner induction variable.
        let m1 = self.graph().new_node_with_2_nodes(self.common().merge(2), f1, f2);
        let phi1 = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), c, ind1, m1);
        let add = self.graph().new_node_with_2_nodes(INT_ADD.p(), ind, phi1);
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            add,
            loop_,
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        loop_.replace_input(1, t); // close loop.
        ind.replace_input(1, add); // close induction variable.
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, ind, start, f);
        let end = self.graph().new_node_with_2_nodes(self.common().end(2), ret_, f);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(29);
    }
}

pub static SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_looped_floating_diamond3_test_test_info() {
    *SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopedFloatingDiamond3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 430)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 430), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 430), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestLoopedFloatingDiamond3Test>(TestFactoryImpl::<SchedulerTestLoopedFloatingDiamond3Test>::new_scheduler_test_looped_floating_diamond3_test())).0).release().cast())
    };
}

impl SchedulerTestLoopedFloatingDiamond3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_LOOPED_FLOATING_DIAMOND3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestLoopedFloatingDiamond3TestVtable {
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
pub struct SchedulerTestPhisPushedDownToDifferentBranchesTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestPhisPushedDownToDifferentBranchesTest, base: SchedulerTest);

impl SchedulerTestPhisPushedDownToDifferentBranchesTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(2));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let p1 = self.graph().new_node_with_node(self.common().parameter(1, Ptr::null()), start);
        let v1 = self.graph().new_node_2(self.common().int32_constant(1));
        let v2 = self.graph().new_node_2(self.common().int32_constant(2));
        let v3 = self.graph().new_node_2(self.common().int32_constant(3));
        let v4 = self.graph().new_node_2(self.common().int32_constant(4));
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p0,
            self.graph().start(),
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        let m = self.graph().new_node_with_2_nodes(self.common().merge(2), t, f);
        let phi = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), v1, v2, m);
        let phi2 = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), v3, v4, m);
        let br2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            p1,
            self.graph().start(),
        );
        let t2 = self.graph().new_node_with_node(self.common().if_true(), br2);
        let f2 = self.graph().new_node_with_node(self.common().if_false(), br2);
        let m2 = self.graph().new_node_with_2_nodes(self.common().merge(2), t2, f2);
        let phi3 =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), phi, phi2, m2);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi3, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(25);
    }
}

pub static SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_scheduler_test_phis_pushed_down_to_different_branches_test_test_info() {
    *SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhisPushedDownToDifferentBranches".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 480)).0), get_type_id_scheduler_test(), SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 480), SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/scheduler-unittest.cc".p(), 480), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestPhisPushedDownToDifferentBranchesTest>(TestFactoryImpl::<SchedulerTestPhisPushedDownToDifferentBranchesTest>::new_scheduler_test_phis_pushed_down_to_different_branches_test())).0).release().cast())
    };
}

impl SchedulerTestPhisPushedDownToDifferentBranchesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCHEDULER_TEST_PHIS_PUSHED_DOWN_TO_DIFFERENT_BRANCHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestPhisPushedDownToDifferentBranchesTestVtable {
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
pub struct SchedulerTestBranchHintTrueTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestBranchHintTrueTest, base: SchedulerTest);

impl SchedulerTestBranchHintTrueTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let tv = self.graph().new_node_2(self.common().int32_constant(6));
        let fv = self.graph().new_node_2(self.common().int32_constant(7));
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            p0,
            start,
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        let m = self.graph().new_node_with_2_nodes(self.common().merge(2), t, f);
        let phi = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), tv, fv, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        let schedule = self.compute_and_verify_schedule(14);
        // Make sure the false block is marked as deferred.
        expect_false!(
            schedule.block(t).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(t)->deferred()",
            538
        );
        expect_true_2!(
            schedule.block(f).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(f)->deferred()",
            539
        );
    }
}

pub static SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_branch_hint_true_test_test_info() {
    *SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BranchHintTrue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    517,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                517,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                517,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestBranchHintTrueTest>(
                    TestFactoryImpl::<SchedulerTestBranchHintTrueTest>::new_scheduler_test_branch_hint_true_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestBranchHintTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_BRANCH_HINT_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestBranchHintTrueTestVtable {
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
pub struct SchedulerTestBranchHintFalseTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestBranchHintFalseTest, base: SchedulerTest);

impl SchedulerTestBranchHintFalseTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let tv = self.graph().new_node_2(self.common().int32_constant(6));
        let fv = self.graph().new_node_2(self.common().int32_constant(7));
        let br = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            p0,
            start,
        );
        let t = self.graph().new_node_with_node(self.common().if_true(), br);
        let f = self.graph().new_node_with_node(self.common().if_false(), br);
        let m = self.graph().new_node_with_2_nodes(self.common().merge(2), t, f);
        let phi = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), tv, fv, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        let schedule = self.compute_and_verify_schedule(14);
        // Make sure the true block is marked as deferred.
        expect_true!(
            schedule.block(t).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(t)->deferred()",
            564
        );
        expect_false_2!(
            schedule.block(f).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(f)->deferred()",
            565
        );
    }
}

pub static SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_branch_hint_false_test_test_info() {
    *SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BranchHintFalse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    543,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                543,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                543,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestBranchHintFalseTest>(
                    TestFactoryImpl::<SchedulerTestBranchHintFalseTest>::new_scheduler_test_branch_hint_false_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestBranchHintFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_BRANCH_HINT_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SchedulerTestBranchHintFalseTestVtable {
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
pub struct SchedulerTestCallExceptionTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestCallExceptionTest, base: SchedulerTest);

impl SchedulerTestCallExceptionTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let c1 = self.graph().new_node_with_node(MOCK_CALL.p(), start);
        let ok1 = self.graph().new_node_with_node(self.common().if_success(), c1);
        let ex1 = self.graph().new_node_with_2_nodes(self.common().if_exception(), c1, c1);
        let c2 = self.graph().new_node_with_node(MOCK_CALL.p(), ok1);
        let ok2 = self.graph().new_node_with_node(self.common().if_success(), c2);
        let ex2 = self.graph().new_node_with_2_nodes(self.common().if_exception(), c2, c2);
        let hdl = self.graph().new_node_with_2_nodes(self.common().merge(2), ex1, ex2);
        let m = self.graph().new_node_with_2_nodes(self.common().merge(2), ok2, hdl);
        let phi = self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), c2, p0, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, start, m);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        let schedule = self.compute_and_verify_schedule(18);
        // Make sure the exception blocks as well as the handler are deferred.
        expect_true!(
            schedule.block(ex1).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(ex1)->deferred()",
            592
        );
        expect_true!(
            schedule.block(ex2).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(ex2)->deferred()",
            593
        );
        expect_true!(
            schedule.block(hdl).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(hdl)->deferred()",
            594
        );
        expect_false_2!(
            schedule.block(m).deferred(),
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            c"schedule->block(m)->deferred()",
            595
        );
    }
}

pub static SCHEDULER_TEST_CALL_EXCEPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_call_exception_test_test_info() {
    *SCHEDULER_TEST_CALL_EXCEPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CallException".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    569,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                569,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                569,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestCallExceptionTest>(
                    TestFactoryImpl::<SchedulerTestCallExceptionTest>::new_scheduler_test_call_exception_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestCallExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_CALL_EXCEPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerTestCallExceptionTestVtable {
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
pub struct SchedulerTestTailCallTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestTailCallTest, base: SchedulerTest);

impl SchedulerTestTailCallTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let call = self.graph().new_node_with_3_nodes(MOCK_TAIL_CALL.p(), p0, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), call);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(4);
    }
}

pub static SCHEDULER_TEST_TAIL_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_tail_call_test_test_info() {
    *SCHEDULER_TEST_TAIL_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TailCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    599,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                599,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                599,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestTailCallTest>(
                    TestFactoryImpl::<SchedulerTestTailCallTest>::new_scheduler_test_tail_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestTailCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_TAIL_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerTestTailCallTestVtable {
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
pub struct SchedulerTestSwitchTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestSwitchTest, base: SchedulerTest);

impl SchedulerTestSwitchTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let sw = self.graph().new_node_with_2_nodes(self.common().switch(3), p0, start);
        let c0 = self.graph().new_node_with_node(self.common().if_value(0, 0, BranchHint::None), sw);
        let v0 = self.graph().new_node_2(self.common().int32_constant(11));
        let c1 = self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), sw);
        let v1 = self.graph().new_node_2(self.common().int32_constant(22));
        let d = self.graph().new_node_with_node(self.common().if_default(BranchHint::None), sw);
        let vd = self.graph().new_node_2(self.common().int32_constant(33));
        let m = self.graph().new_node_with_3_nodes(self.common().merge(3), c0, c1, d);
        let phi =
            self.graph().new_node_with_4_nodes(self.common().phi(MachineRepresentation::Word32, 3), v0, v1, vd, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, start, m);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(17);
    }
}

pub static SCHEDULER_TEST_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_switch_test_test_info() {
    *SCHEDULER_TEST_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Switch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    613,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                613,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                613,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestSwitchTest>(TestFactoryImpl::<
                    SchedulerTestSwitchTest,
                >::new_scheduler_test_switch_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerTestSwitchTestVtable {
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
pub struct SchedulerTestFloatingSwitchTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestFloatingSwitchTest, base: SchedulerTest);

impl SchedulerTestFloatingSwitchTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let p0 = self.graph().new_node_with_node(self.common().parameter(0, Ptr::null()), start);
        let sw = self.graph().new_node_with_2_nodes(self.common().switch(3), p0, start);
        let c0 = self.graph().new_node_with_node(self.common().if_value(0, 0, BranchHint::None), sw);
        let v0 = self.graph().new_node_2(self.common().int32_constant(11));
        let c1 = self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), sw);
        let v1 = self.graph().new_node_2(self.common().int32_constant(22));
        let d = self.graph().new_node_with_node(self.common().if_default(BranchHint::None), sw);
        let vd = self.graph().new_node_2(self.common().int32_constant(33));
        let m = self.graph().new_node_with_3_nodes(self.common().merge(3), c0, c1, d);
        let phi =
            self.graph().new_node_with_4_nodes(self.common().phi(MachineRepresentation::Word32, 3), v0, v1, vd, m);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, start, start);
        let end = self.graph().new_node_with_node(self.common().end(1), ret_);
        self.graph().set_end(end);
        self.compute_and_verify_schedule(17);
    }
}

pub static SCHEDULER_TEST_FLOATING_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_floating_switch_test_test_info() {
    *SCHEDULER_TEST_FLOATING_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FloatingSwitch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    638,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                638,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                638,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestFloatingSwitchTest>(
                    TestFactoryImpl::<SchedulerTestFloatingSwitchTest>::new_scheduler_test_floating_switch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestFloatingSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_FLOATING_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerTestFloatingSwitchTestVtable {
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
pub struct SchedulerTestTerminateTest {
    pub base: SchedulerTest,
}

rt::derives!(SchedulerTestTerminateTest, base: SchedulerTest);

impl SchedulerTestTerminateTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(1));
        self.graph().set_start(start);
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            start,
            start,
        );
        loop_.replace_input(1, loop_); // self loop, NTL.
        let effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), start, start, loop_);
        effect.replace_input(1, effect); // self loop.
        let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), effect, loop_);
        let end = self.graph().new_node_with_node(self.common().end(1), terminate);
        self.graph().set_end(end);
        let schedule = self.compute_and_verify_schedule(6);
        let block = schedule.block(loop_);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"block".p(), c"schedule->block(effect)".p(), block.p(), Ptr::to(&mut schedule.block(effect))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                        679,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ge_4!(
            Ptr::to(&mut block.rpo_number()),
            Ptr::to(&mut 0),
            c"block->rpo_number()",
            c"0",
            c"../../test/unittests/compiler/scheduler-unittest.cc",
            680
        );
    }
}

pub static SCHEDULER_TEST_TERMINATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scheduler_test_terminate_test_test_info() {
    *SCHEDULER_TEST_TERMINATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SchedulerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Terminate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    663,
                ))
                .0,
            ),
            get_type_id_scheduler_test(),
            SuiteApiResolver::<SchedulerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                663,
            ),
            SuiteApiResolver::<SchedulerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".p(),
                663,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSchedulerTestTerminateTest>(
                    TestFactoryImpl::<SchedulerTestTerminateTest>::new_scheduler_test_terminate_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SchedulerTestTerminateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SchedulerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULER_TEST_TERMINATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SchedulerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: SchedulerTestTerminateTestVtable {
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
