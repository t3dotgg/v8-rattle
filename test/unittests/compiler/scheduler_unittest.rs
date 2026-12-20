// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/scheduler-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::Use;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsJSON_TFGraph_ref;
use crate::src::compiler::verifier::ScheduleVerifier;
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_5cdde};
use crate::src::copies::lib::__ostream::basic_ostream::{endl_i8_char_traits_i8, op_shl_StdoutStream_Schedule_0};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::internal_ZoneVector_BasicBlock_ptr_6b328;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_1308_712_61308, __Cr_unique_ptr_34b5_534b5, __Cr_unique_ptr_7c19_c7c19,
    __Cr_unique_ptr_d5a1_1d5a1, make_unique_046a, make_unique_245c, make_unique_2946, make_unique_3b5c,
    make_unique_476c, make_unique_49c8, make_unique_4a39, make_unique_6d19, make_unique_7126, make_unique_71d8,
    make_unique_72b2, make_unique_7731, make_unique_7ab4, make_unique_7b40, make_unique_8d7a, make_unique_a455,
    make_unique_ab89, make_unique_d2bd, make_unique_ef44, make_unique_f0f9, unique_ptr_0297, unique_ptr_0f08,
    unique_ptr_10b0, unique_ptr_1a54, unique_ptr_237c, unique_ptr_3f2d, unique_ptr_4797, unique_ptr_6737,
    unique_ptr_971a, unique_ptr_9b86, unique_ptr_a4e4, unique_ptr_c5aa, unique_ptr_c8ee, unique_ptr_c95a,
    unique_ptr_cfaf, unique_ptr_d153, unique_ptr_e7bd, unique_ptr_fd0b,
};
use crate::test_::unittests::copies::lib::__ostream::basic_ostream::op_shl_StdoutStream_GraphAsJSON_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_SchedulerTest, SuiteApiResolver_SchedulerTest,
};
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest {
    pub base: TestWithIsolateAndZone,
    pub tick_counter_: TickCounter,
    pub graph_: TFGraph,
    pub common_: CommonOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
    pub js_: JSOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest),
    pub delete: unsafe fn(*mut SchedulerTest),
    pub SetUp: unsafe fn(*mut SchedulerTest),
    pub TearDown: unsafe fn(*mut SchedulerTest),
    pub TestBody: unsafe fn(*mut SchedulerTest),
    pub Setup: unsafe fn(*mut SchedulerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_VTABLE: rt::Const<(rt::VTable<SchedulerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_vtable {
        destroy: SchedulerTest::dtor,
        delete: |p0| unsafe {
            SchedulerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const SchedulerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).tick_counter_ = TickCounter::new();
        TFGraph::ctor(&raw mut (*this).graph_, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        CommonOperatorBuilder::ctor(
            &raw mut (*this).common_,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        JSOperatorBuilder::ctor(
            &raw mut (*this).js_,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
    }

    #[inline]
    pub unsafe fn ComputeAndVerifySchedule(this: *mut Self, expected: usize) -> *mut Schedule {
        if (*v8_flags.p()).trace_turbo.to_bool() {
            let mut table = rt::room!(SourcePositionTable);
            SourcePositionTable::ctor(&raw mut table, Self::graph(this));
            let mut table2 = rt::room!(NodeOriginTable);
            NodeOriginTable::ctor_TFGraph_ptr(&raw mut table2, Self::graph(this));
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_GraphAsJSON_0(
                    t_1.live(),
                    &AsJSON_TFGraph_ref(Self::graph(this), &raw mut table, &raw mut table2),
                )
            };
        }
        let schedule = Scheduler::ComputeSchedule(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Self::graph(this),
            base_Flags_Flag_u32_5cdde::new_Flag(Scheduler::kSplitNodes),
            Self::tick_counter(this),
            std::ptr::null::<ProfileDataFromFile>(),
        );
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::large_temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Schedule_0(t_2.live(), schedule) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        ScheduleVerifier::Run(schedule);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"GetScheduledNodeCount(schedule)".as_ptr(),
                &raw const expected,
                &Self::GetScheduledNodeCount(this, schedule),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        schedule
    }

    #[inline]
    pub unsafe fn GetScheduledNodeCount(this: *mut Self, schedule: *const Schedule) -> usize {
        let mut node_count: usize = 0;
        let range_1: *const internal_ZoneVector_BasicBlock_ptr_6b328 = Schedule::rpo_order_const(schedule);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin_const(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end_const(range_1),
        ) {
            node_count = node_count.wrapping_add(BasicBlock::NodeCount(block));
            if BasicBlock::control(block) as i32 != BasicBlock::kNone as i32 {
                node_count = node_count.wrapping_add(1);
            }
        }
        node_count
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph_ }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter_ }
}

pub static kHeapConstant: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kHeapConstant() {
    Operator::ctor(
        kHeapConstant.start(),
        IrOpcode::kHeapConstant as u16,
        Flags_Property_u8::new_Property(Operator::kPure),
        c"HeapConstant".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kIntAdd: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kIntAdd() {
    Operator::ctor(
        kIntAdd.start(),
        IrOpcode::kInt32Add as u16,
        Flags_Property_u8::new_Property(Operator::kPure),
        c"Int32Add".as_ptr(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kMockCall: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockCall() {
    Operator::ctor(
        kMockCall.start(),
        IrOpcode::kCall as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
        c"MockCall".as_ptr(),
        0,
        0,
        1,
        1,
        1,
        2,
    );
}

pub static kMockTailCall: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockTailCall() {
    Operator::ctor(
        kMockTailCall.start(),
        IrOpcode::kTailCall as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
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
pub struct SchedulerTest_BuildScheduleEmpty_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BuildScheduleEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_BuildScheduleEmpty_Test),
    pub delete: unsafe fn(*mut SchedulerTest_BuildScheduleEmpty_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_BuildScheduleEmpty_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_BuildScheduleEmpty_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_BuildScheduleEmpty_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_BuildScheduleEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_BuildScheduleEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_BuildScheduleEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_BuildScheduleEmpty_Test_vtable {
        destroy: SchedulerTest_BuildScheduleEmpty_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_BuildScheduleEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_BuildScheduleEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_BuildScheduleEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_BuildScheduleEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TFGraph::SetStart(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::NewNode(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 0),
            ),
        );
        TFGraph::SetEnd(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::NewNode_Node_ptr(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
                TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
            ),
        );
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_Schedule_ptr(&mut Scheduler::ComputeSchedule(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            SchedulerTest::graph(this as *mut SchedulerTest),
            base_Flags_Flag_u32_5cdde::new_Flag(Scheduler::kNoFlags),
            SchedulerTest::tick_counter(this as *mut SchedulerTest),
            std::ptr::null::<ProfileDataFromFile>(),
        ))];
    }
}

pub static SchedulerTest_BuildScheduleEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_BuildScheduleEmpty_Test_test_info_() {
    *SchedulerTest_BuildScheduleEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f08);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuildScheduleEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_0f08::release({
                *t_4.p() = __Cr_make_unique_1308_712_61308();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_BuildScheduleEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BuildScheduleOneParameter_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BuildScheduleOneParameter_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_BuildScheduleOneParameter_Test),
    pub delete: unsafe fn(*mut SchedulerTest_BuildScheduleOneParameter_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_BuildScheduleOneParameter_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_BuildScheduleOneParameter_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_BuildScheduleOneParameter_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_BuildScheduleOneParameter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_BuildScheduleOneParameter_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_BuildScheduleOneParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_BuildScheduleOneParameter_Test_vtable {
        destroy: SchedulerTest_BuildScheduleOneParameter_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_BuildScheduleOneParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_BuildScheduleOneParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_BuildScheduleOneParameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_BuildScheduleOneParameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TFGraph::SetStart(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::NewNode(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 0),
            ),
        );
        let p1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            p1,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        TFGraph::SetEnd(
            SchedulerTest::graph(this as *mut SchedulerTest),
            TFGraph::NewNode_Node_ptr(
                SchedulerTest::graph(this as *mut SchedulerTest),
                CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
                ret_,
            ),
        );
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_Schedule_ptr(&mut Scheduler::ComputeSchedule(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            SchedulerTest::graph(this as *mut SchedulerTest),
            base_Flags_Flag_u32_5cdde::new_Flag(Scheduler::kNoFlags),
            SchedulerTest::tick_counter(this as *mut SchedulerTest),
            std::ptr::null::<ProfileDataFromFile>(),
        ))];
    }
}

pub static SchedulerTest_BuildScheduleOneParameter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_BuildScheduleOneParameter_Test_test_info_() {
    *SchedulerTest_BuildScheduleOneParameter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6737);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuildScheduleOneParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_6737::release({
                *t_4.p() = make_unique_245c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_BuildScheduleOneParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

pub unsafe fn CreateDiamond(graph: *mut TFGraph, common: *mut CommonOperatorBuilder, cond: *mut Node) -> *mut Node {
    let tv = TFGraph::NewNode(graph, CommonOperatorBuilder::Int32Constant(common, 6));
    let fv = TFGraph::NewNode(graph, CommonOperatorBuilder::Int32Constant(common, 7));
    let br = TFGraph::NewNode_Node_ptr_Node_ptr(
        graph,
        CommonOperatorBuilder::Branch(common, branch_hint::kNone, branch_semantics::kUnspecified),
        cond,
        TFGraph::start(graph),
    );
    let t = TFGraph::NewNode_Node_ptr(graph, CommonOperatorBuilder::IfTrue(common), br);
    let f = TFGraph::NewNode_Node_ptr(graph, CommonOperatorBuilder::IfFalse(common), br);
    let m = TFGraph::NewNode_Node_ptr_Node_ptr(graph, CommonOperatorBuilder::Merge(common, 2), t, f);
    let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
        graph,
        CommonOperatorBuilder::Phi(common, machine_representation::kTagged, 2),
        tv,
        fv,
        m,
    );
    phi
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDiamond1_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDiamond1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_FloatingDiamond1_Test),
    pub delete: unsafe fn(*mut SchedulerTest_FloatingDiamond1_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_FloatingDiamond1_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_FloatingDiamond1_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_FloatingDiamond1_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_FloatingDiamond1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_FloatingDiamond1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_FloatingDiamond1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_FloatingDiamond1_Test_vtable {
        destroy: SchedulerTest_FloatingDiamond1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_FloatingDiamond1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_FloatingDiamond1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_FloatingDiamond1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_FloatingDiamond1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            d1,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 14);
    }
}

pub static SchedulerTest_FloatingDiamond1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_FloatingDiamond1_Test_test_info_() {
    *SchedulerTest_FloatingDiamond1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7c19_c7c19);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FloatingDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                132,
            ),
            __Cr_unique_ptr_7c19_c7c19::release({
                *t_4.p() = make_unique_7ab4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_FloatingDiamond1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDeadDiamond1_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDeadDiamond1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond1_Test),
    pub delete: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond1_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond1_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond1_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond1_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_FloatingDeadDiamond1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_FloatingDeadDiamond1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_FloatingDeadDiamond1_Test_vtable {
        destroy: SchedulerTest_FloatingDeadDiamond1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_FloatingDeadDiamond1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_FloatingDeadDiamond1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_FloatingDeadDiamond1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_FloatingDeadDiamond1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            p0,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 5);
    }
}

pub static SchedulerTest_FloatingDeadDiamond1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_FloatingDeadDiamond1_Test_test_info_() {
    *SchedulerTest_FloatingDeadDiamond1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a54);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FloatingDeadDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_1a54::release({
                *t_4.p() = make_unique_a455();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_FloatingDeadDiamond1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDeadDiamond2_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDeadDiamond2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond2_Test),
    pub delete: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond2_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond2_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond2_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond2_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_FloatingDeadDiamond2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_FloatingDeadDiamond2_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_FloatingDeadDiamond2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_FloatingDeadDiamond2_Test_vtable {
        destroy: SchedulerTest_FloatingDeadDiamond2_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_FloatingDeadDiamond2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_FloatingDeadDiamond2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_FloatingDeadDiamond2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_FloatingDeadDiamond2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let g = SchedulerTest::graph(this as *mut SchedulerTest);
        let start =
            TFGraph::NewNode(g, CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1));
        TFGraph::SetStart(g, start);
        let n1 = TFGraph::NewNode_Node_ptr(
            g,
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            g,
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            n1,
            start,
        );
        let n3 = TFGraph::NewNode_Node_ptr(
            g,
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            n2,
        );
        let n4 = TFGraph::NewNode_Node_ptr(
            g,
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            n2,
        );
        let n5 = TFGraph::NewNode(
            g,
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), -100),
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let n6 = TFGraph::NewNode_Node_ptr_7d0a(
            g,
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            n5,
            start,
            n4,
        );
        let n7 = TFGraph::NewNode(
            g,
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let n8 = TFGraph::NewNode_Node_ptr_7d0a(
            g,
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            n7,
            start,
            n3,
        );
        let n9 = TFGraph::NewNode_Node_ptr_Node_ptr(
            g,
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 2),
            n6,
            n8,
        );
        // Dead nodes
        let n10 = TFGraph::NewNode_Node_ptr_Node_ptr(
            g,
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            n1,
            n3,
        );
        let n11 = TFGraph::NewNode_Node_ptr(
            g,
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            n10,
        );
        let n12 = TFGraph::NewNode_Node_ptr(
            g,
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            n10,
        );
        let n13 = TFGraph::NewNode_Node_ptr_Node_ptr(
            g,
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            n11,
            n12,
        );
        let n14 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            g,
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kWord32,
                2,
            ),
            n1,
            n7,
            n13,
        );
        TFGraph::SetEnd(g, n9);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 11);
    }
}

