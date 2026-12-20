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
use crate::lib::string::basic_string;
use crate::lib::tuple::{TupleWord32, TupleWord32VBool, tuple, tuple_5};
use crate::lib::vector::VectorBlockPtrAllocator;
use crate::src::base::vector::{vector_of, vector_of_array};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState, EmitProjectionReducerVariableReducer,
    GraphEmitterVariableReducer, Label, LabelBaseLikelyness, LabelBaseWord32NoLoop, LabelBase_2, Label_2, LoopLabel_2,
    ReducerBase,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{ConstOrVWord32, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{Opcode, SwitchOpCase};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::UnionHeapObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_control_flow_test;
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
pub struct ControlFlowTest {
    pub base: ReducerTest,
}

impl ControlFlowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const CONTROL_FLOW_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        TestInstance::run(test);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestDefaultBlockInliningTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultBlockInlining".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrControlFlowTestDefaultBlockInliningTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestDefaultBlockInliningTest>>(TestFactoryImplVtable::<ControlFlowTestDefaultBlockInliningTest>::new_control_flow_test_default_block_inlining_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
                Label_2,
                l = Label_2::construct::<TestInstance, AssemblerVariableReducer>(
                    asm,
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                l,
                rt::zeroed!(tuple_5),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind::<
                Label_2,
                tuple<bool>,
                LabelBase_2<false>,
            >(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                l,
                SourceLocation::current_if_debug(),
            )
            .parts();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cond,
        );
    }
}

impl ControlFlowTestDefaultBlockInliningTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_DEFAULT_BLOCK_INLINING_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl call_runtime_unittest::Call for ControlFlowTestDefaultBlockInliningTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestDefaultBlockInliningTestTestBodyClosure::call(this, asm)
    }
}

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
        TestInstance::run_branch_elimination_reducer_machine_optimization_reducer(test);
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
        TestInstance::run(test);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestBranchEliminationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                60,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                60,
            ),
            UniquePtrControlFlowTestBranchEliminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestBranchEliminationTest>>(TestFactoryImplVtable::<ControlFlowTestBranchEliminationTest>::new_control_flow_test_branch_elimination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
        let cond = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tagged_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UnionHeapObject>::from_v_object(TestInstance::get_parameter::<Object>(asm, 0)),
            V::<UnionHeapObject>::from_v_smi(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::smi_constant(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    Smi::from_int(0),
                ),
            ),
        );
        let end = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        let cst1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            42,
        );
        rt::scoped!(VectorBlockPtrAllocator, destinations = VectorBlockPtrAllocator::new());
        for _ in 0..TEST_BODY_SIZE {
            VectorBlockPtrAllocator::push_back_move_move(
                &raw mut destinations,
                AssemblerVariableReducer::new_block(TestInstance::call(asm)),
            );
        }
        let cases = Zone::make::<ZoneVector<SwitchOpCase>>(
            Graph::graph_zone(TestInstance::graph(asm)),
            ZoneVector::<SwitchOpCase>::new(Graph::graph_zone(TestInstance::graph(asm))),
        );
        for i in 0..TEST_BODY_SIZE {
            ZoneVector::<SwitchOpCase>::push_back_move(
                cases,
                &mut SwitchOpCase::new(
                    i,
                    *VectorBlockPtrAllocator::index(&raw mut destinations, i as usize),
                    BranchHint::None,
                ),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::switch(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cond,
            vector_of::<ZoneVector<SwitchOpCase>, SwitchOpCase>(cases),
            end,
            BranchHint::None,
        );
        AssemblerVariableReducer::bind(
            TestInstance::call(asm),
            *VectorBlockPtrAllocator::index(&raw mut destinations, 0),
        );
        let b = AssemblerVariableReducer::new_block(TestInstance::call(asm));
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::branch_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cond,
            b,
            end,
            BranchHint::None,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), b);
        for i in 1..TEST_BODY_SIZE {
            let cst2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                1,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                *VectorBlockPtrAllocator::index(&raw mut destinations, i as usize),
            );
            AssemblerVariableReducer::bind(
                TestInstance::call(asm),
                *VectorBlockPtrAllocator::index(&raw mut destinations, i as usize),
            );
            let phi = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterVariableReducer>,
            >::phi_op_index_initializer_list(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                initializer_list::<OpIndex> {
                    __begin: &[cst1.base, cst2.base] as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                },
                RegisterRepresentation::word32(),
            ));
            let b1 = AssemblerVariableReducer::new_block(TestInstance::call(asm));
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::branch_word32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                phi,
                b1,
                end,
                BranchHint::None,
            );
            AssemblerVariableReducer::bind(TestInstance::call(asm), b1);
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            end,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), end);
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cond.base,
        );
    }
}

