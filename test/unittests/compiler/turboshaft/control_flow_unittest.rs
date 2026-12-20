// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/control-flow-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_dc0a_0dc0a, make_unique_T_712, unique_ptr_1952, unique_ptr_5762, unique_ptr_7b64, unique_ptr_8264,
    unique_ptr_c96d, unique_ptr_ed6e,
};
use crate::lib::__vector::vector::__Cr_vector_Block_ptr_fe619;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::base::vector::{base_VectorOf_T_256_b3ee3, base_VectorOf_T_256_de741};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint,
    EmitProjectionReducer_dbf2, GraphEmitter_c6a5, ReducerBase, kUnknown, turboshaft_Label_12b82,
    turboshaft_Label_6dde7, turboshaft_LoopLabel_9a313,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{SwitchOp_Case, opcode};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::copies::lib::tuple::get_1_bool_V_Word32;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::MaybeObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::lib::tuple::get_0_bool_V_Word32_1102;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_VariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLE_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ControlFlowTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest),
    pub delete: unsafe fn(*mut ControlFlowTest),
    pub SetUp: unsafe fn(*mut ControlFlowTest),
    pub TearDown: unsafe fn(*mut ControlFlowTest),
    pub TestBody: unsafe fn(*mut ControlFlowTest),
    pub Setup: unsafe fn(*mut ControlFlowTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_VTABLE: rt::Const<(rt::VTable<ControlFlowTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlFlowTest_vtable {
        destroy: ControlFlowTest::dtor,
        delete: |p0| unsafe {
            ControlFlowTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlFlowTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const ControlFlowTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

/// This test creates a chain of empty blocks linked by Gotos. CopyingPhase
/// should automatically inline them, leading to the graph containing a single
/// block after a single CopyingPhase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_DefaultBlockInlining_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_DefaultBlockInlining_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_DefaultBlockInlining_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_DefaultBlockInlining_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_DefaultBlockInlining_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_DefaultBlockInlining_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_DefaultBlockInlining_Test),
    pub Setup: unsafe fn(*mut ControlFlowTest_DefaultBlockInlining_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_DefaultBlockInlining_Test_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTest_DefaultBlockInlining_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlFlowTest_DefaultBlockInlining_Test_vtable {
        destroy: ControlFlowTest_DefaultBlockInlining_Test::dtor,
        delete: |p0| unsafe {
            ControlFlowTest_DefaultBlockInlining_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ControlFlowTest_DefaultBlockInlining_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlFlowTest_DefaultBlockInlining_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlFlowTest_DefaultBlockInlining_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test creates a chain of empty blocks linked by Gotos. CopyingPhase
        // should automatically inline them, leading to the graph containing a single
        // block after a single CopyingPhase.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_f9992(
            test,
            this as *mut ReducerTest,
            1,
            &ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"test.graph().block_count()".as_ptr(),
                c"1u".as_ptr(),
                &Graph::block_count(TestInstance::graph(test)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static ControlFlowTest_DefaultBlockInlining_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_DefaultBlockInlining_Test_test_info_() {
    *ControlFlowTest_DefaultBlockInlining_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5762);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DefaultBlockInlining".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_ControlFlowTest(),
                SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    30,
                ),
                SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    30,
                ),
                unique_ptr_5762::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_DefaultBlockInlining_Test>>(
                        TestFactoryImpl::<ControlFlowTest_DefaultBlockInlining_Test>::internal_new_c63c3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ControlFlowTest_DefaultBlockInlining_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let cond = TestInstance::GetParameter::<Object>(Asm, 0).base;
        for _ in 0..10000i32 {
            rt::local!(l, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_TestInstance(l, Asm, kUnknown, SourceLocation::CurrentIfDebug());
            let _l = rt::guard(l);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_20fa2(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, l, rt::zeroed!(__Cr_tuple_ae173));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_8e01b(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, l, SourceLocation::CurrentIfDebug());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            cond,
        );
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
pub struct ControlFlowTest_BranchElimination_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_BranchElimination_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_BranchElimination_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_BranchElimination_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_BranchElimination_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_BranchElimination_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_BranchElimination_Test),
    pub Setup: unsafe fn(*mut ControlFlowTest_BranchElimination_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_BranchElimination_Test_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTest_BranchElimination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlFlowTest_BranchElimination_Test_vtable {
        destroy: ControlFlowTest_BranchElimination_Test::dtor,
        delete: |p0| unsafe {
            ControlFlowTest_BranchElimination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ControlFlowTest_BranchElimination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlFlowTest_BranchElimination_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlFlowTest_BranchElimination_Test_VTABLE.0.0.slots as *const rt::Table;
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

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_30e44(
            test,
            this as *mut ReducerTest,
            1,
            &ControlFlowTest_BranchElimination_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        // BranchElimination should remove all branches, but will not inline the
        // destinations right away.
        TestInstance::Run_1f74(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kBranch)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kBranch),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // An empty phase will then inline the empty intermediate blocks.
        TestInstance::Run(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The graph should now contain 2 blocks per case (1 edge-split + 1 merge),
        // and a few blocks before and after (the switch and the return for
        // instance). To make this test a bit future proof, we just check that the
        // number of block is "number of cases * 2 + a few more blocks" rather than
        // computing the exact expected number of blocks.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_u32_usize(
                &raw mut gtest_ar,
                c"test.graph().block_count()".as_ptr(),
                c"static_cast<size_t>(kSize * 2 + kMaxOtherBlocksCount)".as_ptr(),
                &Graph::block_count(TestInstance::graph(test)),
                &((200i32 * 2 + 10) as usize),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }
}

pub static ControlFlowTest_BranchElimination_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_BranchElimination_Test_test_info_() {
    *ControlFlowTest_BranchElimination_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_dc0a_0dc0a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BranchElimination".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_ControlFlowTest(),
                SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    60,
                ),
                SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                    60,
                ),
                __Cr_unique_ptr_dc0a_0dc0a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_BranchElimination_Test>>(
                        TestFactoryImpl::<ControlFlowTest_BranchElimination_Test>::internal_new_17448(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ControlFlowTest_BranchElimination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

pub const ControlFlowTest_BranchElimination_Test_TestBody_kSize: i32 = 200;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_BranchElimination_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_BranchElimination_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9de71(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, V::<MaybeObject>::new_T::<Object>(TestInstance::GetParameter::<Object>(Asm, 0)), V::<MaybeObject>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_SmiConstant_Tagged_Smi_56834(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, Smi::FromInt(0))));
        let end = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        let cst1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            42,
        );
        let mut destinations = __Cr_vector_Block_ptr_fe619::new();
        let _destinations = rt::guard(&raw mut destinations);
        for _ in 0..ControlFlowTest_BranchElimination_Test_TestBody_kSize {
            __Cr_vector_Block_ptr_fe619::__Cr_push_back_T_780bf(
                &raw mut destinations,
                Assembler_VariableReducer::NewBlock(TestInstance::call(Asm)),
            );
        }
        let cases = Zone::internal_New_T_102_41a51::<ZoneVector<SwitchOp_Case>>(
            Graph::graph_zone(TestInstance::graph(Asm)),
            ZoneVector::<SwitchOp_Case>::new(Graph::graph_zone(TestInstance::graph(Asm))),
        );
        for i in 0..ControlFlowTest_BranchElimination_Test_TestBody_kSize {
            ZoneVector::<SwitchOp_Case>::internal_push_back_T_ed28d(
                cases,
                &mut SwitchOp_Case::new(
                    i,
                    *__Cr_vector_Block_ptr_fe619::op_index(&raw mut destinations, i as usize),
                    branch_hint::kNone,
                ),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Switch_V_Word32_Vector_Case_Block_ptr_BranchHint_4fa9a(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, cond, base_VectorOf_T_256_de741::<SwitchOp_Case>(cases), end, branch_hint::kNone);
        Assembler_VariableReducer::Bind(
            TestInstance::call(Asm),
            *__Cr_vector_Block_ptr_fe619::op_index(&raw mut destinations, 0),
            SourceLocation::CurrentIfDebug(),
        );
        let b = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_82267(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, cond, b, end, branch_hint::kNone);
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), b, SourceLocation::CurrentIfDebug());
        for i in 1..ControlFlowTest_BranchElimination_Test_TestBody_kSize {
            let cst2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                1,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                *__Cr_vector_Block_ptr_fe619::op_index(&raw mut destinations, i as usize),
            );
            Assembler_VariableReducer::Bind(
                TestInstance::call(Asm),
                *__Cr_vector_Block_ptr_fe619::op_index(&raw mut destinations, i as usize),
                SourceLocation::CurrentIfDebug(),
            );
            let phi = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Phi_initializer_list_OpIndex_RegisterRepresentation_7bf2a(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, initializer_list::<OpIndex> { __begin_: &[cst1.base, cst2.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, RegisterRepresentation::Word32()));
            let b1 = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_82267(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, phi, b1, end, branch_hint::kNone);
            Assembler_VariableReducer::Bind(TestInstance::call(Asm), b1, SourceLocation::CurrentIfDebug());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            end,
        );
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), end, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            cond.base,
        );
    }
}

/// When the block following a loop header has a single predecessor and contains
/// Phis with a single input, loop peeling should be careful not to think that
/// these phis are loop phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_LoopPeelingSingleInputPhi_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_LoopPeelingSingleInputPhi_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_LoopPeelingSingleInputPhi_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_LoopPeelingSingleInputPhi_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_LoopPeelingSingleInputPhi_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_LoopPeelingSingleInputPhi_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_LoopPeelingSingleInputPhi_Test),
    pub Setup:
        unsafe fn(*mut ControlFlowTest_LoopPeelingSingleInputPhi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_LoopPeelingSingleInputPhi_Test_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTest_LoopPeelingSingleInputPhi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlFlowTest_LoopPeelingSingleInputPhi_Test_vtable {
        destroy: ControlFlowTest_LoopPeelingSingleInputPhi_Test::dtor,
        delete: |p0| unsafe {
            ControlFlowTest_LoopPeelingSingleInputPhi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ControlFlowTest_LoopPeelingSingleInputPhi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlFlowTest_LoopPeelingSingleInputPhi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlFlowTest_LoopPeelingSingleInputPhi_Test_VTABLE.0.0.slots as *const rt::Table;
        // When the block following a loop header has a single predecessor and contains
        // Phis with a single input, loop peeling should be careful not to think that
        // these phis are loop phis.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_faee7(
            test,
            this as *mut ReducerTest,
            1,
            &ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_LoopPeelingReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
    }
}

pub static ControlFlowTest_LoopPeelingSingleInputPhi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_LoopPeelingSingleInputPhi_Test_test_info_() {
    *ControlFlowTest_LoopPeelingSingleInputPhi_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b64);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopPeelingSingleInputPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ControlFlowTest(),
            SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_7b64::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_LoopPeelingSingleInputPhi_Test>>(
                    TestFactoryImpl::<ControlFlowTest_LoopPeelingSingleInputPhi_Test>::internal_new_84c11(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlFlowTest_LoopPeelingSingleInputPhi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let loop_ = Assembler_VariableReducer::NewLoopHeader(TestInstance::call(Asm));
        let loop_body = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        let outside = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            loop_,
        );
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), loop_, SourceLocation::CurrentIfDebug());
        let cst = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            42,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            loop_body,
        );
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), loop_body, SourceLocation::CurrentIfDebug());
        let phi = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Phi_initializer_list_OpIndex_RegisterRepresentation_7bf2a(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, initializer_list::<OpIndex> { __begin_: &[cst.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, RegisterRepresentation::Word32()));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_868b5(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            phi,
            outside,
            branch_hint::kNone,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            loop_,
        );
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), outside, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                17,
            )
            .base,
        );
    }
}