pub static SchedulerTest_FloatingDeadDiamond2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_FloatingDeadDiamond2_Test_test_info_() {
    *SchedulerTest_FloatingDeadDiamond2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a4e4);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FloatingDeadDiamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_a4e4::release({
                *t_4.p() = make_unique_6d19();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_FloatingDeadDiamond2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDiamond2_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDiamond2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_FloatingDiamond2_Test),
    pub delete: unsafe fn(*mut SchedulerTest_FloatingDiamond2_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_FloatingDiamond2_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_FloatingDiamond2_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_FloatingDiamond2_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_FloatingDiamond2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_FloatingDiamond2_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_FloatingDiamond2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_FloatingDiamond2_Test_vtable {
        destroy: SchedulerTest_FloatingDiamond2_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_FloatingDiamond2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_FloatingDiamond2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_FloatingDiamond2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_FloatingDiamond2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let d2 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p1,
        );
        let add =
            TFGraph::NewNode_Node_ptr_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kIntAdd.p(), d1, d2);
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            add,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 25);
    }
}

pub static SchedulerTest_FloatingDiamond2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_FloatingDiamond2_Test_test_info_() {
    *SchedulerTest_FloatingDiamond2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfaf);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FloatingDiamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    195,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                195,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                195,
            ),
            unique_ptr_cfaf::release({
                *t_4.p() = make_unique_4a39();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_FloatingDiamond2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDiamond3_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingDiamond3_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_FloatingDiamond3_Test),
    pub delete: unsafe fn(*mut SchedulerTest_FloatingDiamond3_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_FloatingDiamond3_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_FloatingDiamond3_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_FloatingDiamond3_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_FloatingDiamond3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_FloatingDiamond3_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_FloatingDiamond3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_FloatingDiamond3_Test_vtable {
        destroy: SchedulerTest_FloatingDiamond3_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_FloatingDiamond3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_FloatingDiamond3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_FloatingDiamond3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_FloatingDiamond3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let d1 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p0,
        );
        let d2 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            p1,
        );
        let add =
            TFGraph::NewNode_Node_ptr_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kIntAdd.p(), d1, d2);
        let d3 = CreateDiamond(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SchedulerTest::common(this as *mut SchedulerTest),
            add,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            d3,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 34);
    }
}