impl ControlFlowTestBranchEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_BRANCH_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl call_runtime_unittest::Call for ControlFlowTestBranchEliminationTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestBranchEliminationTestTestBodyClosure::call(this, asm)
    }
}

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
        TestInstance::run_loop_peeling_reducer(test);
    }
}

pub static CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_flow_test_loop_peeling_single_input_phi_test_test_info() {
    *CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopPeelingSingleInputPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrControlFlowTestLoopPeelingSingleInputPhiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestLoopPeelingSingleInputPhiTest>>(TestFactoryImplVtable::<ControlFlowTestLoopPeelingSingleInputPhiTest>::new_control_flow_test_loop_peeling_single_input_phi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            loop_,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), loop_);
        let cst = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            42,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            loop_body,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), loop_body);
        let phi = V::<WordWithBits<32>>::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::phi_op_index_initializer_list(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                initializer_list::<OpIndex> {
                    __begin: &[cst.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size: 1,
                },
                RegisterRepresentation::word32(),
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto_if_word32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            phi,
            outside,
            BranchHint::None,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            loop_,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), outside);
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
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
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_LOOP_PEELING_SINGLE_INPUT_PHI_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl call_runtime_unittest::Call for ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure::call(this, asm)
    }
}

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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestDCEGotoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DCEGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrControlFlowTestDCEGotoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestDCEGotoTest>>(
                    TestFactoryImplVtable::<ControlFlowTestDCEGotoTest>::new_control_flow_test_dce_goto_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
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
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            71,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            b4,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), b4);
        let cond = TestInstance::get_parameter::<Object>(asm, 0).base;
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterVariableReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_end_if_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_if(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            ConditionWithHint::new_op_index(cond, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        47,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        b2,
                    );
                    AssemblerVariableReducer::bind(TestInstance::call(asm), b2);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        53,
                    );
                } else if iteration == 1 && {
                    bound =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_else(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        19,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            42,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            b3,
        );
        AssemblerVariableReducer::bind(TestInstance::call(asm), b3);
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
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
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_DCE_GOTO_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl call_runtime_unittest::Call for ControlFlowTestDCEGotoTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestDCEGotoTestTestBodyClosure::call(this, asm)
    }
}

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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestLoopVarTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrControlFlowTestLoopVarTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestLoopVarTest>>(
                    TestFactoryImplVtable::<ControlFlowTestLoopVarTest>::new_control_flow_test_loop_var_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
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
        let v1 = VariableReducer::<EmitProjectionReducerVariableReducer>::new_variable(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack,
            RegisterRepresentation::tagged().base,
        );
        let v2 = VariableReducer::<EmitProjectionReducerVariableReducer>::new_variable(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack,
            RegisterRepresentation::tagged().base,
        );
        VariableReducer::<EmitProjectionReducerVariableReducer>::set_variable::<AssemblerVariableReducer>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack,
            v1,
            p,
        );
        VariableReducer::<EmitProjectionReducerVariableReducer>::set_variable::<AssemblerVariableReducer>(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack,
            v2,
            p,
        );
        rt::object!(
            LoopLabel_2<WordWithBits<32>>,
            loop_ = LoopLabel_2::<WordWithBits<32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<WordWithBits<32>>,
            end = Label::<WordWithBits<32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto_loop_label_ref::<
            LoopLabel_2<WordWithBits<32>>,
            *const tuple<ConstOrVWord32>,
            TupleWord32,
            tuple<ConstOrVWord32>,
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            loop_,
            &tuple::<ConstOrVWord32>::from_u_i32(0),
        );
        let (mut run_loop_186, iter) =
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_loop::<
                LoopLabel_2<WordWithBits<32>>,
                TupleWord32VBool,
            >(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                loop_,
                SourceLocation::current_if_debug(),
            )
            .parts();
        while run_loop_186 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto_if::<
                Label<WordWithBits<32>>,
                *const tuple<ConstOrVWord32>,
                TupleWord32,
                tuple<ConstOrVWord32>,
                LabelBaseWord32NoLoop,
            >(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        ConstOrVWord32::from_v(iter),
                        ConstOrVWord32::new(42),
                    ),
                    BranchHint::None,
                ),
                end,
                &tuple::<ConstOrVWord32>::from_u_i32(15),
            );
            VariableReducer::<EmitProjectionReducerVariableReducer>::set_variable::<AssemblerVariableReducer>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack,
                v1,
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::smi_constant(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    Smi::from_int(17),
                )
                .base,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto_loop_label_ref::<
                LoopLabel_2<WordWithBits<32>>,
                *const tuple<ConstOrVWord32>,
                TupleWord32,
                tuple<ConstOrVWord32>,
            >(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                loop_,
                &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterVariableReducer>,
                >::word32_add(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    ConstOrVWord32::from_v(iter),
                    ConstOrVWord32::new(1),
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_end_loop::<
                LoopLabel_2<WordWithBits<32>>,
            >(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                loop_,
            );
            run_loop_186 = false;
        }
        let ret_ = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind::<
            Label<WordWithBits<32>>,
            TupleWord32VBool,
            LabelBaseWord32NoLoop,
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            end,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        let t = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_mul(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(ret_),
            ConstOrVWord32::from_op_index(VariableReducer::<EmitProjectionReducerVariableReducer>::get_variable(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack,
                v1,
            )),
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_bitwise_and(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_op_index(t),
                ConstOrVWord32::from_op_index(VariableReducer::<EmitProjectionReducerVariableReducer>::get_variable(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack,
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
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_LOOP_VAR_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl call_runtime_unittest::Call for ControlFlowTestLoopVarTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestLoopVarTestTestBodyClosure::call(this, asm)
    }
}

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
            test = ReducerTest::create_from_graph_register_representation_test_body_closure::<
                ControlFlowTestSelectLoweringMergeFoldingTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 2>(TEST_BODY_REPS.p()),
                &ControlFlowTestSelectLoweringMergeFoldingTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_select_lowering_reducer(test);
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
        TestInstance::run_branch_elimination_reducer(test);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestSelectLoweringMergeFoldingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectLoweringMergeFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrControlFlowTestSelectLoweringMergeFoldingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestSelectLoweringMergeFoldingTest>>(TestFactoryImplVtable::<ControlFlowTestSelectLoweringMergeFoldingTest>::new_control_flow_test_select_lowering_merge_folding_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_REPS: rt::Const<array<RegisterRepresentation, 2>> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringMergeFoldingTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestSelectLoweringMergeFoldingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let c1 = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let c2 = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        rt::object!(
            Label<WordWithBits<32>>,
            done = Label::<WordWithBits<32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterVariableReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_end_if_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_if(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            ConditionWithHint::new(c1, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                        Label<WordWithBits<32>>,
                        *const tuple<ConstOrVWord32>,
                        TupleWord32,
                        tuple<ConstOrVWord32>,
                        LabelBaseWord32NoLoop,
                    >(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        done,
                        &tuple::<ConstOrVWord32>::from_u_i32(10),
                    );
                } else if iteration == 1 && {
                    bound =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_else(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                        Label<WordWithBits<32>>,
                        *const tuple<ConstOrVWord32>,
                        TupleWord32,
                        tuple<ConstOrVWord32>,
                        LabelBaseWord32NoLoop,
                    >(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        done,
                        &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(
                            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional_word32(
                                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                ConstOrVWord32::from_v(c2),
                                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                    20,
                                ),
                                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                    30,
                                ),
                                BranchHint::None,
                            ),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind::<
            Label<WordWithBits<32>>,
            TupleWord32VBool,
            LabelBaseWord32NoLoop,
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        // Emit enough operations so that `done` is not itself cloned by Return
        // tail-duplication (MAX_OP_COUNT_FOR_CLONING = 13).
        let mut acc = result;
        for i in 0..50i32 {
            acc = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(acc),
                ConstOrVWord32::new(i as u32),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            acc.base,
        );
    }
}

impl ControlFlowTestSelectLoweringMergeFoldingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_SELECT_LOWERING_MERGE_FOLDING_TEST_VTABLE.0.0.slots as *const rt::Table;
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

pub trait Call: Sized {
    unsafe fn call(this: *const Self, asm: *mut TestInstance);
}

impl Call for ControlFlowTestSelectLoweringMergeFoldingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestSelectLoweringMergeFoldingTestTestBodyClosure::call(this, asm)
    }
}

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
            test = ReducerTest::create_from_graph_register_representation_test_body_closure::<
                ControlFlowTestSelectLoweringReturnMergeFoldingTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 2>(
                    CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_BODY_REPS.p()
                ),
                &ControlFlowTestSelectLoweringReturnMergeFoldingTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_select_lowering_reducer(test);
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
        TestInstance::run_branch_elimination_reducer(test);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectLoweringReturnMergeFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            get_type_id_control_flow_test(),
            SuiteApiResolver::<ControlFlowTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<ControlFlowTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrControlFlowTestSelectLoweringReturnMergeFoldingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlFlowTestSelectLoweringReturnMergeFoldingTest>>(TestFactoryImplVtable::<ControlFlowTestSelectLoweringReturnMergeFoldingTest>::new_control_flow_test_select_lowering_return_merge_folding_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_TEST_BODY_REPS: rt::Const<
    array<RegisterRepresentation, 2>,
> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTestSelectLoweringReturnMergeFoldingTestTestBodyClosure {
    pub _empty: u8,
}

impl ControlFlowTestSelectLoweringReturnMergeFoldingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let c1 = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let c2 = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        rt::object!(
            Label<WordWithBits<32>>,
            done = Label::<WordWithBits<32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterVariableReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_end_if_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_if(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            ConditionWithHint::new(c1, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                        Label<WordWithBits<32>>,
                        *const tuple<ConstOrVWord32>,
                        TupleWord32,
                        tuple<ConstOrVWord32>,
                        LabelBaseWord32NoLoop,
                    >(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        done,
                        &tuple::<ConstOrVWord32>::from_u_i32(10),
                    );
                } else if iteration == 1 && {
                    bound =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_else(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_goto::<
                        Label<WordWithBits<32>>,
                        *const tuple<ConstOrVWord32>,
                        TupleWord32,
                        tuple<ConstOrVWord32>,
                        LabelBaseWord32NoLoop,
                    >(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        done,
                        &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(
                            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::conditional_word32(
                                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                ConstOrVWord32::from_v(c2),
                                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                    20,
                                ),
                                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                    30,
                                ),
                                BranchHint::None,
                            ),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind::<
            Label<WordWithBits<32>>,
            TupleWord32VBool,
            LabelBaseWord32NoLoop,
        >(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            result.base,
        );
    }
}

impl ControlFlowTestSelectLoweringReturnMergeFoldingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlFlowTest::construct(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_FLOW_TEST_SELECT_LOWERING_RETURN_MERGE_FOLDING_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl Call for ControlFlowTestSelectLoweringReturnMergeFoldingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ControlFlowTestSelectLoweringReturnMergeFoldingTestTestBodyClosure::call(this, asm)
    }
}
