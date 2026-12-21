// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV};
use crate::src::base::logging::{check_not_null, check_null};
use crate::src::base::template_meta_programming::list::List1_3;
use crate::src::base::vector::vector_of_3;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDuplicationOptimizationReducer, AssemblerOpInterfaceVariableReducer,
    ConditionWithHint, ControlFlowHelperIfStateVariableReducer, EmitProjectionReducer, LoopLabelWord32,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ComparisonOpKind, Opcode, OperationT, ParameterOp, SelectOp,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDuplicationOptimizationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_block_index;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_duplication_optimization_reducer_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne_2, assert_true, expect_eq,
    expect_eq_2,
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
pub struct DuplicationOptimizationReducerTest {
    pub base: ReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTest, base: ReducerTest);

impl DuplicationOptimizationReducerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestVtable {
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

/// Returns the branch on the comparison (the other branch is on a parameter).
pub unsafe fn get_branch_on_comparison(test: Ptr<TestInstance>) -> Ptr<BranchOp> {
    let mut result: Ptr<BranchOp> = Ptr::null();
    let range = test.graph().all_operations_mut();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let op = begin.deref();
            let branch = op.try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
            if branch.is_null()
                || test.graph().get_mut(branch.condition().base).is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>()
            {
                break 'next;
            }
            check_null!(result, c"(result) == nullptr");
            result = branch;
        }
        begin.inc();
    }
    check_not_null!(result, c"(result) != nullptr");
    result
}

/// The number of comparisons that are not used (and thus not emitted by the
/// InstructionSelector).
pub unsafe fn count_unused_comparisons(test: Ptr<TestInstance>) -> usize {
    let mut count: usize = 0;
    let range = test.graph().all_operations_mut();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let op = begin.deref();
        if op.is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>() && op.saturated_use_count.is(0) {
            count = count.wrapping_add(1);
        }
        begin.inc();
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

rt::derives!(DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        let branch = get_branch_on_comparison(test);
        let graph = test.graph();
        let condition =
            graph.get(branch.condition().base).try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
        assert_ne_2!(
            condition.p(),
            Ptr::to(&mut Ptr::null()),
            ComparisonOp,
            c"condition",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            77
        );
        expect_eq!(
            Ptr::to(&mut ComparisonOpKind::Equal),
            condition.kind.p(),
            ComparisonOpKind,
            ComparisonOpKind,
            c"ComparisonOp::Kind::kEqual",
            c"condition->kind",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            78
        );
        expect_eq!(
            Ptr::to(&mut graph.block_of(branch.condition().base)),
            Ptr::to(&mut graph.block_of(graph.index(branch.base.base.base.p()))),
            BlockIndex,
            BlockIndex,
            c"graph.BlockOf(branch.condition())",
            c"graph.BlockOf(graph.Index(branch))",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            80
        );
        // The original comparison is still in the graph, but unused.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut test.count_op(Opcode::Comparison)),
            u32,
            usize,
            c"2u",
            c"test.CountOp(Opcode::kComparison)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            82
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_unused_comparisons(test)),
            u32,
            usize,
            c"1u",
            c"CountUnusedComparisons(test)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            83
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SinkComparisonIntoBranchBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 53)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 53), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 53), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest>::new_duplication_optimization_reducer_test_sink_comparison_into_branch_block_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let c = asm.get_parameter::<Word32>(2);
        let comparison = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b));
        // An unrelated branch, so that the branch on {comparison} is in
        // another block.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(c, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(2)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_if(ConditionWithHint::new(comparison, BranchHint::None), state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(1)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_else(state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(0)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_end_if(state.p());
    }
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_BRANCH_BLOCK_TEST_VTABLE));
        // A comparison whose only use is a branch in a later block is re-emitted right
        // before that branch, so that the InstructionSelector can combine them.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestVtable {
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

