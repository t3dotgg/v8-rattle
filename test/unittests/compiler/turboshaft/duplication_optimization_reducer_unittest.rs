// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5980_75980, make_unique_T_712, unique_ptr_3a76, unique_ptr_7ee9, unique_ptr_939e, unique_ptr_c9f7,
    unique_ptr_d058, unique_ptr_f305,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_256_b3ee3;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint, GraphEmitter_c6a5,
    ReducerBase, turboshaft_LoopLabel_9a313,
};
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, Operation, OperationT, ParameterOp, SelectOp, comparison_op_kind, opcode,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::lib::tuple::get_1_bool_V_Word32;
use crate::src::flags::flags::FlagValues;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::lib::tuple::get_0_bool_V_Word32_1102;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_BlockIndex_BlockIndex;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_de83;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub Setup: unsafe fn(*mut DuplicationOptimizationReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_vtable {
        destroy: DuplicationOptimizationReducerTest::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

/// Returns the branch on the comparison (the other branch is on a parameter).
pub unsafe fn GetBranchOnComparison(test: *mut TestInstance) -> *const BranchOp {
    let mut result: *const BranchOp = std::ptr::null::<BranchOp>();
    let range_1 = Graph::AllOperations(TestInstance::graph(test));
    let mut begin_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_begin_const_1eae7(&raw const range_1);
    let end_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_end_const_5cd47(&raw const range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let op =
                Graph_OperationIterator::<*mut Graph>::turboshaft_op_deref_5b53e(&raw mut begin_1) as *const Operation;
            let branch = Operation::turboshaft_TryCast_const_1024_c504d::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if branch.is_null()
                || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ParameterOp>::turboshaft_opcode_89d2a }>(
                    Graph::Get(TestInstance::graph(test), BranchOp::condition(branch).base),
                )
            {
                break 'next;
            }
            rt::check!(result.is_null(), V8_Fatal, c"(result) == nullptr");
            result = branch;
        }
        Graph_OperationIterator::<*mut Graph>::turboshaft_op_inc_42595(&raw mut begin_1);
    }
    rt::check!(!result.is_null(), V8_Fatal, c"(result) != nullptr");
    result
}

/// The number of comparisons that are not used (and thus not emitted by the
/// InstructionSelector).
pub unsafe fn CountUnusedComparisons(test: *mut TestInstance) -> usize {
    let mut count: usize = 0;
    let range_1 = Graph::AllOperations(TestInstance::graph(test));
    let mut begin_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_begin_const_1eae7(&raw const range_1);
    let end_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_end_const_5cd47(&raw const range_1);
    while begin_1.op_ne(end_1) {
        let op = Graph_OperationIterator::<*mut Graph>::turboshaft_op_deref_5b53e(&raw mut begin_1) as *const Operation;
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(op)
            && (*op).saturated_use_count.Is(0)
        {
            count = count.wrapping_add(1);
        }
        Graph_OperationIterator::<*mut Graph>::turboshaft_op_inc_42595(&raw mut begin_1);
    }
    count
}

pub static kParameterReps: rt::Const<__Cr_array_b7f31<RegisterRepresentation, 4>> = rt::Const::new(rt::zeroed());