/// This test checks that DeadCodeElimination (DCE) eliminates dead blocks
/// regardless or whether they are reached through a Goto or a Branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_DCEGoto_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_DCEGoto_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_DCEGoto_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_DCEGoto_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_DCEGoto_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_DCEGoto_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_DCEGoto_Test),
    pub Setup: unsafe fn(*mut ControlFlowTest_DCEGoto_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_DCEGoto_Test_VTABLE: rt::Const<(rt::VTable<ControlFlowTest_DCEGoto_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlFlowTest_DCEGoto_Test_vtable {
            destroy: ControlFlowTest_DCEGoto_Test::dtor,
            delete: |p0| unsafe {
                ControlFlowTest_DCEGoto_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: ControlFlowTest_DCEGoto_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ControlFlowTest_DCEGoto_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = &raw const ControlFlowTest_DCEGoto_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test checks that DeadCodeElimination (DCE) eliminates dead blocks
        // regardless or whether they are reached through a Goto or a Branch.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_b80c6(
            test,
            this as *mut ReducerTest,
            1,
            &ControlFlowTest_DCEGoto_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The final graph should contain at most 2 blocks (we currently don't
        // eliminate the initial empty block, so we end up with 2 blocks rather than
        // 1; a subsequent optimization phase would remove the empty 1st block).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_u32_usize(
                &raw mut gtest_ar,
                c"test.graph().block_count()".as_ptr(),
                c"static_cast<size_t>(2)".as_ptr(),
                &Graph::block_count(TestInstance::graph(test)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static ControlFlowTest_DCEGoto_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_DCEGoto_Test_test_info_() {
    *ControlFlowTest_DCEGoto_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c96d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DCEGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ControlFlowTest(),
            SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_c96d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_DCEGoto_Test>>(TestFactoryImpl::<
                    ControlFlowTest_DCEGoto_Test,
                >::internal_new_e2df8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlFlowTest_DCEGoto_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_DCEGoto_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_DCEGoto_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        // This whole graph only contains unused operations (except for the final
        // Return).
        let b1 = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        let b2 = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        let b3 = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        let b4 = Assembler_VariableReducer::NewBlock(TestInstance::call(Asm));
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), b1, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            71,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            b4,
        );
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), b4, SourceLocation::CurrentIfDebug());
        let cond = TestInstance::GetParameter::<Object>(Asm, 0).base;
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new_OpIndex(cond, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        47,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        b2,
                    );
                    Assembler_VariableReducer::Bind(TestInstance::call(Asm), b2, SourceLocation::CurrentIfDebug());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        53,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        19,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            42,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            b3,
        );
        Assembler_VariableReducer::Bind(TestInstance::call(Asm), b3, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                17,
            )
            .base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_LoopVar_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_LoopVar_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_LoopVar_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_LoopVar_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_LoopVar_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_LoopVar_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_LoopVar_Test),
    pub Setup: unsafe fn(*mut ControlFlowTest_LoopVar_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_LoopVar_Test_VTABLE: rt::Const<(rt::VTable<ControlFlowTest_LoopVar_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlFlowTest_LoopVar_Test_vtable {
            destroy: ControlFlowTest_LoopVar_Test::dtor,
            delete: |p0| unsafe {
                ControlFlowTest_LoopVar_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: ControlFlowTest_LoopVar_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ControlFlowTest_LoopVar_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) = &raw const ControlFlowTest_LoopVar_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_16078(
            test,
            this as *mut ReducerTest,
            1,
            &ControlFlowTest_LoopVar_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"test.CountOp(Opcode::kPendingLoopPhi)".as_ptr(),
                &0,
                &TestInstance::CountOp(test, opcode::kPendingLoopPhi),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static ControlFlowTest_LoopVar_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_LoopVar_Test_test_info_() {
    *ControlFlowTest_LoopVar_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed6e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ControlFlowTest(),
            SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_ed6e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_LoopVar_Test>>(TestFactoryImpl::<
                    ControlFlowTest_LoopVar_Test,
                >::internal_new_93fe6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlFlowTest_LoopVar_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_LoopVar_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_LoopVar_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let p = TestInstance::GetParameter::<Object>(Asm, 0).base;
        let v1 = VariableReducer::<EmitProjectionReducer_dbf2>::NewVariable(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677,
            RegisterRepresentation::Tagged().base,
        );
        let v2 = VariableReducer::<EmitProjectionReducer_dbf2>::NewVariable(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677,
            RegisterRepresentation::Tagged().base,
        );
        VariableReducer::<EmitProjectionReducer_dbf2>::turboshaft_SetVariable_Variable_OpIndex_667c2(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677,
            v1,
            p,
        );
        VariableReducer::<EmitProjectionReducer_dbf2>::turboshaft_SetVariable_Variable_OpIndex_667c2(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677,
            v2,
            p,
        );
        rt::local!(loop_, turboshaft_LoopLabel_9a313<WordWithBits<32>>);
        turboshaft_LoopLabel_9a313::<WordWithBits<32>>::ctor_TestInstance(loop_, Asm, SourceLocation::CurrentIfDebug());
        let _loop = rt::guard(loop_);
        rt::local!(end, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_TestInstance(
            end,
            Asm,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end = rt::guard(end);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_Goto_LoopLabel_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            loop_,
            &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0),
        );
        let mut parts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_BindLoop_LoopLabel_Word32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                loop_,
                SourceLocation::CurrentIfDebug(),
            );
        let run_loop_186 = get_0_bool_V_Word32_1102(&raw mut parts);
        let iter = get_1_bool_V_Word32(&raw mut parts);
        while *run_loop_186 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_4200d(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*iter), ConstOrV_Word32_u32::new(42)), branch_hint::kNone), end, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(15));
            VariableReducer::<EmitProjectionReducer_dbf2>::turboshaft_SetVariable_Variable_OpIndex_667c2(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677,
                v1,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_SmiConstant_Tagged_Smi_56834(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    Smi::FromInt(17),
                )
                .base,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_Goto_LoopLabel_Word32(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, loop_, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*iter), ConstOrV_Word32_u32::new(1))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_EndLoop_LoopLabel_Word32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                loop_,
            );
            *run_loop_186 = false;
        }
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_b78dc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, end, SourceLocation::CurrentIfDebug());
        let ret_ = get_1_bool_V_Word32(&raw mut parts_2);
        let t = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e9e6b(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*ret_), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(VariableReducer::<EmitProjectionReducer_dbf2>::GetVariable(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677, v1))).base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b4cb3(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(t), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(VariableReducer::<EmitProjectionReducer_dbf2>::GetVariable(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677, v2))).base);
    }
}