pub static SchedulerTest_FloatingDiamond3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_FloatingDiamond3_Test_test_info_() {
    *SchedulerTest_FloatingDiamond3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8ee);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FloatingDiamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                214,
            ),
            unique_ptr_c8ee::release({
                *t_4.p() = make_unique_046a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_FloatingDiamond3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_NestedFloatingDiamonds_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_NestedFloatingDiamonds_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_NestedFloatingDiamonds_Test),
    pub delete: unsafe fn(*mut SchedulerTest_NestedFloatingDiamonds_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_NestedFloatingDiamonds_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_NestedFloatingDiamonds_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_NestedFloatingDiamonds_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_NestedFloatingDiamonds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_NestedFloatingDiamonds_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_NestedFloatingDiamonds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_NestedFloatingDiamonds_Test_vtable {
        destroy: SchedulerTest_NestedFloatingDiamonds_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_NestedFloatingDiamonds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_NestedFloatingDiamonds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_NestedFloatingDiamonds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_NestedFloatingDiamonds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let fv = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let map = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            SimplifiedOperatorBuilder::LoadElement(
                SchedulerTest::simplified(this as *mut SchedulerTest),
                &AccessBuilder::ForFixedArrayElement(),
            ),
            p0,
            p0,
            start,
            f,
        );
        let br1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            map,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let m1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t1,
            f1,
        );
        let ttrue = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        let ffalse = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            ttrue,
            ffalse,
            m1,
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            fv,
            phi1,
            m,
        );
        let ephi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::EffectPhi(SchedulerTest::common(this as *mut SchedulerTest), 2),
            start,
            map,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            ephi1,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 24);
    }
}