/// Same for a select.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest {
    pub base: DuplicationOptimizationReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        let graph = test.graph();
        let mut select: Ptr<SelectOp> = Ptr::null();
        let range = graph.all_operations();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref_const();
            let s = op.try_cast::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>();
            if !s.is_null() {
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<SelectOp>(c"select".p(), c"nullptr".p(), select.p(), Ptr::to(&mut Ptr::null())));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            rt::object!(t_2 = AssertHelper::construct(TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 105, gtest_ar.failure_message()));
                            t_2.assign(t);
                        }
                        return;
                    }
                }
                select = s;
            }
            begin.inc();
        }
        assert_ne_2!(
            select.p(),
            Ptr::to(&mut Ptr::null()),
            SelectOp,
            c"select",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            109
        );
        assert_true!(
            graph.get(select.cond().base).is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(),
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            c"graph.Get(select->cond()).Is<ComparisonOp>()",
            110
        );
        expect_eq!(
            Ptr::to(&mut graph.block_of(select.cond().base)),
            Ptr::to(&mut graph.block_of(graph.index(select.base.base.base.p()))),
            BlockIndex,
            BlockIndex,
            c"graph.BlockOf(select->cond())",
            c"graph.BlockOf(graph.Index(*select))",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            111
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_unused_comparisons(test)),
            u32,
            usize,
            c"1u",
            c"CountUnusedComparisons(test)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            112
        );
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_sink_comparison_into_select_block_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SinkComparisonIntoSelectBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 87), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest>::new_duplication_optimization_reducer_test_sink_comparison_into_select_block_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let c = asm.get_parameter::<Word32>(2);
        let comparison = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(c, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(2)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .word32_select_2(ConstOrV::from_v(comparison), ConstOrV::from_v(a), ConstOrV::from_v(b))
                .base,
        );
    }
}

impl DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_INTO_SELECT_BLOCK_TEST_VTABLE));
        // Same for a select.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestVtable {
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

/// A comparison that is already in the block of the branch using it is left
/// alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest {
    pub base: DuplicationOptimizationReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut test.count_op(Opcode::Comparison)),
            u32,
            usize,
            c"1u",
            c"test.CountOp(Opcode::kComparison)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            134
        );
        let branch = get_branch_on_comparison(test);
        let graph = test.graph();
        expect_eq_2!(
            Ptr::to(&mut graph.block_of(branch.condition().base)),
            Ptr::to(&mut graph.block_of(graph.index(branch.base.base.base.p()))),
            BlockIndex,
            BlockIndex,
            c"graph.BlockOf(branch.condition())",
            c"graph.BlockOf(graph.Index(branch))",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            138
        );
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_in_branch_block_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeepComparisonInBranchBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 117), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest>::new_duplication_optimization_reducer_test_keep_comparison_in_branch_block_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let c = asm.get_parameter::<Word32>(2);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(c, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(2)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).control_flow_helper_bind_if(
            ConditionWithHint::new(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_equal(<ConstOrV<Word32, u32>>::from_v(a), <ConstOrV<Word32, u32>>::from_v(b)),
                BranchHint::None,
            ),
            state.p(),
        ) {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(1)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_else(state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(0)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_end_if(state.p());
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_IN_BRANCH_BLOCK_TEST_VTABLE));
        // A comparison that is already in the block of the branch using it is left
        // alone.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestVtable {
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

/// A comparison that is not in the single predecessor of the block of the
/// branch, and whose inputs are only used by it, is left alone, so as not to
/// extend the live ranges of its inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest {
    pub base: DuplicationOptimizationReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut test.count_op(Opcode::Comparison)),
            u32,
            usize,
            c"1u",
            c"test.CountOp(Opcode::kComparison)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            166
        );
        let branch = get_branch_on_comparison(test);
        let graph = test.graph();
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_block_index(c"graph.BlockOf(branch.condition())".p(), c"graph.BlockOf(graph.Index(branch))".p(), Ptr::to(&mut graph.block_of(branch.condition().base)), Ptr::to(&mut graph.block_of(graph.index(branch.base.base.base.p())))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(),
                    170,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_not_in_predecessor_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeepComparisonNotInPredecessor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 144)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 144), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 144), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest>::new_duplication_optimization_reducer_test_keep_comparison_not_in_predecessor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let c = asm.get_parameter::<Word32>(2);
        let d = asm.get_parameter::<Word32>(3);
        let comparison = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(c, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(2)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(d, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(3)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_if(ConditionWithHint::new(comparison, BranchHint::None), state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(1)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_else(state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(0)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_end_if(state.p());
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_NOT_IN_PREDECESSOR_TEST_VTABLE));
        // A comparison that is not in the single predecessor of the block of the
        // branch, and whose inputs are only used by it, is left alone, so as not to
        // extend the live ranges of its inputs.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestVtable {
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

/// When one of its inputs has other uses, a comparison is re-emitted right
/// before the branch even if it is further away.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest {
    pub base: DuplicationOptimizationReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        let branch = get_branch_on_comparison(test);
        let graph = test.graph();
        expect_eq!(
            Ptr::to(&mut graph.block_of(branch.condition().base)),
            Ptr::to(&mut graph.block_of(graph.index(branch.base.base.base.p()))),
            BlockIndex,
            BlockIndex,
            c"graph.BlockOf(branch.condition())",
            c"graph.BlockOf(graph.Index(branch))",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            200
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_unused_comparisons(test)),
            u32,
            usize,
            c"1u",
            c"CountUnusedComparisons(test)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            201
        );
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_sink_comparison_with_shared_input_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SinkComparisonWithSharedInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 175), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest>::new_duplication_optimization_reducer_test_sink_comparison_with_shared_input_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let c = asm.get_parameter::<Word32>(2);
        let d = asm.get_parameter::<Word32>(3);
        let comparison = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(c, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(2)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(d, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(3)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_if(ConditionWithHint::new(comparison, BranchHint::None), state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(a.base);
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_else(state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(0)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_end_if(state.p());
    }
}

impl DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_SINK_COMPARISON_WITH_SHARED_INPUT_TEST_VTABLE));
        // When one of its inputs has other uses, a comparison is re-emitted right
        // before the branch even if it is further away.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestVtable {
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

