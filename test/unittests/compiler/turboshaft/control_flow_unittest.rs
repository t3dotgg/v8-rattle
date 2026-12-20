// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/control-flow-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrControlFlowTestBranchEliminationTest, UniquePtrControlFlowTestDCEGotoTest,
    UniquePtrControlFlowTestDefaultBlockInliningTest, UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest,
    UniquePtrControlFlowTestLoopVarTest, UniquePtrControlFlowTestSelectLoweringMergeFoldingTest,
    UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest, allocator, make_unique,
};
use crate::lib::optional::{OptionalMoveBaseWord32Tuple, optional_2};
use crate::lib::string::string;
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV, tuple_0};
use crate::lib::vector::vector;
use crate::src::base::template_meta_programming::list::{List1GraphEmitter, List1ReducerBase, List1_3};
use crate::src::base::vector::{vector_of, vector_of_array};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerGraphVisitor, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceGraphVisitorGraphVisitor, AssemblerOpInterfaceSelectLoweringReducer,
    AssemblerOpInterfaceVariableReducer, ConditionWithHint, ControlFlowHelperIfStateVariableReducer,
    EmitProjectionReducer, Label, LabelBase, LabelBaseBlockData, LabelBaseLikelyness, LabelBase_2, LoopLabelWord32,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{Opcode, SwitchOpCase};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::MaybeObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{Call, ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerLoopPeelingReducer, AssemblerSelectLoweringReducer, AssemblerVariableReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_control_flow_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest {
    pub base: ReducerTest,
}

impl ControlFlowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: ControlFlowTestVtable {
        destroy: ControlFlowTest::destroy,
        delete: |p0| unsafe {
            ControlFlowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl ControlFlowTestDefaultBlockInliningTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<ControlFlowTestDefaultBlockInliningTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &ControlFlowTestDefaultBlockInliningTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run::<
            AssemblerGraphVisitor,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            (),
            (),
        >(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"test.graph().block_count()".as_ptr(),
                c"1u".as_ptr(),
                &Graph::block_count(TestInstance::graph(test)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DefaultBlockInlining".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 30)).0, get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 30), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 30), UniquePtrControlFlowTestDefaultBlockInliningTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ControlFlowTestDefaultBlockInliningTest>, UniquePtrControlFlowTestDefaultBlockInliningTest>(TestFactoryImpl::<ControlFlowTestDefaultBlockInliningTest>::new_control_flow_test_default_block_inlining_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDefaultBlockInliningTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestDefaultBlockInliningTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let cond = TestInstance::get_parameter::<Object>(asm, 0).base;
        for _ in 0..10000i32 {
            rt::object!(
                Label<LabelBase_2<false>>,
                l = Label::<LabelBase_2<false>>::construct::<TestInstance, AssemblerVariableReducer>(
                    asm,
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), l, rt::zeroed!(tuple_0));
            AssemblerOpInterfaceVariableReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                l,
                SourceLocation::current_if_debug(),
            )
            .parts();
        }
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            cond,
        );
    }
}

impl ControlFlowTestDefaultBlockInliningTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_DEFAULT_BLOCK_INLINING_TEST_VTABLE);
        // This test creates a chain of empty blocks linked by Gotos. CopyingPhase
        // should automatically inline them, leading to the graph containing a single
        // block after a single CopyingPhase.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
    type_info: std::ptr::null(),
    slots: ControlFlowTestDefaultBlockInliningTestVtable {
        destroy: ControlFlowTestDefaultBlockInliningTest::destroy,
        delete: |p0| unsafe {
            ControlFlowTestDefaultBlockInliningTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ControlFlowTestDefaultBlockInliningTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(ControlFlowTestDefaultBlockInliningTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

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

impl ControlFlowTestBranchEliminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<ControlFlowTestBranchEliminationTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &ControlFlowTestBranchEliminationTestTestBodyClosure { _empty: 0 }
            )
        );
        // BranchElimination should remove all branches, but will not inline the
        // destinations right away.
        TestInstance::run_3::<
            AssemblerBranchEliminationReducerMachineOptimizationReducer,
            BranchEliminationReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            List1ReducerBase,
        >(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kBranch)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Branch),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // An empty phase will then inline the empty intermediate blocks.
        TestInstance::run::<
            AssemblerGraphVisitor,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            (),
            (),
        >(test);
        // The graph should now contain 2 blocks per case (1 edge-split + 1 merge),
        // and a few blocks before and after (the switch and the return for
        // instance). To make this test a bit future proof, we just check that the
        // number of block is "number of cases * 2 + a few more blocks" rather than
        // computing the exact expected number of blocks.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_u32_usize(
                &raw mut gtest_ar,
                c"test.graph().block_count()".as_ptr(),
                c"static_cast<size_t>(kSize * 2 + kMaxOtherBlocksCount)".as_ptr(),
                &Graph::block_count(TestInstance::graph(test)),
                &((200i32 * 2 + 10) as usize),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_branch_elimination_test_test_info() {
    *CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchElimination".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 60)).0, get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 60), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 60), UniquePtrControlFlowTestBranchEliminationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ControlFlowTestBranchEliminationTest>, UniquePtrControlFlowTestBranchEliminationTest>(TestFactoryImpl::<ControlFlowTestBranchEliminationTest>::new_control_flow_test_branch_elimination_test())).0) as *mut TestFactoryBase)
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
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let cond = AssemblerOpInterfaceVariableReducer::tagged_equal(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            V::<MaybeObject>::from_v::<Object>(TestInstance::get_parameter::<Object>(asm, 0)),
            V::<MaybeObject>::from_v::<Smi>(AssemblerOpInterfaceVariableReducer::smi_constant_3(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                Smi::from_int(0),
            )),
        );
        let end = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        let cst1 = AssemblerOpInterfaceVariableReducer::word32_constant_i32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            42,
        );
        rt::scoped!(
            vector<*mut Block, allocator<*mut Block>>,
            destinations = vector::<*mut Block, allocator<*mut Block>>::new()
        );
        for _ in 0..TEST_BODY_SIZE {
            vector::<*mut Block, allocator<*mut Block>>::push_back_move(
                &raw mut destinations,
                AssemblerVariableReducer::new_block(TestInstance::call(asm)),
            );
        }
        let cases = Zone::make::<ZoneVector<SwitchOpCase>>(
            Graph::graph_zone(TestInstance::graph(asm)),
            ZoneVector::<SwitchOpCase>::new(Graph::graph_zone(TestInstance::graph(asm))),
        );
        for i in 0..TEST_BODY_SIZE {
            ZoneVector::<SwitchOpCase>::push_back(
                cases,
                &mut SwitchOpCase::new(
                    i,
                    *vector::<*mut Block, allocator<*mut Block>>::index_mut(&raw mut destinations, i as usize),
                    BranchHint::None,
                ),
            );
        }
        AssemblerOpInterfaceVariableReducer::switch_assembler(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            cond,
            vector_of::<ZoneVector<SwitchOpCase>, SwitchOpCase>(cases),
            end,
            BranchHint::None,
        );
        AssemblerVariableReducer::bind(
            TestInstance::call(asm),
            *vector::<*mut Block, allocator<*mut Block>>::index_mut(&raw mut destinations, 0),
        );
        let b = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        AssemblerOpInterfaceVariableReducer::branch_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            cond,
            b,
            end,
            BranchHint::None,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), b);
        for i in 1..TEST_BODY_SIZE {
            let cst2 = AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                1,
            );
            AssemblerOpInterfaceVariableReducer::goto_2::<
                EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                AssemblerOpInterfaceVariableReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                *vector::<*mut Block, allocator<*mut Block>>::index_mut(&raw mut destinations, i as usize),
            );
            AssemblerVariableReducer::bind(
                TestInstance::call(asm),
                *vector::<*mut Block, allocator<*mut Block>>::index_mut(&raw mut destinations, i as usize),
            );
            let phi = V::<Word32>::from_op_index(AssemblerOpInterfaceVariableReducer::phi_op_index_initializer_list(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                initializer_list::of(&[cst1.base, cst2.base]),
                RegisterRepresentation::word32(),
            ));
            let b1 = AssemblerVariableReducer::new_block(TestInstance::call(asm));
            AssemblerOpInterfaceVariableReducer::branch_word32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                phi,
                b1,
                end,
                BranchHint::None,
            );
            AssemblerVariableReducer::bind(TestInstance::call(asm), b1);
        }
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), end);
        AssemblerVariableReducer::bind(TestInstance::call(asm), end);
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            cond.base,
        );
    }
}