pub static SchedulerTest_NestedFloatingDiamonds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_NestedFloatingDiamonds_Test_test_info_() {
    *SchedulerTest_NestedFloatingDiamonds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4797);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedFloatingDiamonds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_4797::release({
                *t_4.p() = make_unique_8d7a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_NestedFloatingDiamonds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_NestedFloatingDiamondWithChain_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_NestedFloatingDiamondWithChain_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithChain_Test),
    pub delete: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithChain_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithChain_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithChain_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithChain_Test),
    pub Setup:
        unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithChain_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_NestedFloatingDiamondWithChain_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_NestedFloatingDiamondWithChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_NestedFloatingDiamondWithChain_Test_vtable {
        destroy: SchedulerTest_NestedFloatingDiamondWithChain_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_NestedFloatingDiamondWithChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_NestedFloatingDiamondWithChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_NestedFloatingDiamondWithChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_NestedFloatingDiamondWithChain_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let brA1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let tA1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            brA1,
        );
        let fA1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            brA1,
        );
        let mA1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            tA1,
            fA1,
        );
        let phiA1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p1,
            mA1,
        );
        let brB1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p1,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let tB1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            brB1,
        );
        let fB1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            brB1,
        );
        let mB1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            tB1,
            fB1,
        );
        let phiB1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p1,
            mB1,
        );
        let brA2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            phiB1,
            mA1,
        );
        let tA2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            brA2,
        );
        let fA2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            brA2,
        );
        let mA2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            tA2,
            fA2,
        );
        let phiA2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            phiB1,
            c,
            mA2,
        );
        let brB2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            phiA1,
            mB1,
        );
        let tB2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            brB2,
        );
        let fB2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            brB2,
        );
        let mB2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            tB2,
            fB2,
        );
        let phiB2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            phiA1,
            c,
            mB2,
        );
        let add = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            kIntAdd.p(),
            phiA2,
            phiB2,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            add,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 37);
    }
}