/// Checks that when SelectLowering lowers a Select feeding into a Goto to a
/// shared merge block, BranchElimination folds the intermediate Phi+Goto merge
/// block into the outer merge block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_SelectLoweringMergeFolding_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_SelectLoweringMergeFolding_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_SelectLoweringMergeFolding_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_SelectLoweringMergeFolding_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_SelectLoweringMergeFolding_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_SelectLoweringMergeFolding_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_SelectLoweringMergeFolding_Test),
    pub Setup:
        unsafe fn(*mut ControlFlowTest_SelectLoweringMergeFolding_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_SelectLoweringMergeFolding_Test_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTest_SelectLoweringMergeFolding_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlFlowTest_SelectLoweringMergeFolding_Test_vtable {
        destroy: ControlFlowTest_SelectLoweringMergeFolding_Test::dtor,
        delete: |p0| unsafe {
            ControlFlowTest_SelectLoweringMergeFolding_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ControlFlowTest_SelectLoweringMergeFolding_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlFlowTest_SelectLoweringMergeFolding_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlFlowTest_SelectLoweringMergeFolding_Test_VTABLE.0.0.slots as *const rt::Table;
        // Checks that when SelectLowering lowers a Select feeding into a Goto to a
        // shared merge block, BranchElimination folds the intermediate Phi+Goto merge
        // block into the outer merge block.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d607c(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 2>(
                ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_kReps.p(),
            ),
            &ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_SelectLoweringReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kPhi),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        TestInstance::Run_BranchEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kPhi),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }
}

