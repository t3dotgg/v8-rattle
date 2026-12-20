// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrDuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest,
    UniquePtrDuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest,
    UniquePtrDuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest,
    UniquePtrDuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest,
    UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest,
    UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest,
    UniquePtrDuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleWord32, TupleWord32VBool, tuple};
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check_not_null, check_null};
use crate::src::base::vector::vector_of_array;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState, GraphEmitterVariableReducer, LoopLabel_2,
    ReducerBase,
};
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrVWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ComparisonOpKind, Opcode, Operation, OperationT, ParameterOp, SelectOp,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_block_index;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_duplication_optimization_reducer_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_mutrtcvoid,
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
pub struct DuplicationOptimizationReducerTest {
    pub base: ReducerTest,
}

impl DuplicationOptimizationReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTest),
    pub setup: unsafe fn(*mut DuplicationOptimizationReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestVtable {
        destroy: DuplicationOptimizationReducerTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Returns the branch on the comparison (the other branch is on a parameter).
pub unsafe fn get_branch_on_comparison(test: *mut TestInstance) -> *const BranchOp {
    let mut result: *const BranchOp = std::ptr::null::<BranchOp>();
    let range = Graph::all_operations(TestInstance::graph(test));
    let mut begin = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const range);
    let end = iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const range);
    while begin.ne(end) {
        'next: {
            let op = OperationIterator::<*mut Graph>::deref(&raw mut begin) as *const Operation;
            let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(op);
            if branch.is_null()
                || Operation::is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>(Graph::get_mut(
                    TestInstance::graph(test),
                    BranchOp::condition(branch).base,
                ))
            {
                break 'next;
            }
            check_null!(result, c"(result) == nullptr");
            result = branch;
        }
        OperationIterator::<*mut Graph>::inc(&raw mut begin);
    }
    check_not_null!(result, c"(result) != nullptr");
    result
}

/// The number of comparisons that are not used (and thus not emitted by the
/// InstructionSelector).
pub unsafe fn count_unused_comparisons(test: *mut TestInstance) -> usize {
    let mut count: usize = 0;
    let range = Graph::all_operations(TestInstance::graph(test));
    let mut begin = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const range);
    let end = iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const range);
    while begin.ne(end) {
        let op = OperationIterator::<*mut Graph>::deref(&raw mut begin) as *const Operation;
        if Operation::is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(op) && (*op).saturated_use_count.is(0) {
            count = count.wrapping_add(1);
        }
        OperationIterator::<*mut Graph>::inc(&raw mut begin);
    }
    count
}

pub static PARAMETER_REPS: rt::Const<array<RegisterRepresentation, 4>> = rt::Const::new(rt::zeroed());

/// A comparison whose only use is a branch in a later block is re-emitted right
/// before that branch, so that the InstructionSelector can combine them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        let branch = get_branch_on_comparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        let condition = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(Graph::get(
            graph,
            BranchOp::condition(branch).base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<ComparisonOp>(
                &raw mut gtest_ar,
                c"condition".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const condition,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ComparisonOpKind, ComparisonOpKind>(
                &raw mut gtest_ar,
                c"ComparisonOp::Kind::kEqual".as_ptr(),
                c"condition->kind".as_ptr(),
                &ComparisonOpKind::Equal,
                &raw const (*condition).kind,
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<BlockIndex, BlockIndex>(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::block_of(graph, BranchOp::condition(branch).base),
                &Graph::block_of(graph, Graph::index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The original comparison is still in the graph, but unused.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &2,
                &TestInstance::count_op(test, Opcode::Comparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &1,
                &count_unused_comparisons(test),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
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
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SinkComparisonIntoBranchBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                53,
            ),
            UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest>::new_duplication_optimization_reducer_test_sink_comparison_into_branch_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let c = TestInstance::get_parameter::<WordWithBits<32>>(asm, 2);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::from_v(b),
        );
        // An unrelated branch, so that the branch on {comparison} is in
        // another block.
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
                            ConditionWithHint::new(c, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(comparison, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            1,
                        )
                        .base,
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_BRANCH_BLOCK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison whose only use is a branch in a later block is re-emitted right
        // before that branch, so that the InstructionSelector can combine them.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_BRANCH_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestVtable {
        destroy: DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self, asm: *mut TestInstance);
}

impl Call for DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure::call(this, asm)
    }
}