pub static SchedulerTest_NestedFloatingDiamondWithChain_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_NestedFloatingDiamondWithChain_Test_test_info_() {
    *SchedulerTest_NestedFloatingDiamondWithChain_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_34b5_534b5);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedFloatingDiamondWithChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                273,
            ),
            __Cr_unique_ptr_34b5_534b5::release({
                *t_4.p() = make_unique_72b2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_NestedFloatingDiamondWithChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_NestedFloatingDiamondWithLoop_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_NestedFloatingDiamondWithLoop_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithLoop_Test),
    pub delete: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithLoop_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithLoop_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithLoop_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithLoop_Test),
    pub Setup:
        unsafe fn(*mut SchedulerTest_NestedFloatingDiamondWithLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_NestedFloatingDiamondWithLoop_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_NestedFloatingDiamondWithLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_NestedFloatingDiamondWithLoop_Test_vtable {
        destroy: SchedulerTest_NestedFloatingDiamondWithLoop_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_NestedFloatingDiamondWithLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_NestedFloatingDiamondWithLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_NestedFloatingDiamondWithLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_NestedFloatingDiamondWithLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let fv = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Loop(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            f,
            start,
        );
        let ind = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let add =
            TFGraph::NewNode_Node_ptr_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kIntAdd.p(), ind, fv);
        let br1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            add,
            loop_,
        );
        let t1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        Node::ReplaceInput(loop_, 1, t1);
        Node::ReplaceInput(ind, 1, ind);
        let m = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f1,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            fv,
            ind,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 21);
    }
}

pub static SchedulerTest_NestedFloatingDiamondWithLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_NestedFloatingDiamondWithLoop_Test_test_info_() {
    *SchedulerTest_NestedFloatingDiamondWithLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c95a);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedFloatingDiamondWithLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                320,
            ),
            unique_ptr_c95a::release({
                *t_4.p() = make_unique_ab89();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_NestedFloatingDiamondWithLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_LoopedFloatingDiamond1_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_LoopedFloatingDiamond1_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond1_Test),
    pub delete: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond1_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond1_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond1_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond1_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_LoopedFloatingDiamond1_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_LoopedFloatingDiamond1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_LoopedFloatingDiamond1_Test_vtable {
        destroy: SchedulerTest_LoopedFloatingDiamond1_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_LoopedFloatingDiamond1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_LoopedFloatingDiamond1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_LoopedFloatingDiamond1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_LoopedFloatingDiamond1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Loop(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        let ind = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let add =
            TFGraph::NewNode_Node_ptr_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kIntAdd.p(), ind, c);
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            add,
            loop_,
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let br1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let m1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t1,
            f1,
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            add,
            p0,
            m1,
        );
        Node::ReplaceInput(loop_, 1, t);
        Node::ReplaceInput(ind, 1, phi1);
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            ind,
            start,
            f,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ret_,
            f,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 21);
    }
}

pub static SchedulerTest_LoopedFloatingDiamond1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_LoopedFloatingDiamond1_Test_test_info_() {
    *SchedulerTest_LoopedFloatingDiamond1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_971a);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopedFloatingDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    357,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                357,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                357,
            ),
            unique_ptr_971a::release({
                *t_4.p() = make_unique_49c8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_LoopedFloatingDiamond1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_LoopedFloatingDiamond2_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_LoopedFloatingDiamond2_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond2_Test),
    pub delete: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond2_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond2_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond2_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond2_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_LoopedFloatingDiamond2_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_LoopedFloatingDiamond2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_LoopedFloatingDiamond2_Test_vtable {
        destroy: SchedulerTest_LoopedFloatingDiamond2_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_LoopedFloatingDiamond2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_LoopedFloatingDiamond2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_LoopedFloatingDiamond2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_LoopedFloatingDiamond2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Loop(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        let ind = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let br1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let m1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t1,
            f1,
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            c,
            ind,
            m1,
        );
        let add = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            kIntAdd.p(),
            ind,
            phi1,
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            add,
            loop_,
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        Node::ReplaceInput(loop_, 1, t);
        Node::ReplaceInput(ind, 1, add);
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            ind,
            start,
            f,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ret_,
            f,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 21);
    }
}

pub static SchedulerTest_LoopedFloatingDiamond2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_LoopedFloatingDiamond2_Test_test_info_() {
    *SchedulerTest_LoopedFloatingDiamond2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_237c);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopedFloatingDiamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    393,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                393,
            ),
            unique_ptr_237c::release({
                *t_4.p() = make_unique_7126();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_LoopedFloatingDiamond2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_LoopedFloatingDiamond3_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_LoopedFloatingDiamond3_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond3_Test),
    pub delete: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond3_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond3_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond3_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond3_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_LoopedFloatingDiamond3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_LoopedFloatingDiamond3_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_LoopedFloatingDiamond3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_LoopedFloatingDiamond3_Test_vtable {
        destroy: SchedulerTest_LoopedFloatingDiamond3_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_LoopedFloatingDiamond3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_LoopedFloatingDiamond3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_LoopedFloatingDiamond3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_LoopedFloatingDiamond3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Loop(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        let ind = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let br1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let f1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br1,
        );
        let loop1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Loop(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            t1,
            start,
        );
        let ind1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            p0,
            p0,
            loop_,
        );
        let add1 =
            TFGraph::NewNode_Node_ptr_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kIntAdd.p(), ind1, c);
        let br2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            add1,
            loop1,
        );
        let t2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        let f2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        Node::ReplaceInput(loop1, 1, t2);
        Node::ReplaceInput(ind1, 1, ind1);
        let m1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            f1,
            f2,
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            c,
            ind1,
            m1,
        );
        let add = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            kIntAdd.p(),
            ind,
            phi1,
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            add,
            loop_,
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        Node::ReplaceInput(loop_, 1, t);
        Node::ReplaceInput(ind, 1, add);
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            ind,
            start,
            f,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ret_,
            f,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 29);
    }
}