pub static ControlFlowTest_SelectLoweringMergeFolding_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_SelectLoweringMergeFolding_Test_test_info_() {
    *ControlFlowTest_SelectLoweringMergeFolding_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8264);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectLoweringMergeFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ControlFlowTest(),
            SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_8264::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_SelectLoweringMergeFolding_Test>>(
                    TestFactoryImpl::<ControlFlowTest_SelectLoweringMergeFolding_Test>::internal_new_24275(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlFlowTest_SelectLoweringMergeFolding_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

pub static ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_kReps: rt::Const<
    __Cr_array_b7f31<RegisterRepresentation, 2>,
> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, Asm: *mut TestInstance) {
        let c1 = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let c2 = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_TestInstance(
            done,
            Asm,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c1, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(10));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Conditional_Word32_Word32(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(c2), AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, 20), AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, 30), branch_hint::kNone)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_b78dc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        // Emit enough operations so that `done` is not itself cloned by Return
        // tail-duplication (kMaxOpCountForCloning = 13).
        let mut acc = *result;
        for i in 0..50i32 {
            acc = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(acc), ConstOrV_Word32_u32::new(i as u32));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            acc.base,
        );
    }
}

/// Checks that when SelectLowering lowers a Select feeding into a Goto to a
/// shared Return merge block, BranchElimination inlines both the intermediate
/// Phi+Goto merge block and the Return block in a single pass.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_SelectLoweringReturnMergeFolding_Test {
    pub base: ControlFlowTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_SelectLoweringReturnMergeFolding_Test_vtable {
    pub destroy: unsafe fn(*mut ControlFlowTest_SelectLoweringReturnMergeFolding_Test),
    pub delete: unsafe fn(*mut ControlFlowTest_SelectLoweringReturnMergeFolding_Test),
    pub SetUp: unsafe fn(*mut ControlFlowTest_SelectLoweringReturnMergeFolding_Test),
    pub TearDown: unsafe fn(*mut ControlFlowTest_SelectLoweringReturnMergeFolding_Test),
    pub TestBody: unsafe fn(*mut ControlFlowTest_SelectLoweringReturnMergeFolding_Test),
    pub Setup: unsafe fn(
        *mut ControlFlowTest_SelectLoweringReturnMergeFolding_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ControlFlowTest_SelectLoweringReturnMergeFolding_Test_VTABLE: rt::Const<(
    rt::VTable<ControlFlowTest_SelectLoweringReturnMergeFolding_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlFlowTest_SelectLoweringReturnMergeFolding_Test_vtable {
        destroy: ControlFlowTest_SelectLoweringReturnMergeFolding_Test::dtor,
        delete: |p0| unsafe {
            ControlFlowTest_SelectLoweringReturnMergeFolding_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ControlFlowTest_SelectLoweringReturnMergeFolding_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ControlFlowTest_SelectLoweringReturnMergeFolding_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ControlFlowTest::ctor(this as *mut ControlFlowTest);
        *(this as *mut *const rt::Table) =
            &raw const ControlFlowTest_SelectLoweringReturnMergeFolding_Test_VTABLE.0.0.slots as *const rt::Table;
        // Checks that when SelectLowering lowers a Select feeding into a Goto to a
        // shared Return merge block, BranchElimination inlines both the intermediate
        // Phi+Goto merge block and the Return block in a single pass.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__79603(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 2>(
                ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_kReps.p(),
            ),
            &ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_SelectLoweringReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kPhi),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        TestInstance::Run_BranchEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kPhi)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kPhi),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }
}

pub static ControlFlowTest_SelectLoweringReturnMergeFolding_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ControlFlowTest_SelectLoweringReturnMergeFolding_Test_test_info_() {
    *ControlFlowTest_SelectLoweringReturnMergeFolding_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1952);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ControlFlowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectLoweringReturnMergeFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ControlFlowTest(),
            SuiteApiResolver::<ControlFlowTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<ControlFlowTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/control-flow-unittest.cc".as_ptr(),
                240,
            ),
            unique_ptr_1952::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ControlFlowTest_SelectLoweringReturnMergeFolding_Test>>(
                    TestFactoryImpl::<ControlFlowTest_SelectLoweringReturnMergeFolding_Test>::internal_new_a6783(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlFlowTest_SelectLoweringReturnMergeFolding_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ControlFlowTest::dtor(this as *mut ControlFlowTest); }
}

pub static ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_kReps: rt::Const<
    __Cr_array_b7f31<RegisterRepresentation, 2>,
> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, Asm: *mut TestInstance) {
        let c1 = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let c2 = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_TestInstance(
            done,
            Asm,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c1, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(10));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Conditional_Word32_Word32(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(c2), AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, 20), AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, 30), branch_hint::kNone)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_b78dc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            (*result).base,
        );
    }
}