impl ControlFlowTestBranchEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_VTABLE);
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
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
    type_info: std::ptr::null(),
    slots: ControlFlowTestBranchEliminationTestVtable {
        destroy: ControlFlowTestBranchEliminationTest::destroy,
        delete: |p0| unsafe {
            ControlFlowTestBranchEliminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ControlFlowTestBranchEliminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(ControlFlowTestBranchEliminationTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

/// When the block following a loop header has a single predecessor and contains
/// Phis with a single input, loop peeling should be careful not to think that
/// these phis are loop phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopPeelingSingleInputPhiTest {
    pub base: ControlFlowTest,
}

impl ControlFlowTestLoopPeelingSingleInputPhiTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run::<AssemblerLoopPeelingReducer, LoopPeelingReducerAssembler, (), ()>(test);
    }
}

pub static CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_loop_peeling_single_input_phi_test_test_info() {
    *CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LoopPeelingSingleInputPhi".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 121)).0, get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 121), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 121), UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ControlFlowTestLoopPeelingSingleInputPhiTest>, UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest>(TestFactoryImpl::<ControlFlowTestLoopPeelingSingleInputPhiTest>::new_control_flow_test_loop_peeling_single_input_phi_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let loop_ = AssemblerVariableReducer::new_loop_header(TestInstance::call(asm));
        let loop_body = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        let outside = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), loop_);
        AssemblerVariableReducer::bind(TestInstance::call(asm), loop_);
        let cst = AssemblerOpInterfaceVariableReducer::word32_constant_i32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            42,
        );
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), loop_body);
        AssemblerVariableReducer::bind(TestInstance::call(asm), loop_body);
        let phi = V::<Word32>::from_op_index(AssemblerOpInterfaceVariableReducer::phi_op_index_initializer_list(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            initializer_list::of(&[cst.base]),
            RegisterRepresentation::word32(),
        ));
        AssemblerOpInterfaceVariableReducer::goto_if_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            phi,
            outside,
            BranchHint::None,
        );
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), loop_);
        AssemblerVariableReducer::bind(TestInstance::call(asm), outside);
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                17,
            )
            .base,
        );
    }
}