pub static SchedulerTest_LoopedFloatingDiamond3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_LoopedFloatingDiamond3_Test_test_info_() {
    *SchedulerTest_LoopedFloatingDiamond3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f2d);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopedFloatingDiamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_3f2d::release({
                *t_4.p() = make_unique_f0f9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_LoopedFloatingDiamond3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_PhisPushedDownToDifferentBranches_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_PhisPushedDownToDifferentBranches_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_PhisPushedDownToDifferentBranches_Test),
    pub delete: unsafe fn(*mut SchedulerTest_PhisPushedDownToDifferentBranches_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_PhisPushedDownToDifferentBranches_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_PhisPushedDownToDifferentBranches_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_PhisPushedDownToDifferentBranches_Test),
    pub Setup:
        unsafe fn(*mut SchedulerTest_PhisPushedDownToDifferentBranches_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_PhisPushedDownToDifferentBranches_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_PhisPushedDownToDifferentBranches_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_PhisPushedDownToDifferentBranches_Test_vtable {
        destroy: SchedulerTest_PhisPushedDownToDifferentBranches_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_PhisPushedDownToDifferentBranches_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_PhisPushedDownToDifferentBranches_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_PhisPushedDownToDifferentBranches_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_PhisPushedDownToDifferentBranches_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let p1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                1,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let v1 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        let v2 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 2),
        );
        let v3 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 3),
        );
        let v4 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 4),
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p0,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            v1,
            v2,
            m,
        );
        let phi2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            v3,
            v4,
            m,
        );
        let br2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            p1,
            TFGraph::start(SchedulerTest::graph(this as *mut SchedulerTest)),
        );
        let t2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        let f2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br2,
        );
        let m2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t2,
            f2,
        );
        let phi3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            phi,
            phi2,
            m2,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi3,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 25);
    }
}