/// Same for a select.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        let graph = TestInstance::graph(test) as *const Graph;
        let mut select: *const SelectOp = std::ptr::null::<SelectOp>();
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let s = Operation::try_cast::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(op);
            if !s.is_null() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_ptr_mutrtcvoid_2::<SelectOp>(
                        &raw mut gtest_ar,
                        c"select".as_ptr(),
                        c"nullptr".as_ptr(),
                        &raw const select,
                        &std::ptr::null_mut::<rt::c_void>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(), 105, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                select = s;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<SelectOp>(
                &raw mut gtest_ar,
                c"select".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const select,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Operation::is::<
                        { OperationT::<ComparisonOp>::OPCODE as u8 },
                    >(Graph::get(
                        graph,
                        SelectOp::cond(select).base
                    ))),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 85,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph.Get(select->cond()).Is<ComparisonOp>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<BlockIndex, BlockIndex>(
                &raw mut gtest_ar,
                c"graph.BlockOf(select->cond())".as_ptr(),
                c"graph.BlockOf(graph.Index(*select))".as_ptr(),
                &Graph::block_of(graph, SelectOp::cond(select).base),
                &Graph::block_of(graph, Graph::index(graph, &raw const (*select).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &1,
                &count_unused_comparisons(test),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_sink_comparison_into_select_block_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SinkComparisonIntoSelectBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                87,
            ),
            UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest>::new_duplication_optimization_reducer_test_sink_comparison_into_select_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let c = TestInstance::get_parameter::<WordWithBits<32>>(asm, 2);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::from_v(b),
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
                            ConditionWithHint::new(c, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_select_2(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ConstOrVWord32::from_v(comparison),
                ConstOrVWord32::from_v(a),
                ConstOrVWord32::from_v(b),
            )
            .base,
        );
    }
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Same for a select.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestVtable {
        destroy: DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure::call(this, asm)
    }
}

/// A comparison that is already in the block of the branch using it is left
/// alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::count_op(test, Opcode::Comparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let branch = get_branch_on_comparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<BlockIndex, BlockIndex>(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::block_of(graph, BranchOp::condition(branch).base),
                &Graph::block_of(graph, Graph::index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_in_branch_block_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"KeepComparisonInBranchBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrDuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest>::new_duplication_optimization_reducer_test_keep_comparison_in_branch_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let c = TestInstance::get_parameter::<WordWithBits<32>>(asm, 2);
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
                            ConditionWithHint::new(c, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(
                                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
                                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                                    ConstOrVWord32::from_v(a),
                                    ConstOrVWord32::from_v(b),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            1,
                        )
                        .base,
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison that is already in the block of the branch using it is left
        // alone.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestVtable {
        destroy: DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure::call(this, asm)
    }
}

/// A comparison that is not in the single predecessor of the block of the
/// branch, and whose inputs are only used by it, is left alone, so as not to
/// extend the live ranges of its inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::count_op(test, Opcode::Comparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let branch = get_branch_on_comparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_block_index(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::block_of(graph, BranchOp::condition(branch).base),
                &Graph::block_of(graph, Graph::index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_not_in_predecessor_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"KeepComparisonNotInPredecessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrDuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest>::new_duplication_optimization_reducer_test_keep_comparison_not_in_predecessor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let c = TestInstance::get_parameter::<WordWithBits<32>>(asm, 2);
        let d = TestInstance::get_parameter::<WordWithBits<32>>(asm, 3);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::from_v(b),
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
                            ConditionWithHint::new(c, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(d, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            3,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(comparison, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            1,
                        )
                        .base,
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison that is not in the single predecessor of the block of the
        // branch, and whose inputs are only used by it, is left alone, so as not to
        // extend the live ranges of its inputs.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestVtable {
        destroy: DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure::call(this, asm)
    }
}

/// When one of its inputs has other uses, a comparison is re-emitted right
/// before the branch even if it is further away.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        let branch = get_branch_on_comparison(test);
        let graph = TestInstance::graph(test) as *const Graph;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<BlockIndex, BlockIndex>(
                &raw mut gtest_ar,
                c"graph.BlockOf(branch.condition())".as_ptr(),
                c"graph.BlockOf(graph.Index(branch))".as_ptr(),
                &Graph::block_of(graph, BranchOp::condition(branch).base),
                &Graph::block_of(graph, Graph::index(graph, &raw const (*branch).base.base.base)),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &1,
                &count_unused_comparisons(test),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_sink_comparison_with_shared_input_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SinkComparisonWithSharedInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrDuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest>::new_duplication_optimization_reducer_test_sink_comparison_with_shared_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let c = TestInstance::get_parameter::<WordWithBits<32>>(asm, 2);
        let d = TestInstance::get_parameter::<WordWithBits<32>>(asm, 3);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::from_v(b),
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
                            ConditionWithHint::new(c, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(d, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            3,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(comparison, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        a.base,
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }
}

impl DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // When one of its inputs has other uses, a comparison is re-emitted right
        // before the branch even if it is further away.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestVtable {
        destroy: DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure::call(this, asm)
    }
}

/// A comparison is not re-emitted into a loop header, even though it is in the
/// only predecessor of the loop header seen so far: it would be recomputed at
/// each iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::count_op(test, Opcode::Comparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_out_of_loop_header_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"KeepComparisonOutOfLoopHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                207,
            ),
            UniquePtrDuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest>::new_duplication_optimization_reducer_test_keep_comparison_out_of_loop_header_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let c = TestInstance::get_parameter::<WordWithBits<32>>(asm, 2);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::from_v(b),
        );
        rt::object!(
            LoopLabel_2<WordWithBits<32>>,
            loop_ = LoopLabel_2::<WordWithBits<32>>::construct::<TestInstance, AssemblerVariableReducer>(
                asm,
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
            &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(c),
        );
        let (mut run_loop_215, mut iteration) =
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
        while run_loop_215 {
            {
                let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterVariableReducer>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_end_if_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_bind_if(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, ConditionWithHint::new(comparison, BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            a.base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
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
                    ConstOrVWord32::from_v(iteration),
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
            run_loop_215 = false;
        }
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A comparison is not re-emitted into a loop header, even though it is in the
        // only predecessor of the loop header seen so far: it would be recomputed at
        // each iteration.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestVtable {
        destroy: DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure::call(this, asm)
    }
}

/// Only the first use of a comparison in the output graph is considered: here,
/// it is a branch in the same block, so the comparison is not re-emitted for
/// the second branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest {
    pub base: DuplicationOptimizationReducerTest,
}

impl DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of_array::<RegisterRepresentation, 4>(PARAMETER_REPS.p()),
                &DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_duplication_optimization_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"test.CountOp(Opcode::kComparison)".as_ptr(),
                &1,
                &TestInstance::count_op(test, Opcode::Comparison),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountUnusedComparisons(test)".as_ptr(),
                &0,
                &count_unused_comparisons(test),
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
                        c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc"
                            .as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_with_earlier_use_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DuplicationOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"KeepComparisonWithEarlierUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_duplication_optimization_reducer_test(),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".as_ptr(),
                231,
            ),
            UniquePtrDuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest>>(TestFactoryImplVtable::<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest>::new_duplication_optimization_reducer_test_keep_comparison_with_earlier_use_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(asm, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(asm, 1);
        let comparison = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_equal(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::from_v(b),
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
                            ConditionWithHint::new(comparison, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            2,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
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
                            ConditionWithHint::new(comparison, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            1,
                        )
                        .base,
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                        &raw mut (*TestInstance::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                            0,
                        )
                        .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::control_flow_helper_finish_if_block_variable_reducer(&raw mut (*TestInstance::call(asm)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DuplicationOptimizationReducerTest::construct(this as *mut DuplicationOptimizationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Only the first use of a comparison in the output graph is considered: here,
        // it is a branch in the same block, so the comparison is not re-emitted for
        // the second branch.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DuplicationOptimizationReducerTest::destroy(this as *mut DuplicationOptimizationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestVtable {
    pub destroy: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest),
    pub delete: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest),
    pub set_up: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest),
    pub tear_down: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest),
    pub test_body: unsafe fn(*mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest),
    pub setup: unsafe fn(
        *mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_VTABLE: rt::Const<(
    rt::VTable<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestVtable {
        destroy: DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest::destroy,
        delete: |p0| unsafe {
            DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure::call(this, asm)
    }
}