/// A comparison is not re-emitted into a loop header, even though it is in the
/// only predecessor of the loop header seen so far: it would be recomputed at
/// each iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest {
    pub base: DuplicationOptimizationReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut test.count_op(Opcode::Comparison)),
            u32,
            usize,
            c"1u",
            c"test.CountOp(Opcode::kComparison)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            225
        );
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_out_of_loop_header_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeepComparisonOutOfLoopHeader".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 207), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest>::new_duplication_optimization_reducer_test_keep_comparison_out_of_loop_header_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let c = asm.get_parameter::<Word32>(2);
        let comparison = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b));
        rt::object!(loop_ = LoopLabelWord32::construct_word32(asm, SourceLocation::current_if_debug()));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleConstOrV<ConstOrV<Word32, u32>>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, List1_3>(loop_, Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(c)));
        let (run_loop_215, iteration) = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_loop::<_, _, _, TupleBoolV<V<Word32>>>(loop_, SourceLocation::current_if_debug())
            .parts();
        if run_loop_215 {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_bind_if(ConditionWithHint::new(comparison, BranchHint::None), state.p())
                {
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(a.base);
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_end_if(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleConstOrV<ConstOrV<Word32, u32>>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, List1_3>(loop_, Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new(rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_add(<ConstOrV<Word32, u32>>::from_v(iteration), <ConstOrV<Word32, u32>>::new(1)))));
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_loop(loop_);
        }
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_OUT_OF_LOOP_HEADER_TEST_VTABLE));
        // A comparison is not re-emitted into a loop header, even though it is in the
        // only predecessor of the loop header seen so far: it would be recomputed at
        // each iteration.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestVtable {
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

/// Only the first use of a comparison in the output graph is considered: here,
/// it is a branch in the same block, so the comparison is not re-emitted for
/// the second branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest {
    pub base: DuplicationOptimizationReducerTest,
}

rt::derives!(DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest, base: DuplicationOptimizationReducerTest);

impl DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure>(vector_of_3::<array<RegisterRepresentation, 4>, _>(PARAMETER_REPS.p()), Ptr::to(&mut DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerDuplicationOptimizationReducer, DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>>();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut test.count_op(Opcode::Comparison)),
            u32,
            usize,
            c"1u",
            c"test.CountOp(Opcode::kComparison)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            248
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_unused_comparisons(test)),
            u32,
            usize,
            c"0u",
            c"CountUnusedComparisons(test)",
            c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc",
            249
        );
    }
}

pub static DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_duplication_optimization_reducer_test_keep_comparison_with_earlier_use_test_test_info() {
    *DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DuplicationOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeepComparisonWithEarlierUse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 231)).0), get_type_id_duplication_optimization_reducer_test(), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 231), SuiteApiResolver::<DuplicationOptimizationReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/duplication-optimization-reducer-unittest.cc".p(), 231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest>(TestFactoryImpl::<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest>::new_duplication_optimization_reducer_test_keep_comparison_with_earlier_use_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure {
    pub _empty: u8,
}

impl DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = asm.get_parameter::<Word32>(0);
        let b = asm.get_parameter::<Word32>(1);
        let comparison = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(comparison, BranchHint::None), state.p())
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(2)
                        .base,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_if(ConditionWithHint::new(comparison, BranchHint::None), state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(1)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_bind_else(state.p())
        {
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_constant_i32(0)
                    .base,
            );
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .control_flow_helper_end_if(state.p());
    }
}

impl DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DUPLICATION_OPTIMIZATION_REDUCER_TEST_KEEP_COMPARISON_WITH_EARLIER_USE_TEST_VTABLE));
        // Only the first use of a comparison in the output graph is considered: here,
        // it is a branch in the same block, so the comparison is not re-emitted for
        // the second branch.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DuplicationOptimizationReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestVtable {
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