pub static SchedulerTest_PhisPushedDownToDifferentBranches_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_PhisPushedDownToDifferentBranches_Test_test_info_() {
    *SchedulerTest_PhisPushedDownToDifferentBranches_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b86);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhisPushedDownToDifferentBranches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                480,
            ),
            unique_ptr_9b86::release({
                *t_4.p() = make_unique_d2bd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_PhisPushedDownToDifferentBranches_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BranchHintTrue_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BranchHintTrue_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_BranchHintTrue_Test),
    pub delete: unsafe fn(*mut SchedulerTest_BranchHintTrue_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_BranchHintTrue_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_BranchHintTrue_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_BranchHintTrue_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_BranchHintTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_BranchHintTrue_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerTest_BranchHintTrue_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_BranchHintTrue_Test_vtable {
        destroy: SchedulerTest_BranchHintTrue_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_BranchHintTrue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_BranchHintTrue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_BranchHintTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_BranchHintTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let tv = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 6),
        );
        let fv = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kTrue,
                branch_semantics::kUnspecified,
            ),
            p0,
            start,
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            tv,
            fv,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 14);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, t))),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        538,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(t)->deferred()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, f))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        539,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(f)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SchedulerTest_BranchHintTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_BranchHintTrue_Test_test_info_() {
    *SchedulerTest_BranchHintTrue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd0b);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchHintTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                517,
            ),
            unique_ptr_fd0b::release({
                *t_4.p() = make_unique_7b40();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_BranchHintTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BranchHintFalse_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_BranchHintFalse_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_BranchHintFalse_Test),
    pub delete: unsafe fn(*mut SchedulerTest_BranchHintFalse_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_BranchHintFalse_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_BranchHintFalse_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_BranchHintFalse_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_BranchHintFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_BranchHintFalse_Test_VTABLE: rt::Const<(
    rt::VTable<SchedulerTest_BranchHintFalse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_BranchHintFalse_Test_vtable {
        destroy: SchedulerTest_BranchHintFalse_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_BranchHintFalse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_BranchHintFalse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_BranchHintFalse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_BranchHintFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let tv = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 6),
        );
        let fv = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 7),
        );
        let br = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Branch(
                SchedulerTest::common(this as *mut SchedulerTest),
                branch_hint::kFalse,
                branch_semantics::kUnspecified,
            ),
            p0,
            start,
        );
        let t = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfTrue(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let f = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfFalse(SchedulerTest::common(this as *mut SchedulerTest)),
            br,
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            t,
            f,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            tv,
            fv,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 14);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, t))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        564,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(t)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, f))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        565,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(f)->deferred()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SchedulerTest_BranchHintFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_BranchHintFalse_Test_test_info_() {
    *SchedulerTest_BranchHintFalse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_10b0);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchHintFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    543,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                543,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                543,
            ),
            unique_ptr_10b0::release({
                *t_4.p() = make_unique_71d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_BranchHintFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_CallException_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_CallException_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_CallException_Test),
    pub delete: unsafe fn(*mut SchedulerTest_CallException_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_CallException_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_CallException_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_CallException_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_CallException_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_CallException_Test_VTABLE: rt::Const<(rt::VTable<SchedulerTest_CallException_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTest_CallException_Test_vtable {
            destroy: SchedulerTest_CallException_Test::dtor,
            delete: |p0| unsafe {
                SchedulerTest_CallException_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerTest_CallException_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerTest_CallException_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_CallException_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let c1 = TFGraph::NewNode_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kMockCall.p(), start);
        let ok1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfSuccess(SchedulerTest::common(this as *mut SchedulerTest)),
            c1,
        );
        let ex1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfException(SchedulerTest::common(this as *mut SchedulerTest)),
            c1,
            c1,
        );
        let c2 = TFGraph::NewNode_Node_ptr(SchedulerTest::graph(this as *mut SchedulerTest), kMockCall.p(), ok1);
        let ok2 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfSuccess(SchedulerTest::common(this as *mut SchedulerTest)),
            c2,
        );
        let ex2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfException(SchedulerTest::common(this as *mut SchedulerTest)),
            c2,
            c2,
        );
        let hdl = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ex1,
            ex2,
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 2),
            ok2,
            hdl,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kTagged,
                2,
            ),
            c2,
            p0,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            m,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 18);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, ex1))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        592,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(ex1)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, ex2))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        593,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(ex2)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, hdl))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        594,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(hdl)->deferred()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(Schedule::block(schedule, m))),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        595,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule->block(m)->deferred()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static SchedulerTest_CallException_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_CallException_Test_test_info_() {
    *SchedulerTest_CallException_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d153);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                569,
            ),
            unique_ptr_d153::release({
                *t_4.p() = make_unique_476c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_CallException_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_TailCall_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_TailCall_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_TailCall_Test),
    pub delete: unsafe fn(*mut SchedulerTest_TailCall_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_TailCall_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_TailCall_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_TailCall_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_TailCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_TailCall_Test_VTABLE: rt::Const<(rt::VTable<SchedulerTest_TailCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTest_TailCall_Test_vtable {
            destroy: SchedulerTest_TailCall_Test::dtor,
            delete: |p0| unsafe {
                SchedulerTest_TailCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerTest_TailCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerTest_TailCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerTest_TailCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let call = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            kMockTailCall.p(),
            p0,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            call,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 4);
    }
}

pub static SchedulerTest_TailCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_TailCall_Test_test_info_() {
    *SchedulerTest_TailCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7bd);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TailCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    599,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                599,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                599,
            ),
            unique_ptr_e7bd::release({
                *t_4.p() = make_unique_2946();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_TailCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_Switch_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_Switch_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_Switch_Test),
    pub delete: unsafe fn(*mut SchedulerTest_Switch_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_Switch_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_Switch_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_Switch_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_Switch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_Switch_Test_VTABLE: rt::Const<(rt::VTable<SchedulerTest_Switch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTest_Switch_Test_vtable {
            destroy: SchedulerTest_Switch_Test::dtor,
            delete: |p0| unsafe {
                SchedulerTest_Switch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerTest_Switch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerTest_Switch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerTest_Switch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let sw = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Switch(SchedulerTest::common(this as *mut SchedulerTest), 3),
            p0,
            start,
        );
        let c0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfValue(SchedulerTest::common(this as *mut SchedulerTest), 0, 0, branch_hint::kNone),
            sw,
        );
        let v0 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 11),
        );
        let c1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfValue(SchedulerTest::common(this as *mut SchedulerTest), 1, 0, branch_hint::kNone),
            sw,
        );
        let v1 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 22),
        );
        let d = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfDefault(SchedulerTest::common(this as *mut SchedulerTest), branch_hint::kNone),
            sw,
        );
        let vd = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 33),
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 3),
            c0,
            c1,
            d,
        );
        let phi = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kWord32,
                3,
            ),
            v0,
            v1,
            vd,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            m,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 17);
    }
}