impl ControlFlowTestLoopPeelingSingleInputPhiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_VTABLE);
        // When the block following a loop header has a single predecessor and contains
        // Phis with a single input, loop peeling should be careful not to think that
        // these phis are loop phis.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
    type_info: std::ptr::null(),
    slots: ControlFlowTestLoopPeelingSingleInputPhiTestVtable {
        destroy: ControlFlowTestLoopPeelingSingleInputPhiTest::destroy,
        delete: |p0| unsafe {
            ControlFlowTestLoopPeelingSingleInputPhiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ControlFlowTestLoopPeelingSingleInputPhiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

/// This test checks that DeadCodeElimination (DCE) eliminates dead blocks
/// regardless or whether they are reached through a Goto or a Branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestDCEGotoTest {
    pub base: ControlFlowTest,
}

impl ControlFlowTestDCEGotoTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<ControlFlowTestDCEGotoTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &ControlFlowTestDCEGotoTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_dead_code_elimination_reducer(test);
        // The final graph should contain at most 2 blocks (we currently don't
        // eliminate the initial empty block, so we end up with 2 blocks rather than
        // 1; a subsequent optimization phase would remove the empty 1st block).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_u32_usize(
                &raw mut gtest_ar,
                c"test.graph().block_count()".as_ptr(),
                c"static_cast<size_t>(2)".as_ptr(),
                &Graph::block_count(TestInstance::graph(test)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_FLOW_TEST_DCE_GOTO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_dce_goto_test_test_info() {
    *CONTROL_FLOW_TEST_DCE_GOTO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DCEGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                142,
            ))
            .0,
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrControlFlowTestDCEGotoTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlFlowTestDCEGotoTest>,
                    UniquePtrControlFlowTestDCEGotoTest,
                >(
                    TestFactoryImpl::<ControlFlowTestDCEGotoTest>::new_control_flow_test_dce_goto_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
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
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        // This whole graph only contains unused operations (except for the final
        // Return).
        let b1 = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        let b2 = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        let b3 = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        let b4 = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        AssemblerVariableReducer::bind(TestInstance::call(asm), b1);
        AssemblerOpInterfaceVariableReducer::word32_constant_i32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            71,
        );
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), b4);
        AssemblerVariableReducer::bind(TestInstance::call(asm), b4);
        let cond = TestInstance::get_parameter::<Object>(asm, 0).base;
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        ConditionWithHint::new_op_index(cond, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        47,
                    );
                    AssemblerOpInterfaceVariableReducer::goto_2::<
                        EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        AssemblerOpInterfaceVariableReducer,
                    >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), b2);
                    AssemblerVariableReducer::bind(TestInstance::call(asm), b2);
                    AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        53,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        19,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterfaceVariableReducer::word32_constant_i32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            42,
        );
        AssemblerOpInterfaceVariableReducer::goto_2::<
            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            AssemblerOpInterfaceVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), b3);
        AssemblerVariableReducer::bind(TestInstance::call(asm), b3);
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                17,
            )
            .base,
        );
    }
}

impl ControlFlowTestDCEGotoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_DCE_GOTO_TEST_VTABLE);
        // This test checks that DeadCodeElimination (DCE) eliminates dead blocks
        // regardless or whether they are reached through a Goto or a Branch.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
        type_info: std::ptr::null(),
        slots: ControlFlowTestDCEGotoTestVtable {
            destroy: ControlFlowTestDCEGotoTest::destroy,
            delete: |p0| unsafe {
                ControlFlowTestDCEGotoTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: ControlFlowTestDCEGotoTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(ControlFlowTestDCEGotoTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestLoopVarTest {
    pub base: ControlFlowTest,
}

impl ControlFlowTestLoopVarTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<ControlFlowTestLoopVarTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &ControlFlowTestLoopVarTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"test.CountOp(Opcode::kPendingLoopPhi)".as_ptr(),
                &0,
                &TestInstance::count_op(test, Opcode::PendingLoopPhi),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_FLOW_TEST_LOOP_VAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_loop_var_test_test_info() {
    *CONTROL_FLOW_TEST_LOOP_VAR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LoopVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                175,
            ))
            .0,
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrControlFlowTestLoopVarTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlFlowTestLoopVarTest>,
                    UniquePtrControlFlowTestLoopVarTest,
                >(
                    TestFactoryImpl::<ControlFlowTestLoopVarTest>::new_control_flow_test_loop_var_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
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
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let p = TestInstance::get_parameter::<Object>(asm, 0).base;
        let v1 = VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::new_variable(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            RegisterRepresentation::tagged().base,
        );
        let v2 = VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::new_variable(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            RegisterRepresentation::tagged().base,
        );
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::set_variable::<
            AssemblerVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), v1, p);
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::set_variable::<
            AssemblerVariableReducer,
        >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), v2, p);
        rt::object!(
            LoopLabelWord32,
            loop_ = LoopLabelWord32::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end = Label::<LabelBase<false, Word32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterfaceVariableReducer::control_flow_helper_goto_loop_label_ref::<
            LabelBase<true, Word32>,
            LabelBaseBlockData<true, Word32>,
            optional_2<TupleV<V<Word32>>, OptionalMoveBaseWord32Tuple>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            (),
            (),
            (),
            List1_3,
        >(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            loop_,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
        );
        let (mut run_loop_186, iter) = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_loop::<
            LabelBase<true, Word32>,
            LabelBaseBlockData<true, Word32>,
            optional_2<TupleV<V<Word32>>, OptionalMoveBaseWord32Tuple>,
            TupleBoolV<V<Word32>>,
            List1_3,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            loop_,
            SourceLocation::current_if_debug(),
        )
        .parts();
        while run_loop_186 {
            AssemblerOpInterfaceVariableReducer::control_flow_helper_goto_if::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                (),
                (),
                (),
                List1_3,
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceVariableReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        ConstOrV::<Word32, u32>::from_v(iter),
                        ConstOrV::<Word32, u32>::new(42),
                    ),
                    BranchHint::None,
                ),
                end,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(15),
            );
            VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>::set_variable::<
                AssemblerVariableReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                v1,
                AssemblerOpInterfaceVariableReducer::smi_constant_3(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    Smi::from_int(17),
                )
                .base,
            );
            AssemblerOpInterfaceVariableReducer::control_flow_helper_goto_loop_label_ref::<
                LabelBase<true, Word32>,
                LabelBaseBlockData<true, Word32>,
                optional_2<TupleV<V<Word32>>, OptionalMoveBaseWord32Tuple>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                (),
                (),
                (),
                List1_3,
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                loop_,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterfaceVariableReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    ConstOrV::<Word32, u32>::from_v(iter),
                    ConstOrV::<Word32, u32>::new(1),
                )),
            );
            AssemblerOpInterfaceVariableReducer::control_flow_helper_end_loop::<
                LabelBase<true, Word32>,
                LabelBaseBlockData<true, Word32>,
                optional_2<TupleV<V<Word32>>, OptionalMoveBaseWord32Tuple>,
            >(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), loop_);
            run_loop_186 = false;
        }
        let ret_ =
            AssemblerOpInterfaceVariableReducer::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                List1_3,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), end, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        let t = AssemblerOpInterfaceVariableReducer::word32_mul(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            ConstOrV::<Word32, u32>::from_v(ret_),
            ConstOrV::<Word32, u32>::from_op_index(VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
            >::get_variable(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                v1,
            )),
        )
        .base;
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            AssemblerOpInterfaceVariableReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                ConstOrV::<Word32, u32>::from_op_index(t),
                ConstOrV::<Word32, u32>::from_op_index(VariableReducer::<
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                >::get_variable(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    v2,
                )),
            )
            .base,
        );
    }
}

impl ControlFlowTestLoopVarTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_LOOP_VAR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
        type_info: std::ptr::null(),
        slots: ControlFlowTestLoopVarTestVtable {
            destroy: ControlFlowTestLoopVarTest::destroy,
            delete: |p0| unsafe {
                ControlFlowTestLoopVarTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: ControlFlowTestLoopVarTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(ControlFlowTestLoopVarTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);

/// Checks that when SelectLowering lowers a Select feeding into a Goto to a
/// shared merge block, BranchElimination folds the intermediate Phi+Goto merge
/// block into the outer merge block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringMergeFoldingTest {
    pub base: ControlFlowTest,
}

impl ControlFlowTestSelectLoweringMergeFoldingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation_register_representation(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 2>(TEST_BODY_REPS.p()),
                |asm: *mut TestInstance| {
                    let c1 = TestInstance::get_parameter::<Word32>(asm, 0);
                    let c2 = TestInstance::get_parameter::<Word32>(asm, 1);
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<TestInstance, AssemblerVariableReducer>(
                            asm,
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    ConditionWithHint::new(c1, BranchHint::None),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word32>,
                                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                    TupleV<V<Word32>>,
                                    TupleConstOrV<ConstOrV<Word32, u32>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_3,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(10),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word32>,
                                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                    TupleV<V<Word32>>,
                                    TupleConstOrV<ConstOrV<Word32, u32>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_3,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                        AssemblerOpInterfaceVariableReducer::conditional_word32(
                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                            ConstOrV::<Word32, u32>::from_v(c2),
                                            AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                20,
                                            ),
                                            AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                30,
                                            ),
                                            BranchHint::None,
                                        ),
                                    ),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_3,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    // Emit enough operations so that `done` is not itself cloned by Return
                    // tail-duplication (MAX_OP_COUNT_FOR_CLONING = 13).
                    let mut acc = result;
                    for i in 0..50i32 {
                        acc = AssemblerOpInterfaceVariableReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                            ConstOrV::<Word32, u32>::from_v(acc),
                            ConstOrV::<Word32, u32>::new(i as u32),
                        );
                    }
                    AssemblerOpInterfaceVariableReducer::return_(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        acc.base,
                    );
                }
            )
        );
        TestInstance::run::<
            AssemblerSelectLoweringReducer,
            SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
            (),
            (),
        >(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Phi),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_3::<
            AssemblerBranchEliminationReducer,
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            List1GraphEmitter,
        >(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Phi),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_select_lowering_merge_folding_test_test_info() {
    *CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SelectLoweringMergeFolding".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 205)).0, get_type_id_control_flow_test(), SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 205), SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(), 205), UniquePtrControlFlowTestSelectLoweringMergeFoldingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ControlFlowTestSelectLoweringMergeFoldingTest>, UniquePtrControlFlowTestSelectLoweringMergeFoldingTest>(TestFactoryImpl::<ControlFlowTestSelectLoweringMergeFoldingTest>::new_control_flow_test_select_lowering_merge_folding_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_REPS: rt::Const<array<RegisterRepresentation, 2>> = rt::Const::new(rt::zeroed());

impl ControlFlowTestSelectLoweringMergeFoldingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_VTABLE);
        // Checks that when SelectLowering lowers a Select feeding into a Goto to a
        // shared merge block, BranchElimination folds the intermediate Phi+Goto merge
        // block into the outer merge block.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
    type_info: std::ptr::null(),
    slots: ControlFlowTestSelectLoweringMergeFoldingTestVtable {
        destroy: ControlFlowTestSelectLoweringMergeFoldingTest::destroy,
        delete: |p0| unsafe {
            ControlFlowTestSelectLoweringMergeFoldingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ControlFlowTestSelectLoweringMergeFoldingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl ControlFlowTestSelectLoweringReturnMergeFoldingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation_register_representation(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 2>(
                    CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_BODY_REPS.p()
                ),
                |asm: *mut TestInstance| {
                    let c1 = TestInstance::get_parameter::<Word32>(asm, 0);
                    let c2 = TestInstance::get_parameter::<Word32>(asm, 1);
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<TestInstance, AssemblerVariableReducer>(
                            asm,
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    ConditionWithHint::new(c1, BranchHint::None),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word32>,
                                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                    TupleV<V<Word32>>,
                                    TupleConstOrV<ConstOrV<Word32, u32>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_3,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(10),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word32>,
                                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                    TupleV<V<Word32>>,
                                    TupleConstOrV<ConstOrV<Word32, u32>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_3,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                        AssemblerOpInterfaceVariableReducer::conditional_word32(
                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                            ConstOrV::<Word32, u32>::from_v(c2),
                                            AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                20,
                                            ),
                                            AssemblerOpInterfaceVariableReducer::word32_constant_i32(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                30,
                                            ),
                                            BranchHint::None,
                                        ),
                                    ),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_3,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    AssemblerOpInterfaceVariableReducer::return_(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        result.base,
                    );
                }
            )
        );
        TestInstance::run::<
            AssemblerSelectLoweringReducer,
            SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
            (),
            (),
        >(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Phi),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_3::<
            AssemblerBranchEliminationReducer,
            BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
            List1GraphEmitter,
        >(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Phi),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_control_flow_test_select_lowering_return_merge_folding_test_test_info() {
    *CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SelectLoweringReturnMergeFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                240,
            ))
            .0,
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlFlowTestSelectLoweringReturnMergeFoldingTest>,
                    UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest,
                >(TestFactoryImpl::<
                    ControlFlowTestSelectLoweringReturnMergeFoldingTest,
                >::new_control_flow_test_select_lowering_return_merge_folding_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_BODY_REPS: rt::Const<
    array<RegisterRepresentation, 2>,
> = rt::Const::new(rt::zeroed());

impl ControlFlowTestSelectLoweringReturnMergeFoldingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            rt::table!(CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_VTABLE);
        // Checks that when SelectLowering lowers a Select feeding into a Goto to a
        // shared Return merge block, BranchElimination inlines both the intermediate
        // Phi+Goto merge block and the Return block in a single pass.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlFlowTest::destroy(this as *mut ControlFlowTest); }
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
    type_info: std::ptr::null(),
    slots: ControlFlowTestSelectLoweringReturnMergeFoldingTestVtable {
        destroy: ControlFlowTestSelectLoweringReturnMergeFoldingTest::destroy,
        delete: |p0| unsafe {
            ControlFlowTestSelectLoweringReturnMergeFoldingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ControlFlowTestSelectLoweringReturnMergeFoldingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
