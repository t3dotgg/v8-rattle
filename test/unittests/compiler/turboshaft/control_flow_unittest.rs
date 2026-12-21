// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/control-flow-unittest.cc

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrControlFlowTestBranchEliminationTest, UniquePtrControlFlowTestDCEGotoTest,
    UniquePtrControlFlowTestDefaultBlockInliningTest, UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest,
    UniquePtrControlFlowTestLoopVarTest, UniquePtrControlFlowTestSelectLoweringMergeFoldingTest,
    UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV, tuple_0};
use crate::lib::vector::vector;
use crate::src::base::template_meta_programming::list::List1_3;
use crate::src::base::vector::{vector_of, vector_of_3};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerGraphVisitor, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceGraphVisitorGraphVisitor,
    AssemblerOpInterfaceSelectLoweringReducer, AssemblerOpInterfaceVariableReducer, ConditionWithHint,
    ControlFlowHelperIfStateVariableReducer, EmitProjectionReducer, Label, LabelBase, LabelBaseLikelyness, LabelBase_2,
    LoopLabelWord32,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{Opcode, SwitchOpCase};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerLoopPeelingReducer, AssemblerSelectLoweringReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_control_flow_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2,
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
pub struct ControlFlowTest {
    pub base: ReducerTest,
}

rt::derives!(ControlFlowTest, base: ReducerTest);

impl ControlFlowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_FLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTest),
    pub delete: unsafe fn(*mut ControlFlowTest),
    pub set_up: unsafe fn(*mut ControlFlowTest),
    pub tear_down: unsafe fn(*mut ControlFlowTest),
    pub test_body: unsafe fn(*mut ControlFlowTest),
    pub setup: unsafe fn(*mut ControlFlowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_VTABLE: rt::Const<(rt::VTable<ControlFlowTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlFlowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This test creates a chain of empty blocks linked by Gotos. CopyingPhase
/// should automatically inline them, leading to the graph containing a single
/// block after a single CopyingPhase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDefaultBlockInliningTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestDefaultBlockInliningTest, base: ControlFlowTest);

impl ControlFlowTestDefaultBlockInliningTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ControlFlowTestDefaultBlockInliningTestTestBodyClosure>(
                1,
                Ptr::to(&mut ControlFlowTestDefaultBlockInliningTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>>();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"test.graph().block_count()".p(), c"1u".p(), Ptr::to(&mut test.graph().block_count()), Ptr::to(&mut 1)));
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                        43,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultBlockInlining".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 30)).0), get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 30), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 30), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestDefaultBlockInliningTest>(TestFactoryImpl::<ControlFlowTestDefaultBlockInliningTest>::new_control_flow_test_default_block_inlining_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDefaultBlockInliningTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestDefaultBlockInliningTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let cond = asm.get_parameter::<Object>(0).base;
        for _ in 0..10000i32 {
            rt::object!(
                l = Label::<LabelBase_2<false>>::construct_test_instance(
                    asm,
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_goto_label(l, rt::zeroed!(tuple_0));
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_label(l, SourceLocation::current_if_debug())
                .parts();
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(cond);
    }
}

impl ControlFlowTestDefaultBlockInliningTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTROL_FLOW_TEST_DEFAULT_BLOCK_INLINING_TEST_VTABLE));
        // This test creates a chain of empty blocks linked by Gotos. CopyingPhase
        // should automatically inline them, leading to the graph containing a single
        // block after a single CopyingPhase.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDefaultBlockInliningTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestDefaultBlockInliningTest),
    pub delete: unsafe fn(*mut ControlFlowTestDefaultBlockInliningTest),
    pub set_up: unsafe fn(*mut ControlFlowTestDefaultBlockInliningTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestDefaultBlockInliningTest),
    pub test_body: unsafe fn(*mut ControlFlowTestDefaultBlockInliningTest),
    pub setup: unsafe fn(*mut ControlFlowTestDefaultBlockInliningTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_DEFAULT_BLOCK_INLINING_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTestDefaultBlockInliningTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlFlowTestDefaultBlockInliningTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This test creates a fairly large graph, where a pattern similar to this is
/// repeating:
///
///       B1        B2
///         \      /
///          \    /
///            Phi
///          Branch(Phi)
///          /     \
///         /       \
///        B3        B4
///
/// BranchElimination should remove such branches by cloning the block with the
/// branch. In the end, the graph should contain (almost) no branches anymore.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestBranchEliminationTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestBranchEliminationTest, base: ControlFlowTest);

impl ControlFlowTestBranchEliminationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ControlFlowTestBranchEliminationTestTestBodyClosure>(
                1,
                Ptr::to(&mut ControlFlowTestBranchEliminationTestTestBodyClosure { _empty: 0 })
            )
        );
        // BranchElimination should remove all branches, but will not inline the
        // destinations right away.
        test.run::<AssemblerBranchEliminationReducerMachineOptimizationReducer, BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Branch)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kBranch)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc",
            103
        );
        // An empty phase will then inline the empty intermediate blocks.
        test.run::<AssemblerGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>>();
        // The graph should now contain 2 blocks per case (1 edge-split + 1 merge),
        // and a few blocks before and after (the switch and the return for
        // instance). To make this test a bit future proof, we just check that the
        // number of block is "number of cases * 2 + a few more blocks" rather than
        // computing the exact expected number of blocks.
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u32_usize(c"test.graph().block_count()".p(), c"static_cast<size_t>(kSize * 2 + kMaxOtherBlocksCount)".p(), Ptr::to(&mut test.graph().block_count()), Ptr::to(&mut ((200i32 * 2 + 10) as usize))));
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                        115,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