/// A comparison whose only use is a branch in a later block is re-emitted right
/// before that branch, so that the InstructionSelector can combine them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison whose only use is a branch in a later block is re-emitted right
        // before that branch, so that the InstructionSelector can combine them.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__6cf17(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let branch = GetBranchOnComparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        let condition = Operation::turboshaft_TryCast_const_1024_c504d::<
            ComparisonOp,
            { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
        >(Graph::Get_const(graph, BranchOp::condition(branch).base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ComparisonOp>(
                &raw mut gtest_ar,
                c"condition".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const condition,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1415_3694e(
                &raw mut gtest_ar,
                c"ComparisonOp::Kind::kEqual".as_ptr(),
                c"condition->kind".as_ptr(),
                &comparison_op_kind::kEqual,
                &raw const (*condition).kind,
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_BlockIndex_BlockIndex(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::BlockOf(graph, BranchOp::condition(branch).base),
                &Graph::BlockOf(graph, Graph::Index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // The original comparison is still in the graph, but unused.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &2,
                &TestInstance::CountOp(test, opcode::kComparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &1,
                &CountUnusedComparisons(test),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_test_info_() {
    *DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c9f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SinkComparisonIntoBranchBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                53,
            ),
            unique_ptr_c9f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test,
                >::internal_new_4cd9e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let c = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 2);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b));
        // An unrelated branch, so that the branch on {comparison} is in
        // another block.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(comparison, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            1,
                        )
                        .base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

/// Same for a select.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Same for a select.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d1e19(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let graph = TestInstance::graph(test) as *const Graph;
        let mut select: *const SelectOp = std::ptr::null::<SelectOp>();
        let range_1 = Graph::AllOperations_const(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            let s = Operation::turboshaft_TryCast_const_1024_c504d::<
                SelectOp,
                { OperationT::<SelectOp>::turboshaft_opcode_f3805 },
            >(op);
            if !s.is_null() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd::<SelectOp>(
                        &raw mut gtest_ar,
                        c"select".as_ptr(),
                        c"nullptr".as_ptr(),
                        &raw const select,
                        &std::ptr::null_mut::<rt::c_void>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(), 105, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                select = s;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<SelectOp>(
                &raw mut gtest_ar,
                c"select".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const select,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
                >(Graph::Get_const(
                    graph,
                    SelectOp::cond(select).base,
                ))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 85,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph.Get(select->cond()).Is<ComparisonOp>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_BlockIndex_BlockIndex(
                &raw mut gtest_ar,
                c"graph.BlockOf(select->cond())".as_ptr(),
                c"graph.BlockOf(graph.Index(*select))".as_ptr(),
                &Graph::BlockOf(graph, SelectOp::cond(select).base),
                &Graph::BlockOf(graph, Graph::Index(graph, &raw const (*select).base.base.base)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &1,
                &CountUnusedComparisons(test),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_test_info_() {
    *DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_939e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SinkComparisonIntoSelectBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_939e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test,
                >::internal_new_2e93b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let c = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 2);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_4f378(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(comparison), ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b)).base);
    }
}

/// A comparison that is already in the block of the branch using it is left
/// alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison that is already in the block of the branch using it is left
        // alone.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__fda71(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::CountOp(test, opcode::kComparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let branch = GetBranchOnComparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_BlockIndex_BlockIndex(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::BlockOf(graph, BranchOp::condition(branch).base),
                &Graph::BlockOf(graph, Graph::Index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_test_info_() {
    *DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d058);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeepComparisonInBranchBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_d058::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test,
                >::internal_new_4290a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let c = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 2);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            1,
                        )
                        .base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

/// A comparison that is not in the single predecessor of the block of the
/// branch, and whose inputs are only used by it, is left alone, so as not to
/// extend the live ranges of its inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison that is not in the single predecessor of the block of the
        // branch, and whose inputs are only used by it, is left alone, so as not to
        // extend the live ranges of its inputs.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__4633f(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::CountOp(test, opcode::kComparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let branch = GetBranchOnComparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_BlockIndex_BlockIndex(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::BlockOf(graph, BranchOp::condition(branch).base),
                &Graph::BlockOf(graph, Graph::Index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_test_info_() {
    *DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a76);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeepComparisonNotInPredecessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_3a76::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test,
                >::internal_new_68a4a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let c = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 2);
        let d = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 3);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(d, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            3,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(comparison, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            1,
                        )
                        .base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

/// When one of its inputs has other uses, a comparison is re-emitted right
/// before the branch even if it is further away.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // When one of its inputs has other uses, a comparison is re-emitted right
        // before the branch even if it is further away.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__a050f(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let branch = GetBranchOnComparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_BlockIndex_BlockIndex(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::BlockOf(graph, BranchOp::condition(branch).base),
                &Graph::BlockOf(graph, Graph::Index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &1,
                &CountUnusedComparisons(test),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_test_info_() {
    *DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ee9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SinkComparisonWithSharedInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_7ee9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test,
                >::internal_new_d92df());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let c = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 2);
        let d = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 3);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(c, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(d, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            3,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(comparison, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        a.base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

/// A comparison is not re-emitted into a loop header, even though it is in the
/// only predecessor of the loop header seen so far: it would be recomputed at
/// each iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison is not re-emitted into a loop header, even though it is in the
        // only predecessor of the loop header seen so far: it would be recomputed at
        // each iteration.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__9fa95(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::CountOp(test, opcode::kComparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_test_info_() {
    *DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f305);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeepComparisonOutOfLoopHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                207,
            ),
            unique_ptr_f305::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test,
                >::internal_new_a8f65());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let c = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 2);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b));
        rt::local!(loop_, turboshaft_LoopLabel_9a313<WordWithBits<32>>);
        turboshaft_LoopLabel_9a313::<WordWithBits<32>>::ctor_TestInstance(loop_, Asm, SourceLocation::CurrentIfDebug());
        let _loop = rt::guard(loop_);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_Goto_LoopLabel_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            loop_,
            &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(c),
        );
        let mut parts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_BindLoop_LoopLabel_Word32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                loop_,
                SourceLocation::CurrentIfDebug(),
            );
        let run_loop_215 = get_0_bool_V_Word32_1102(&raw mut parts);
        let mut iteration = get_1_bool_V_Word32(&raw mut parts);
        while *run_loop_215 {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(comparison, branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            a.base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_Goto_LoopLabel_Word32(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, loop_, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*iteration), ConstOrV_Word32_u32::new(1))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ControlFlowHelper_EndLoop_LoopLabel_Word32(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                loop_,
            );
            *run_loop_215 = false;
        }
    }
}

/// Only the first use of a comparison in the output graph is considered: here,
/// it is a branch in the same block, so the comparison is not re-emitted for
/// the second branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test {
    pub base: DuplicationOptimizationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_vtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test),
    pub SetUp: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test),
    pub TearDown: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test),
    pub TestBody: unsafe fn(*mut DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test),
    pub Setup: unsafe fn(
        *mut DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_vtable {
        destroy: DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test::dtor,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducerTest::ctor(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Only the first use of a comparison in the output graph is considered: here,
        // it is a branch in the same block, so the comparison is not re-emitted for
        // the second branch.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__07ffb(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_b3ee3::<RegisterRepresentation, 4>(kParameterReps.p()),
            &DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_DuplicationOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::CountOp(test, opcode::kComparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &0,
                &CountUnusedComparisons(test),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_test_info_() {
    *DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5980_75980);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DuplicationOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeepComparisonWithEarlierUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            GetTypeId_de83(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                231,
            ),
            __Cr_unique_ptr_5980_75980::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test>,
                >(TestFactoryImpl::<
                    DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test,
                >::internal_new_f50fc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducerTest::dtor(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(Asm, 1);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(comparison, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_c6a5>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_1a5eb(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_9fa57(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(comparison, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            1,
                        )
                        .base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_f2bbc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_32501(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}