pub static SchedulerTest_Switch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_Switch_Test_test_info_() {
    *SchedulerTest_Switch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d5a1_1d5a1);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Switch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    613,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                613,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                613,
            ),
            __Cr_unique_ptr_d5a1_1d5a1::release({
                *t_4.p() = make_unique_3b5c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_Switch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingSwitch_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_FloatingSwitch_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_FloatingSwitch_Test),
    pub delete: unsafe fn(*mut SchedulerTest_FloatingSwitch_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_FloatingSwitch_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_FloatingSwitch_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_FloatingSwitch_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_FloatingSwitch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_FloatingSwitch_Test_VTABLE: rt::Const<
    (rt::VTable<SchedulerTest_FloatingSwitch_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SchedulerTest_FloatingSwitch_Test_vtable {
        destroy: SchedulerTest_FloatingSwitch_Test::dtor,
        delete: |p0| unsafe {
            SchedulerTest_FloatingSwitch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SchedulerTest_FloatingSwitch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SchedulerTest_FloatingSwitch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) =
            &raw const SchedulerTest_FloatingSwitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let p0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Parameter(
                SchedulerTest::common(this as *mut SchedulerTest),
                0,
                std::ptr::null::<i8>(),
            ),
            start,
        );
        let sw = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Switch(SchedulerTest::common(this as *mut SchedulerTest), 3),
            p0,
            start,
        );
        let c0 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfValue(SchedulerTest::common(this as *mut SchedulerTest), 0, 0, branch_hint::kNone),
            sw,
        );
        let v0 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 11),
        );
        let c1 = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfValue(SchedulerTest::common(this as *mut SchedulerTest), 1, 0, branch_hint::kNone),
            sw,
        );
        let v1 = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 22),
        );
        let d = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::IfDefault(SchedulerTest::common(this as *mut SchedulerTest), branch_hint::kNone),
            sw,
        );
        let vd = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 33),
        );
        let m = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Merge(SchedulerTest::common(this as *mut SchedulerTest), 3),
            c0,
            c1,
            d,
        );
        let phi = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Phi(
                SchedulerTest::common(this as *mut SchedulerTest),
                machine_representation::kWord32,
                3,
            ),
            v0,
            v1,
            vd,
            m,
        );
        let zero = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Int32Constant(SchedulerTest::common(this as *mut SchedulerTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Return(SchedulerTest::common(this as *mut SchedulerTest), 1),
            zero,
            phi,
            start,
            start,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            ret_,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 17);
    }
}

pub static SchedulerTest_FloatingSwitch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_FloatingSwitch_Test_test_info_() {
    *SchedulerTest_FloatingSwitch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c5aa);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FloatingSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    638,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                638,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                638,
            ),
            unique_ptr_c5aa::release({
                *t_4.p() = make_unique_7731();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_FloatingSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_Terminate_Test {
    pub base: SchedulerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerTest_Terminate_Test_vtable {
    pub destroy: unsafe fn(*mut SchedulerTest_Terminate_Test),
    pub delete: unsafe fn(*mut SchedulerTest_Terminate_Test),
    pub SetUp: unsafe fn(*mut SchedulerTest_Terminate_Test),
    pub TearDown: unsafe fn(*mut SchedulerTest_Terminate_Test),
    pub TestBody: unsafe fn(*mut SchedulerTest_Terminate_Test),
    pub Setup: unsafe fn(*mut SchedulerTest_Terminate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SchedulerTest_Terminate_Test_VTABLE: rt::Const<(rt::VTable<SchedulerTest_Terminate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SchedulerTest_Terminate_Test_vtable {
            destroy: SchedulerTest_Terminate_Test::dtor,
            delete: |p0| unsafe {
                SchedulerTest_Terminate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SchedulerTest_Terminate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SchedulerTest_Terminate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SchedulerTest::ctor(this as *mut SchedulerTest);
        *(this as *mut *const rt::Table) = &raw const SchedulerTest_Terminate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Start(SchedulerTest::common(this as *mut SchedulerTest), 1),
        );
        TFGraph::SetStart(SchedulerTest::graph(this as *mut SchedulerTest), start);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Loop(SchedulerTest::common(this as *mut SchedulerTest), 2, &FeedbackSource::new()),
            start,
            start,
        );
        Node::ReplaceInput(loop_, 1, loop_);
        let effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::EffectPhi(SchedulerTest::common(this as *mut SchedulerTest), 2),
            start,
            start,
            loop_,
        );
        Node::ReplaceInput(effect, 1, effect);
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::Terminate(SchedulerTest::common(this as *mut SchedulerTest)),
            effect,
            loop_,
        );
        let end = TFGraph::NewNode_Node_ptr(
            SchedulerTest::graph(this as *mut SchedulerTest),
            CommonOperatorBuilder::End(SchedulerTest::common(this as *mut SchedulerTest), 1),
            terminate,
        );
        TFGraph::SetEnd(SchedulerTest::graph(this as *mut SchedulerTest), end);
        let schedule = SchedulerTest::ComputeAndVerifySchedule(this as *mut SchedulerTest, 6);
        let block = Schedule::block(schedule, loop_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_BasicBlock_ptr_BasicBlock_ptr_i8_ptr_i8_ptr_BasicBlock_ptr_ref_BasicBlock_ptr_0de03(&raw mut gtest_ar, c"block".as_ptr(), c"schedule->block(effect)".as_ptr(), &raw const block, &Schedule::block(schedule, effect));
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
                        c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                        679,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_i32_i32(
                &raw mut gtest_ar,
                c"block->rpo_number()".as_ptr(),
                c"0".as_ptr(),
                &BasicBlock::rpo_number(block),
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
                        c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SchedulerTest_Terminate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SchedulerTest_Terminate_Test_test_info_() {
    *SchedulerTest_Terminate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0297);
        string::ctor_0(t_1.p(), c"SchedulerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Terminate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            GetTypeId_SchedulerTest(),
            SuiteApiResolver_SchedulerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolver_SchedulerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/scheduler-unittest.cc".as_ptr(),
                663,
            ),
            unique_ptr_0297::release({
                *t_4.p() = make_unique_ef44();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SchedulerTest_Terminate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SchedulerTest::dtor(this as *mut SchedulerTest); }
}