pub static CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_branch_elimination_test_test_info() {
    *CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchElimination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 60), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestBranchEliminationTest>(TestFactoryImpl::<ControlFlowTestBranchEliminationTest>::new_control_flow_test_branch_elimination_test())).0).release().cast())
    };
}

pub const TEST_BODY_SIZE: i32 = 200;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestBranchEliminationTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestBranchEliminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let cond = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).tagged_equal(
            V::from_v_object(asm.get_parameter::<Object>(0)),
            V::from_v_smi(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .smi_constant(Smi::from_int(0)),
            ),
        );
        let end = asm.call().new_block();
        let cst1 =
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(42);
        rt::scoped!(
            vector<Ptr<Block>, allocator<Ptr<Block>>>,
            destinations = vector::<Ptr<Block>, allocator<Ptr<Block>>>::new()
        );
        for _ in 0..TEST_BODY_SIZE {
            destinations.push_back_move(asm.call().new_block());
        }
        let cases = asm.graph().graph_zone().make(ZoneVector::<SwitchOpCase>::new(asm.graph().graph_zone()));
        for i in 0..TEST_BODY_SIZE {
            cases.push_back(Ptr::to(&mut SwitchOpCase::new(i, *destinations.index_mut(i as usize), BranchHint::None)));
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).switch(
            cond,
            vector_of(cases),
            end,
            BranchHint::None,
        );
        asm.call().bind(*destinations.index_mut(0));
        let b = asm.call().new_block();
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).branch_word32(
            cond,
            b,
            end,
            BranchHint::None,
        );
        asm.call().bind(b);
        for i in 1..TEST_BODY_SIZE {
            let cst2 =
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1);
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .goto(*destinations.index_mut(i as usize));
            asm.call().bind(*destinations.index_mut(i as usize));
            let phi = V::<Word32>::from_op_index(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .phi_op_index_initializer_list(
                        initializer_list::of(&[cst1.base, cst2.base]),
                        RegisterRepresentation::word32(),
                    ),
            );
            let b1 = asm.call().new_block();
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).branch_word32(
                phi,
                b1,
                end,
                BranchHint::None,
            );
            asm.call().bind(b1);
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(end);
        asm.call().bind(end);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(cond.base);
    }
}

impl ControlFlowTestBranchEliminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_VTABLE));
        // This test creates a fairly large graph, where a pattern similar to this is
        // repeating:
        //
        //       B1        B2
        //         \      /
        //          \    /
        //            Phi
        //          Branch(Phi)
        //          /     \
        //         /       \
        //        B3        B4
        //
        // BranchElimination should remove such branches by cloning the block with the
        // branch. In the end, the graph should contain (almost) no branches anymore.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestBranchEliminationTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestBranchEliminationTest),
    pub delete: unsafe fn(*mut ControlFlowTestBranchEliminationTest),
    pub set_up: unsafe fn(*mut ControlFlowTestBranchEliminationTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestBranchEliminationTest),
    pub test_body: unsafe fn(*mut ControlFlowTestBranchEliminationTest),
    pub setup: unsafe fn(*mut ControlFlowTestBranchEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTestBranchEliminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlFlowTestBranchEliminationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// When the block following a loop header has a single predecessor and contains
/// Phis with a single input, loop peeling should be careful not to think that
/// these phis are loop phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopPeelingSingleInputPhiTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestLoopPeelingSingleInputPhiTest, base: ControlFlowTest);

impl ControlFlowTestLoopPeelingSingleInputPhiTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure>(
                1,
                Ptr::to(&mut ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerLoopPeelingReducer, LoopPeelingReducerAssembler>();
    }
}

pub static CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_loop_peeling_single_input_phi_test_test_info() {
    *CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopPeelingSingleInputPhi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 121), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest>(TestFactoryImpl::<ControlFlowTestLoopPeelingSingleInputPhiTest>::new_control_flow_test_loop_peeling_single_input_phi_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let loop_ = asm.call().new_loop_header();
        let loop_body = asm.call().new_block();
        let outside = asm.call().new_block();
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(loop_);
        asm.call().bind(loop_);
        let cst =
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(42);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(loop_body);
        asm.call().bind(loop_body);
        let phi = V::<Word32>::from_op_index(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .phi_op_index_initializer_list(initializer_list::of(&[cst.base]), RegisterRepresentation::word32()),
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto_if_word32(
            phi,
            outside,
            BranchHint::None,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(loop_);
        asm.call().bind(outside);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .word32_constant_i32(17)
                .base,
        );
    }
}

impl ControlFlowTestLoopPeelingSingleInputPhiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_VTABLE));
        // When the block following a loop header has a single predecessor and contains
        // Phis with a single input, loop peeling should be careful not to think that
        // these phis are loop phis.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopPeelingSingleInputPhiTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestLoopPeelingSingleInputPhiTest),
    pub delete: unsafe fn(*mut ControlFlowTestLoopPeelingSingleInputPhiTest),
    pub set_up: unsafe fn(*mut ControlFlowTestLoopPeelingSingleInputPhiTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestLoopPeelingSingleInputPhiTest),
    pub test_body: unsafe fn(*mut ControlFlowTestLoopPeelingSingleInputPhiTest),
    pub setup: unsafe fn(*mut ControlFlowTestLoopPeelingSingleInputPhiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTestLoopPeelingSingleInputPhiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlFlowTestLoopPeelingSingleInputPhiTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This test checks that DeadCodeElimination (DCE) eliminates dead blocks
/// regardless or whether they are reached through a Goto or a Branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDCEGotoTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestDCEGotoTest, base: ControlFlowTest);

impl ControlFlowTestDCEGotoTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ControlFlowTestDCEGotoTestTestBodyClosure>(
                1,
                Ptr::to(&mut ControlFlowTestDCEGotoTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        // The final graph should contain at most 2 blocks (we currently don't
        // eliminate the initial empty block, so we end up with 2 blocks rather than
        // 1; a subsequent optimization phase would remove the empty 1st block).
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u32_usize(c"test.graph().block_count()".p(), c"static_cast<size_t>(2)".p(), Ptr::to(&mut test.graph().block_count()), Ptr::to(&mut 2)));
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                        172,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

pub static CONTROL_FLOW_TEST_DCE_GOTO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_dce_goto_test_test_info() {
    *CONTROL_FLOW_TEST_DCE_GOTO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DCEGoto".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    142,
                ))
                .0,
            ),
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                142,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                142,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestDCEGotoTest>(
                    TestFactoryImpl::<ControlFlowTestDCEGotoTest>::new_control_flow_test_dce_goto_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDCEGotoTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestDCEGotoTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        // This whole graph only contains unused operations (except for the final
        // Return).
        let b1 = asm.call().new_block();
        let b2 = asm.call().new_block();
        let b3 = asm.call().new_block();
        let b4 = asm.call().new_block();
        asm.call().bind(b1);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(71);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(b4);
        asm.call().bind(b4);
        let cond = asm.get_parameter::<Object>(0).base;
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new_op_index(cond, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(47);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(b2);
                asm.call().bind(b2);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(53);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(19);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(42);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(b3);
        asm.call().bind(b3);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .word32_constant_i32(17)
                .base,
        );
    }
}

impl ControlFlowTestDCEGotoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_FLOW_TEST_DCE_GOTO_TEST_VTABLE));
        // This test checks that DeadCodeElimination (DCE) eliminates dead blocks
        // regardless or whether they are reached through a Goto or a Branch.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDCEGotoTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestDCEGotoTest),
    pub delete: unsafe fn(*mut ControlFlowTestDCEGotoTest),
    pub set_up: unsafe fn(*mut ControlFlowTestDCEGotoTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestDCEGotoTest),
    pub test_body: unsafe fn(*mut ControlFlowTestDCEGotoTest),
    pub setup: unsafe fn(*mut ControlFlowTestDCEGotoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_DCE_GOTO_TEST_VTABLE: rt::Const<(rt::VTable<ControlFlowTestDCEGotoTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlFlowTestDCEGotoTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopVarTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestLoopVarTest, base: ControlFlowTest);

impl ControlFlowTestLoopVarTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ControlFlowTestLoopVarTestTestBodyClosure>(
                1,
                Ptr::to(&mut ControlFlowTestLoopVarTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut test.count_op(Opcode::PendingLoopPhi)),
            u32,
            usize,
            c"0u",
            c"test.CountOp(Opcode::kPendingLoopPhi)",
            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc",
            199
        );
    }
}

pub static CONTROL_FLOW_TEST_LOOP_VAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_loop_var_test_test_info() {
    *CONTROL_FLOW_TEST_LOOP_VAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LoopVar".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    175,
                ))
                .0,
            ),
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                175,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(),
                175,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestLoopVarTest>(
                    TestFactoryImpl::<ControlFlowTestLoopVarTest>::new_control_flow_test_loop_var_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopVarTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestLoopVarTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let p = asm.get_parameter::<Object>(0).base;
        let v1 = rt::base_after!(
            asm.call(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
        )
        .new_variable(RegisterRepresentation::tagged().base);
        let v2 = rt::base_after!(
            asm.call(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
        )
        .new_variable(RegisterRepresentation::tagged().base);
        rt::base_after!(
            asm.call(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
        )
        .set_variable_assembler(v1, p);
        rt::base_after!(
            asm.call(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
        )
        .set_variable_assembler(v2, p);
        rt::object!(loop_ = LoopLabelWord32::construct_word32(asm, SourceLocation::current_if_debug()));
        rt::object!(
            end = Label::<LabelBase<false, Word32>>::construct_word32(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleConstOrV<ConstOrV<Word32, u32>>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, List1_3>(loop_, Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0)));
        let (run_loop_186, iter) = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_loop::<_, _, _, TupleBoolV<V<Word32>>>(loop_, SourceLocation::current_if_debug())
            .parts();
        if run_loop_186 {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_goto_if(
                    ConditionWithHint::new(
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .word32_equal(ConstOrV::from_v(iter), <ConstOrV<Word32, u32>>::new(42)),
                        BranchHint::None,
                    ),
                    end,
                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(15)),
                );
            rt::base_after!(
                asm.call(),
                AssemblerData,
                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
            )
            .set_variable_assembler(
                v1,
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .smi_constant(Smi::from_int(17))
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleConstOrV<ConstOrV<Word32, u32>>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, List1_3>(loop_, Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_add(<ConstOrV<Word32, u32>>::from_v(iter), <ConstOrV<Word32, u32>>::new(1)))));
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_loop(loop_);
        }
        let ret_ = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind(end, SourceLocation::current_if_debug())
            .parts()
            .1;
        let t = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_mul(
                ConstOrV::from_v(ret_),
                ConstOrV::from_op_index(
                    rt::base_after!(
                        asm.call(),
                        AssemblerData,
                        VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
                    )
                    .get_variable(v1),
                ),
            )
            .base;
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .word32_bitwise_and(
                    ConstOrV::from_op_index(t),
                    ConstOrV::from_op_index(
                        rt::base_after!(
                            asm.call(),
                            AssemblerData,
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>
                        )
                        .get_variable(v2),
                    ),
                )
                .base,
        );
    }
}

impl ControlFlowTestLoopVarTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_FLOW_TEST_LOOP_VAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopVarTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestLoopVarTest),
    pub delete: unsafe fn(*mut ControlFlowTestLoopVarTest),
    pub set_up: unsafe fn(*mut ControlFlowTestLoopVarTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestLoopVarTest),
    pub test_body: unsafe fn(*mut ControlFlowTestLoopVarTest),
    pub setup: unsafe fn(*mut ControlFlowTestLoopVarTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_LOOP_VAR_TEST_VTABLE: rt::Const<(rt::VTable<ControlFlowTestLoopVarTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlFlowTestLoopVarTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Checks that when SelectLowering lowers a Select feeding into a Goto to a
/// shared merge block, BranchElimination folds the intermediate Phi+Goto merge
/// block into the outer merge block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringMergeFoldingTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestSelectLoweringMergeFoldingTest, base: ControlFlowTest);

impl ControlFlowTestSelectLoweringMergeFoldingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph_register_representation_register_representation(
                vector_of_3::<array<RegisterRepresentation, 2>, _>(TEST_BODY_REPS.p()),
                |asm: Ptr<TestInstance>| {
                    let c1 = asm.get_parameter::<Word32>(0);
                    let c2 = asm.get_parameter::<Word32>(1);
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct_word32(
                            asm,
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_bind_if(ConditionWithHint::new(c1, BranchHint::None), state.p())
                        {
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_goto(
                                    done,
                                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(10)),
                                );
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_goto(
                                    done,
                                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                            .conditional_word_with_bits::<32>(
                                                <ConstOrV<Word32, u32>>::from_v(c2),
                                                rt::base_after!(
                                                    asm.call(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceVariableReducer
                                                )
                                                .word32_constant_i32(20),
                                                rt::base_after!(
                                                    asm.call(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceVariableReducer
                                                )
                                                .word32_constant_i32(30),
                                                BranchHint::None,
                                            ),
                                    )),
                                );
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let result = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    // Emit enough operations so that `done` is not itself cloned by Return
                    // tail-duplication (MAX_OP_COUNT_FOR_CLONING = 13).
                    let mut acc = result;
                    for i in 0..50i32 {
                        acc = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .word32_add(ConstOrV::from_v(acc), <ConstOrV<Word32, u32>>::new(i as u32));
                    }
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(acc.base);
                }
            )
        );
        test.run::<AssemblerSelectLoweringReducer, SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Phi)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kPhi)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc",
            231
        );
        test.run::<AssemblerBranchEliminationReducer, BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Phi)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kPhi)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc",
            234
        );
    }
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_select_lowering_merge_folding_test_test_info() {
    *CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectLoweringMergeFolding".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 205), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestSelectLoweringMergeFoldingTest>(TestFactoryImpl::<ControlFlowTestSelectLoweringMergeFoldingTest>::new_control_flow_test_select_lowering_merge_folding_test())).0).release().cast())
    };
}

pub static TEST_BODY_REPS: rt::Const<array<RegisterRepresentation, 2>> = rt::Const::new(rt::zeroed());

impl ControlFlowTestSelectLoweringMergeFoldingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_VTABLE));
        // Checks that when SelectLowering lowers a Select feeding into a Goto to a
        // shared merge block, BranchElimination folds the intermediate Phi+Goto merge
        // block into the outer merge block.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringMergeFoldingTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestSelectLoweringMergeFoldingTest),
    pub delete: unsafe fn(*mut ControlFlowTestSelectLoweringMergeFoldingTest),
    pub set_up: unsafe fn(*mut ControlFlowTestSelectLoweringMergeFoldingTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestSelectLoweringMergeFoldingTest),
    pub test_body: unsafe fn(*mut ControlFlowTestSelectLoweringMergeFoldingTest),
    pub setup: unsafe fn(*mut ControlFlowTestSelectLoweringMergeFoldingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTestSelectLoweringMergeFoldingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlFlowTestSelectLoweringMergeFoldingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Checks that when SelectLowering lowers a Select feeding into a Goto to a
/// shared Return merge block, BranchElimination inlines both the intermediate
/// Phi+Goto merge block and the Return block in a single pass.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringReturnMergeFoldingTest {
    pub base: ControlFlowTest,
}

rt::derives!(ControlFlowTestSelectLoweringReturnMergeFoldingTest, base: ControlFlowTest);

impl ControlFlowTestSelectLoweringReturnMergeFoldingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph_register_representation_register_representation(
                vector_of_3::<array<RegisterRepresentation, 2>, _>(
                    CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_BODY_REPS.p()
                ),
                |asm: Ptr<TestInstance>| {
                    let c1 = asm.get_parameter::<Word32>(0);
                    let c2 = asm.get_parameter::<Word32>(1);
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct_word32(
                            asm,
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_bind_if(ConditionWithHint::new(c1, BranchHint::None), state.p())
                        {
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_goto(
                                    done,
                                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(10)),
                                );
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_goto(
                                    done,
                                    Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                            .conditional_word_with_bits::<32>(
                                                <ConstOrV<Word32, u32>>::from_v(c2),
                                                rt::base_after!(
                                                    asm.call(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceVariableReducer
                                                )
                                                .word32_constant_i32(20),
                                                rt::base_after!(
                                                    asm.call(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceVariableReducer
                                                )
                                                .word32_constant_i32(30),
                                                BranchHint::None,
                                            ),
                                    )),
                                );
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let result = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .return_(result.base);
                }
            )
        );
        test.run::<AssemblerSelectLoweringReducer, SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Phi)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kPhi)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc",
            260
        );
        test.run::<AssemblerBranchEliminationReducer, BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Phi)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kPhi)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc",
            263
        );
    }
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_control_flow_test_select_lowering_return_merge_folding_test_test_info() {
    *CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ControlFlowTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectLoweringReturnMergeFolding".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 240), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest>(TestFactoryImpl::<ControlFlowTestSelectLoweringReturnMergeFoldingTest>::new_control_flow_test_select_lowering_return_merge_folding_test())).0).release().cast())
    };
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_BODY_REPS: rt::Const<
    array<RegisterRepresentation, 2>,
> = rt::Const::new(rt::zeroed());

impl ControlFlowTestSelectLoweringReturnMergeFoldingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlFlowTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_VTABLE));
        // Checks that when SelectLowering lowers a Select feeding into a Goto to a
        // shared Return merge block, BranchElimination inlines both the intermediate
        // Phi+Goto merge block and the Return block in a single pass.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlFlowTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringReturnMergeFoldingTestVtable {
    pub destroy: unsafe fn(*mut ControlFlowTestSelectLoweringReturnMergeFoldingTest),
    pub delete: unsafe fn(*mut ControlFlowTestSelectLoweringReturnMergeFoldingTest),
    pub set_up: unsafe fn(*mut ControlFlowTestSelectLoweringReturnMergeFoldingTest),
    pub tear_down: unsafe fn(*mut ControlFlowTestSelectLoweringReturnMergeFoldingTest),
    pub test_body: unsafe fn(*mut ControlFlowTestSelectLoweringReturnMergeFoldingTest),
    pub setup:
        unsafe fn(*mut ControlFlowTestSelectLoweringReturnMergeFoldingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTestSelectLoweringReturnMergeFoldingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlFlowTestSelectLoweringReturnMergeFoldingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
