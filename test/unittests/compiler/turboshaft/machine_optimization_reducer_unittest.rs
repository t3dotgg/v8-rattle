// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMachineOptimizationReducerTestBitFieldOfSmiTest,
    UniquePtrMachineOptimizationReducerTestDropRedundantShiftAmountMaskTest,
    UniquePtrMachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest,
    UniquePtrMachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest,
    UniquePtrMachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest,
    UniquePtrMachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test,
    UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrChainTest,
    UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest,
    UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorChainTest,
    UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest,
    UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest,
    UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest,
    UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanTest, allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetOpIndexAllocator;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{vector_of, vector_of_initializer_list};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, AssemblerOpInterfaceVariableReducer,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, Float64, OpIndex, V, Word, Word32, Word64};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOpKind, ConstantOp, ConstantOpKind, MakeTupleOp, OPERATION_T_OPCODE,
    OP_MASK_T_MASK_281470681743615, OpMaskT, Opcode, OperationT, OverflowCheckedBinopOpKind, ParameterOp, ProjectionOp,
    ReturnOp, ShiftOp, ShiftOpKind, SupportedOperations, Word64Add3Op, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_2, INLINE_SIZE_3};
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineOptimizationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_reducer_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_ne_2, expect_eq, expect_eq_2, expect_eq_3,
    expect_false_2, expect_ge_4, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest, base: ReducerTest);

impl MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest {
    pub unsafe fn test_body(&self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init::<{ INLINE_SIZE_3 }>(initializer_list::of(&[rep32, rep32, rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 3>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let mut found_ror = false;
        let range = test.graph().all_operation_indices();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let shift = test.graph().get_mut(index).try_cast_mut::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
            if !shift.is_null() {
                if matches!(shift.kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                    break;
                }
            }
            begin.inc();
        }
        expect_true_2!(
            found_ror,
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"found_ror",
            53
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceToWord32RorWithXorChain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 16)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 16), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 16), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorChainTest>(TestFactoryImpl::<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_chain_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let other1 = t.get_parameter::<Word32>(1);
        let other2 = t.get_parameter::<Word32>(2);
        let shl = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(7),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(25),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let xor1 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            shl,
            V::from_v_word32_word_with_bits(other1),
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor2 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            xor1,
            V::from_v_word32_word_with_bits(other2),
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor3 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            xor2,
            shr,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        t.capture_v(xor3, Ptr::to(&mut rt::scoped(string::with_value(c"xor3".p(), rt::zeroed!(allocator<i8>))).0));
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(xor3.base);
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestVtable {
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
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest, base: ReducerTest);

impl MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest {
    pub unsafe fn test_body(&self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init::<{ INLINE_SIZE_3 }>(initializer_list::of(&[rep32, rep32, rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 3>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let mut found_ror = false;
        let range = test.graph().all_operation_indices();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let shift = test.graph().get_mut(index).try_cast_mut::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
            if !shift.is_null() {
                if matches!(shift.kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                    break;
                }
            }
            begin.inc();
        }
        expect_true_2!(
            found_ror,
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"found_ror",
            93
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_chain_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceToWord32RorWithOrChain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 56)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 56), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 56), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrChainTest>(TestFactoryImpl::<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_chain_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let other1 = t.get_parameter::<Word32>(1);
        let other2 = t.get_parameter::<Word32>(2);
        let shl = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(7),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(25),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let or1 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            shl,
            V::from_v_word32_word_with_bits(other1),
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        let or2 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            or1,
            V::from_v_word32_word_with_bits(other2),
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        let or3 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            or2,
            shr,
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        t.capture_v(or3, Ptr::to(&mut rt::scoped(string::with_value(c"or3".p(), rt::zeroed!(allocator<i8>))).0));
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(or3.base);
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestVtable {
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
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest, base: ReducerTest);

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest {
    pub unsafe fn test_body(&self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init::<{ INLINE_SIZE_3 }>(initializer_list::of(&[rep32, rep32, rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 3>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let mut found_ror = false;
        let range = test.graph().all_operation_indices();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let shift = test.graph().get_mut(index).try_cast_mut::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
            if !shift.is_null() {
                if matches!(shift.kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                    break;
                }
            }
            begin.inc();
        }
        expect_true_2!(
            found_ror,
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"found_ror",
            136
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceToWord32RorWithXorTree".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 96), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest>(TestFactoryImpl::<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let other1 = t.get_parameter::<Word32>(1);
        let other2 = t.get_parameter::<Word32>(2);
        let shl = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(7),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(25),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let xor_left = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            shl,
            V::from_v_word32_word_with_bits(other1),
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor_right = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            V::from_v_word32_word_with_bits(other2),
            shr,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor_root = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            xor_left,
            xor_right,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        t.capture_v(
            xor_root,
            Ptr::to(&mut rt::scoped(string::with_value(c"xor_root".p(), rt::zeroed!(allocator<i8>))).0),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(xor_root.base);
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestVtable {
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
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest, base: ReducerTest);

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest {
    pub unsafe fn test_body(&self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 9>, reps = <SmallVector<RegisterRepresentation, 9>>::construct());
        for _ in 0..9i32 {
            reps.push_back(rep32);
        }
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 9>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let mut found_ror = false;
        let mut reachable_xors: i32 = 0;
        rt::object!(SmallVector<OpIndex, 32>, worklist = <SmallVector<OpIndex, 32>>::construct());
        let range = test.graph().all_operation_indices();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            if test.graph().get_mut(index).is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>() {
                worklist.push_back(*(*test.graph().get_mut(index)).cast_mut::<ReturnOp>().return_values().index(0));
            }
            begin.inc();
        }
        rt::scoped!(UnorderedSetOpIndexAllocator, visited = UnorderedSetOpIndexAllocator::new());
        while !worklist.empty() {
            let index = *worklist.back_mut();
            worklist.pop_back(1);
            if !visited.insert_copy(index.p()).second {
                continue;
            }
            let op = test.graph().get_mut(index);
            let shift = op.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
            if !shift.is_null() {
                if matches!(shift.kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                }
            } else {
                let binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
                if !binop.is_null() {
                    if matches!(binop.kind, WordBinopOpKind::BitwiseXor) {
                        reachable_xors = reachable_xors.wrapping_add(1);
                    }
                }
            }
            let range_2 = op.inputs();
            for input in rt::values(range_2.begin(), range_2.end()) {
                worklist.push_back(input);
            }
        }
        expect_true!(
            found_ror,
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"found_ror",
            196
        );
        expect_ge_4!(
            reachable_xors.p(),
            Ptr::to(&mut 8),
            c"reachable_xors",
            c"8",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            197
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_more_than8_operands_test_test_info()
 {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceToWord32RorWithXorTreeMoreThan8Operands".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 140)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 140), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 140), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest>(TestFactoryImpl::<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_more_than8_operands_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let shl = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(7),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(25),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let mut curr = shl;
        for i in 0..8i32 {
            curr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
                curr,
                V::from_v_word32_word_with_bits(t.get_parameter::<Word32>(i + 1)),
                WordBinopOpKind::BitwiseXor,
                WordRepresentation::word32(),
            );
        }
        curr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            curr,
            shr,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(curr.base);
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_VTABLE:
    rt::Const<(rt::VTable<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestVtable {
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
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest, base: ReducerTest);

impl MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest {
    pub unsafe fn test_body(&self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 9>, reps = <SmallVector<RegisterRepresentation, 9>>::construct());
        for _ in 0..9i32 {
            reps.push_back(rep32);
        }
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 9>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let mut found_ror = false;
        let mut reachable_ors: i32 = 0;
        rt::object!(SmallVector<OpIndex, 32>, worklist = <SmallVector<OpIndex, 32>>::construct());
        let range = test.graph().all_operation_indices();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            if test.graph().get_mut(index).is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>() {
                worklist.push_back(*(*test.graph().get_mut(index)).cast_mut::<ReturnOp>().return_values().index(0));
            }
            begin.inc();
        }
        rt::scoped!(UnorderedSetOpIndexAllocator, visited = UnorderedSetOpIndexAllocator::new());
        while !worklist.empty() {
            let index = *worklist.back_mut();
            worklist.pop_back(1);
            if !visited.insert_copy(index.p()).second {
                continue;
            }
            let op = test.graph().get_mut(index);
            let shift = op.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
            if !shift.is_null() {
                if matches!(shift.kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                }
            } else {
                let binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
                if !binop.is_null() {
                    if matches!(binop.kind, WordBinopOpKind::BitwiseOr) {
                        reachable_ors = reachable_ors.wrapping_add(1);
                    }
                }
            }
            let range_2 = op.inputs();
            for input in rt::values(range_2.begin(), range_2.end()) {
                worklist.push_back(input);
            }
        }
        expect_true!(
            found_ror,
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"found_ror",
            257
        );
        expect_ge_4!(
            reachable_ors.p(),
            Ptr::to(&mut 8),
            c"reachable_ors",
            c"8",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            258
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_tree_more_than8_operands_test_test_info()
 {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceToWord32RorWithOrTreeMoreThan8Operands".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 201), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest>(TestFactoryImpl::<MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_tree_more_than8_operands_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let shl = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(7),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
            V::from_v_word32_word_with_bits(value),
            ConstOrV::from_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(25),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let mut curr = shl;
        for i in 0..8i32 {
            curr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
                curr,
                V::from_v_word32_word_with_bits(t.get_parameter::<Word32>(i + 1)),
                WordBinopOpKind::BitwiseOr,
                WordRepresentation::word32(),
            );
        }
        curr = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
            curr,
            shr,
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(curr.base);
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_VTABLE:
    rt::Const<(rt::VTable<MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestVtable {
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

/// SupportedOperations is initialized by the Assembler constructor. These tests
/// query it before building their graph, so initialize it explicitly.
pub unsafe fn word32_shift_is_safe() -> bool {
    SupportedOperations::initialize();
    SupportedOperations::word32_shift_is_safe()
}

/// A mask of the shift amount that the machine instruction applies anyway is
/// redundant and should be dropped, whether or not it is exactly 0x1f.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest, base: ReducerTest);

impl MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest {
    pub unsafe fn test_body(&self) {
        if !word32_shift_is_safe() {
            return;
        }
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 2>, reps = <SmallVector<RegisterRepresentation, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(initializer_list::of(&[rep32, rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
        let mut t = rt::room!([u32; 3]);
        *t.p().cast::<u32>().m() = 0x1f;
        *t.p().cast::<u32>().add(1).m() = 0x3f;
        *t.p().cast::<u32>().add(2).m() = 0xffffffff;
        let range = initializer_list::<u32>::of(t.p().raw());
        for mask in rt::values(range.begin(), range.end()) {
            rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 2>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure { mask })));
            test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >>();
            let shift = test.get_captured_as::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(Ptr::to(
                &mut rt::scoped(string::with_value(c"shift".p(), rt::zeroed!(allocator<i8>))).0,
            ));
            assert_ne_2!(
                shift.p(),
                Ptr::to(&mut Ptr::null()),
                ShiftOp,
                c"shift",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                293
            );
            expect_false_2!(test.graph().get_mut(shift.right().base).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869249>::VALUE }>(), c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc", c"test.graph() .Get(shift->right()) .template Is<Opmask::kWord32BitwiseAnd>()", 296);
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_drop_redundant_shift_amount_mask_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DropRedundantShiftAmountMask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 272)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 272), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 272), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestDropRedundantShiftAmountMaskTest>(TestFactoryImpl::<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest>::new_machine_optimization_reducer_test_drop_redundant_shift_amount_mask_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure {
    pub mask: u32,
}

impl MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let amount = t.get_parameter::<Word32>(1);
        let masked = V::<Word32>::cast(
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
                V::from_v_word32_word_with_bits(amount),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant(self.mask),
                ),
                WordBinopOpKind::BitwiseAnd,
                WordRepresentation::word32(),
            ),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            t.capture_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
                    V::from_v_word32_word_with_bits(value),
                    ConstOrV::from_v(masked),
                    ShiftOpKind::ShiftLeft,
                    WordRepresentation::word32(),
                ),
                Ptr::to(&mut rt::scoped(string::with_value(c"shift".p(), rt::zeroed!(allocator<i8>))).0),
            )
            .base,
        );
    }
}

impl MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_VTABLE));
        // A mask of the shift amount that the machine instruction applies anyway is
        // redundant and should be dropped, whether or not it is exactly 0x1f.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestVtable {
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

/// A mask that clears bits the machine would have honoured must be kept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest, base: ReducerTest);

impl MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest {
    pub unsafe fn test_body(&self) {
        if !word32_shift_is_safe() {
            return;
        }
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 2>, reps = <SmallVector<RegisterRepresentation, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(initializer_list::of(&[rep32, rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 2>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let shift = test.get_captured_as::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(Ptr::to(
            &mut rt::scoped(string::with_value(c"shift".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne_2!(
            shift.p(),
            Ptr::to(&mut Ptr::null()),
            ShiftOp,
            c"shift",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            321
        );
        expect_true_2!(test.graph().get_mut(shift.right().base).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869249>::VALUE }>(), c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc", c"test.graph() .Get(shift->right()) .template Is<Opmask::kWord32BitwiseAnd>()", 324);
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_keep_narrowing_shift_amount_mask_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeepNarrowingShiftAmountMask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 301)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 301), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest>(TestFactoryImpl::<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest>::new_machine_optimization_reducer_test_keep_narrowing_shift_amount_mask_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let value = t.get_parameter::<Word32>(0);
        let amount = t.get_parameter::<Word32>(1);
        let masked = V::<Word32>::cast(
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_binop(
                V::from_v_word32_word_with_bits(amount),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(0x0f),
                ),
                WordBinopOpKind::BitwiseAnd,
                WordRepresentation::word32(),
            ),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            t.capture_v(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).shift(
                    V::from_v_word32_word_with_bits(value),
                    ConstOrV::from_v(masked),
                    ShiftOpKind::ShiftLeft,
                    WordRepresentation::word32(),
                ),
                Ptr::to(&mut rt::scoped(string::with_value(c"shift".p(), rt::zeroed!(allocator<i8>))).0),
            )
            .base,
        );
    }
}

impl MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_VTABLE));
        // A mask that clears bits the machine would have honoured must be kept.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestVtable {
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
pub struct MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest, base: ReducerTest);

impl MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest {
    pub unsafe fn test_body(&self) {
        let mut tuple = OpIndex::new();
        let mut proj0 = OpIndex::new();
        let mut proj1 = OpIndex::new();
        let mut consumer = OpIndex::new();
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 2>, reps = <SmallVector<RegisterRepresentation, 2>>::construct_with_init::<{ INLINE_SIZE_2 }>(initializer_list::of(&[rep32, rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 2>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure { tuple: tuple.p(), rep32: rep32.p(), proj0: proj0.p(), proj1: proj1.p(), consumer: consumer.p() })));
        let graph = test.graph();
        let tuple_op = graph.get(tuple);
        expect_true!(
            tuple_op.is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"tuple_op.Is<MakeTupleOp>()",
            381
        );
        expect_true!(
            tuple_op.saturated_use_count.is(0),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"tuple_op.saturated_use_count.Is(0)",
            382
        );
        let proj0_op = graph.get(proj0);
        let proj1_op = graph.get(proj1);
        expect_true!(
            proj0_op.is::<{ OperationT::<ProjectionOp>::OPCODE as u8 }>(),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"proj0_op.Is<ProjectionOp>()",
            386
        );
        expect_true!(
            proj1_op.is::<{ OperationT::<ProjectionOp>::OPCODE as u8 }>(),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"proj1_op.Is<ProjectionOp>()",
            387
        );
        expect_true!(
            proj0_op.saturated_use_count.is(1),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"proj0_op.saturated_use_count.Is(1)",
            388
        );
        expect_true!(
            proj1_op.saturated_use_count.is(0),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"proj1_op.saturated_use_count.Is(0)",
            389
        );
        expect_true!(
            graph.get(consumer).is_only_user_of(proj0_op, graph),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"graph.Get(consumer).IsOnlyUserOf(proj0_op, graph)",
            390
        );
        // Verify UseMap ignores MakeTupleOp: unused projection has no uses, and used
        // projection has only consumer (not MakeTupleOp).
        rt::local!(use_map = UseMap::construct(graph, test.zone()));
        expect_true!(
            use_map.uses(proj1).empty(),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"use_map.uses(proj1).empty()",
            395
        );
        let proj0_uses = use_map.uses(proj0);
        assert_eq!(
            Ptr::to(&mut proj0_uses.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"proj0_uses.size()",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            397
        );
        expect_eq_2!(
            proj0_uses.index(0),
            consumer.p(),
            OpIndex,
            OpIndex,
            c"proj0_uses[0]",
            c"consumer",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            398
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_make_tuple_op_excluded_from_use_count_and_use_map_test_test_info()
{
    *MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MakeTupleOpExcludedFromUseCountAndUseMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 328)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 328), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 328), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest>(TestFactoryImpl::<MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest>::new_machine_optimization_reducer_test_make_tuple_op_excluded_from_use_count_and_use_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure {
    pub tuple: Ptr<OpIndex>,
    pub rep32: Ptr<RegisterRepresentation>,
    pub proj0: Ptr<OpIndex>,
    pub proj1: Ptr<OpIndex>,
    /// Adding the actual consumer leaves saturated_use_count at 1.
    pub consumer: Ptr<OpIndex>,
}

impl MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let a = t.get_parameter::<Word32>(0);
        let b = t.get_parameter::<Word32>(1);
        let binop = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .overflow_checked_binop(
                V::from_v_word32_word_with_bits(a),
                V::from_v_word32_word_with_bits(b),
                OverflowCheckedBinopOpKind::SignedAdd,
                WordRepresentation::word32(),
            );
        *self.tuple.m() = binop.base;
        let p0 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .projection_tuple::<0, _, _, Word>(binop, *self.rep32);
        let p1 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .projection_tuple::<1, _, _, Word32>(binop, *self.rep32);
        *self.proj0.m() = p0.base;
        *self.proj1.m() = p1.base;
        // MakeTupleOp itself must have 0 uses.
        expect_true!(
            t.graph().get_mut(*self.tuple).saturated_use_count.is(0),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(tuple).saturated_use_count.Is(0)",
            350
        );
        // Both projections should initially have 0 uses despite being bundled in
        // MakeTupleOp.
        expect_true!(
            t.graph().get_mut(*self.proj0).saturated_use_count.is(0),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(proj0).saturated_use_count.Is(0)",
            353
        );
        expect_true!(
            t.graph().get_mut(*self.proj1).saturated_use_count.is(0),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(proj1).saturated_use_count.Is(0)",
            354
        );
        // Adding a temporary consumer increments proj0's saturated_use_count to 1.
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(V::<Word32>::cast_op_index(*self.proj0)), ConstOrV::from_v(a));
        expect_true!(
            t.graph().get_mut(*self.proj0).saturated_use_count.is(1),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(proj0).saturated_use_count.Is(1)",
            358
        );
        // Removing the consumer decrements proj0's saturated_use_count back to 0.
        t.graph().remove_last();
        expect_true!(
            t.graph().get_mut(*self.proj0).saturated_use_count.is(0),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(proj0).saturated_use_count.Is(0)",
            362
        );
        // Adding the actual consumer leaves saturated_use_count at 1.
        *self.consumer.m() = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(V::<Word32>::cast_op_index(*self.proj0)), ConstOrV::from_v(a))
            .base;
        expect_true!(
            t.graph().get_mut(*self.proj0).saturated_use_count.is(1),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(proj0).saturated_use_count.Is(1)",
            366
        );
        expect_true!(
            t.graph().get_mut(*self.consumer).is_only_user_of(t.graph().get_mut(*self.proj0), t.graph()),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(consumer).IsOnlyUserOf(t.graph().Get(proj0), t.graph())",
            368
        );
        // Adding and removing a MakeTupleOp leaves proj0's saturated_use_count
        // unchanged at 1.
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .make_tuple_op_index(*self.proj0, *self.proj1);
        t.graph().remove_last();
        expect_true!(
            t.graph().get_mut(*self.proj0).saturated_use_count.is(1),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"t.graph().Get(proj0).saturated_use_count.Is(1)",
            374
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(*self.consumer);
    }
}

impl MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_VTABLE: rt::Const<
    (rt::VTable<MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestVtable {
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
pub struct MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test, base: ReducerTest);

impl MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test {
    pub unsafe fn test_body(&self) {
        let rep64 = RegisterRepresentation::word64();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init::<{ INLINE_SIZE_3 }>(initializer_list::of(&[rep64, rep64, rep64]), rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 3>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let mut found_add3 = false;
        let range = test.graph().all_operation_indices();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            if test.graph().get_mut(index).is::<{ OperationT::<Word64Add3Op>::OPCODE as u8 }>() {
                found_add3 = true;
                break;
            }
            begin.inc();
        }
        expect_true_2!(
            found_add3,
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"found_add3",
            431
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_nested_word64_add128_to_word64_add3_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceNestedWord64Add128ToWord64Add3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 404), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test>(TestFactoryImpl::<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test>::new_machine_optimization_reducer_test_reduce_nested_word64_add128_to_word64_add3_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let a = t.get_parameter::<Word64>(0);
        let b = t.get_parameter::<Word64>(1);
        let c = t.get_parameter::<Word64>(2);
        let zero = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).word64_constant(0);
        let add1 =
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).add128(a, zero, b, zero);
        let add1_low =
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).projection::<0, _, 64>(add1);
        let add1_high =
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).projection::<1, _, 64>(add1);
        let add2 = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .add128(add1_low, add1_high, c, zero);
        let sum =
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).projection::<0, _, 64>(add2);
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(sum.base);
    }
}

impl MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestVtable {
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
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest, base: ReducerTest);

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        {
            // Word32
            let rep32 = RegisterRepresentation::word32();
            rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init::<{ INLINE_SIZE_1 }>(initializer_list::of(&[rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
            let mut t = rt::room!([ComparisonOpKind; 2]);
            *t.p().cast::<ComparisonOpKind>().m() = ComparisonOpKind::SignedLessThanOrEqual;
            *t.p().cast::<ComparisonOpKind>().add(1).m() = ComparisonOpKind::UnsignedLessThanOrEqual;
            let range = initializer_list::<ComparisonOpKind>::of(t.p().raw());
            for kind in rt::values(range.begin(), range.end()) {
                rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 1>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure { kind })));
                test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                >>();
                let ret_ = test
                    .graph()
                    .get_mut(test.graph().last_operation())
                    .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
                assert_ne_2!(
                    ret_.p(),
                    Ptr::to(&mut Ptr::null()),
                    ReturnOp,
                    c"ret",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    455
                );
                assert_eq!(
                    Ptr::to(&mut ret_.return_values().size()),
                    Ptr::to(&mut 1),
                    usize,
                    u32,
                    c"ret->return_values().size()",
                    c"1u",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    456
                );
                let constant = test
                    .graph()
                    .get_mut(*ret_.return_values().index(0))
                    .try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                assert_ne_2!(
                    constant.p(),
                    Ptr::to(&mut Ptr::null()),
                    ConstantOp,
                    c"constant",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    461
                );
                expect_eq!(
                    constant.kind.p(),
                    Ptr::to(&mut ConstantOpKind::Word32),
                    ConstantOpKind,
                    ConstantOpKind,
                    c"constant->kind",
                    c"ConstantOp::Kind::kWord32",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    462
                );
                expect_eq_3!(
                    Ptr::to(&mut constant.word32()),
                    Ptr::to(&mut 1),
                    c"constant->word32()",
                    c"1u",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    463
                );
                expect_eq_2!(
                    Ptr::to(&mut test.count_op(Opcode::Comparison)),
                    Ptr::to(&mut 0),
                    usize,
                    u32,
                    c"test.CountOp(Opcode::kComparison)",
                    c"0u",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    464
                );
            }
        }
        // Word64
        let rep64 = RegisterRepresentation::word64();
        rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init::<{ INLINE_SIZE_1 }>(initializer_list::of(&[rep64]), rt::zeroed!(allocator<RegisterRepresentation>)));
        let mut t = rt::room!([ComparisonOpKind; 2]);
        *t.p().cast::<ComparisonOpKind>().m() = ComparisonOpKind::SignedLessThanOrEqual;
        *t.p().cast::<ComparisonOpKind>().add(1).m() = ComparisonOpKind::UnsignedLessThanOrEqual;
        let range = initializer_list::<ComparisonOpKind>::of(t.p().raw());
        for kind in rt::values(range.begin(), range.end()) {
            rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 1>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 { kind })));
            test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >>();
            let ret_ = test
                .graph()
                .get_mut(test.graph().last_operation())
                .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
            assert_ne_2!(
                ret_.p(),
                Ptr::to(&mut Ptr::null()),
                ReturnOp,
                c"ret",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                486
            );
            assert_eq!(
                Ptr::to(&mut ret_.return_values().size()),
                Ptr::to(&mut 1),
                usize,
                u32,
                c"ret->return_values().size()",
                c"1u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                487
            );
            let constant = test
                .graph()
                .get_mut(*ret_.return_values().index(0))
                .try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            assert_ne_2!(
                constant.p(),
                Ptr::to(&mut Ptr::null()),
                ConstantOp,
                c"constant",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                492
            );
            expect_eq!(
                constant.kind.p(),
                Ptr::to(&mut ConstantOpKind::Word32),
                ConstantOpKind,
                ConstantOpKind,
                c"constant->kind",
                c"ConstantOp::Kind::kWord32",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                493
            );
            expect_eq_3!(
                Ptr::to(&mut constant.word32()),
                Ptr::to(&mut 1),
                c"constant->word32()",
                c"1u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                494
            );
            expect_eq_2!(
                Ptr::to(&mut test.count_op(Opcode::Comparison)),
                Ptr::to(&mut 0),
                usize,
                u32,
                c"test.CountOp(Opcode::kComparison)",
                c"0u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                495
            );
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_self_comparison_less_than_or_equal_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelfComparisonLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 435)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 435), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 435), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest>(TestFactoryImpl::<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest>::new_machine_optimization_reducer_test_self_comparison_less_than_or_equal_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let x = t.get_parameter::<Word32>(0);
        let cmp = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).comparison(
            x.base,
            x.base,
            self.kind,
            RegisterRepresentation::word32(),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(cmp.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let x = t.get_parameter::<Word64>(0);
        let cmp = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).comparison(
            x.base,
            x.base,
            self.kind,
            RegisterRepresentation::word64(),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(cmp.base);
    }
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestVtable {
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
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestSelfComparisonLessThanTest, base: ReducerTest);

impl MachineOptimizationReducerTestSelfComparisonLessThanTest {
    pub unsafe fn test_body(&self) {
        {
            // Word32
            let rep32 = RegisterRepresentation::word32();
            rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init::<{ INLINE_SIZE_1 }>(initializer_list::of(&[rep32]), rt::zeroed!(allocator<RegisterRepresentation>)));
            let mut t = rt::room!([ComparisonOpKind; 2]);
            *t.p().cast::<ComparisonOpKind>().m() = ComparisonOpKind::SignedLessThan;
            *t.p().cast::<ComparisonOpKind>().add(1).m() = ComparisonOpKind::UnsignedLessThan;
            let range = initializer_list::<ComparisonOpKind>::of(t.p().raw());
            for kind in rt::values(range.begin(), range.end()) {
                rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 1>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure { kind })));
                test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                >>();
                let ret_ = test
                    .graph()
                    .get_mut(test.graph().last_operation())
                    .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
                assert_ne_2!(
                    ret_.p(),
                    Ptr::to(&mut Ptr::null()),
                    ReturnOp,
                    c"ret",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    519
                );
                assert_eq!(
                    Ptr::to(&mut ret_.return_values().size()),
                    Ptr::to(&mut 1),
                    usize,
                    u32,
                    c"ret->return_values().size()",
                    c"1u",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    520
                );
                let constant = test
                    .graph()
                    .get_mut(*ret_.return_values().index(0))
                    .try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                assert_ne_2!(
                    constant.p(),
                    Ptr::to(&mut Ptr::null()),
                    ConstantOp,
                    c"constant",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    525
                );
                expect_eq!(
                    constant.kind.p(),
                    Ptr::to(&mut ConstantOpKind::Word32),
                    ConstantOpKind,
                    ConstantOpKind,
                    c"constant->kind",
                    c"ConstantOp::Kind::kWord32",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    526
                );
                expect_eq_3!(
                    Ptr::to(&mut constant.word32()),
                    Ptr::to(&mut 0),
                    c"constant->word32()",
                    c"0u",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    527
                );
                expect_eq_2!(
                    Ptr::to(&mut test.count_op(Opcode::Comparison)),
                    Ptr::to(&mut 0),
                    usize,
                    u32,
                    c"test.CountOp(Opcode::kComparison)",
                    c"0u",
                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                    528
                );
            }
        }
        // Word64
        let rep64 = RegisterRepresentation::word64();
        rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init::<{ INLINE_SIZE_1 }>(initializer_list::of(&[rep64]), rt::zeroed!(allocator<RegisterRepresentation>)));
        let mut t = rt::room!([ComparisonOpKind; 2]);
        *t.p().cast::<ComparisonOpKind>().m() = ComparisonOpKind::SignedLessThan;
        *t.p().cast::<ComparisonOpKind>().add(1).m() = ComparisonOpKind::UnsignedLessThan;
        let range = initializer_list::<ComparisonOpKind>::of(t.p().raw());
        for kind in rt::values(range.begin(), range.end()) {
            rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 1>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 { kind })));
            test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >>();
            let ret_ = test
                .graph()
                .get_mut(test.graph().last_operation())
                .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
            assert_ne_2!(
                ret_.p(),
                Ptr::to(&mut Ptr::null()),
                ReturnOp,
                c"ret",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                549
            );
            assert_eq!(
                Ptr::to(&mut ret_.return_values().size()),
                Ptr::to(&mut 1),
                usize,
                u32,
                c"ret->return_values().size()",
                c"1u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                550
            );
            let constant = test
                .graph()
                .get_mut(*ret_.return_values().index(0))
                .try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            assert_ne_2!(
                constant.p(),
                Ptr::to(&mut Ptr::null()),
                ConstantOp,
                c"constant",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                555
            );
            expect_eq!(
                constant.kind.p(),
                Ptr::to(&mut ConstantOpKind::Word32),
                ConstantOpKind,
                ConstantOpKind,
                c"constant->kind",
                c"ConstantOp::Kind::kWord32",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                556
            );
            expect_eq_3!(
                Ptr::to(&mut constant.word32()),
                Ptr::to(&mut 0),
                c"constant->word32()",
                c"0u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                557
            );
            expect_eq_2!(
                Ptr::to(&mut test.count_op(Opcode::Comparison)),
                Ptr::to(&mut 0),
                usize,
                u32,
                c"test.CountOp(Opcode::kComparison)",
                c"0u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                558
            );
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_self_comparison_less_than_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelfComparisonLessThan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 500)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 500), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 500), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanTest>(TestFactoryImpl::<MachineOptimizationReducerTestSelfComparisonLessThanTest>::new_machine_optimization_reducer_test_self_comparison_less_than_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let x = t.get_parameter::<Word32>(0);
        let cmp = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).comparison(
            x.base,
            x.base,
            self.kind,
            RegisterRepresentation::word32(),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(cmp.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let x = t.get_parameter::<Word64>(0);
        let cmp = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).comparison(
            x.base,
            x.base,
            self.kind,
            RegisterRepresentation::word64(),
        );
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(cmp.base);
    }
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanTest),
    pub setup:
        unsafe fn(*mut MachineOptimizationReducerTestSelfComparisonLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestSelfComparisonLessThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestSelfComparisonLessThanTestVtable {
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
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest, base: ReducerTest);

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest {
    pub unsafe fn test_body(&self) {
        let rep_f64 = RegisterRepresentation::float64();
        rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init::<{ INLINE_SIZE_1 }>(initializer_list::of(&[rep_f64]), rt::zeroed!(allocator<RegisterRepresentation>)));
        // reversible_float64_to_int64 excludes -0, so converting back to Float64 folds
        // to the original input parameter.
        {
            rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 1>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure { _empty: 0 })));
            test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
            >>();
            let ret_ = test
                .graph()
                .get_mut(test.graph().last_operation())
                .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
            assert_ne_2!(
                ret_.p(),
                Ptr::to(&mut Ptr::null()),
                ReturnOp,
                c"ret",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                580
            );
            assert_eq!(
                Ptr::to(&mut ret_.return_values().size()),
                Ptr::to(&mut 1),
                usize,
                u32,
                c"ret->return_values().size()",
                c"1u",
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                581
            );
            expect_true_2!(
                test.graph()
                    .get_mut(*ret_.return_values().index(0))
                    .is::<{ OperationT::<ParameterOp>::OPCODE as u8 }>(),
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                c"test.graph().Get(ret->return_values()[0]).Is<ParameterOp>()",
                582
            );
        }
        // truncate_float64_to_int64_overflow_undefined maps -0 to 0, so converting back to
        // Float64 must not fold to the original input.
        rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2>(vector_of::<_, RegisterRepresentation, SmallVector<RegisterRepresentation, 1>>(reps).to_vector(), Ptr::to(&mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 { _empty: 0 })));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        let ret_ = test
            .graph()
            .get_mut(test.graph().last_operation())
            .try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>();
        assert_ne_2!(
            ret_.p(),
            Ptr::to(&mut Ptr::null()),
            ReturnOp,
            c"ret",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            598
        );
        assert_eq!(
            Ptr::to(&mut ret_.return_values().size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"ret->return_values().size()",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            599
        );
        expect_true_2!(
            test.graph().get_mut(*ret_.return_values().index(0)).is::<{ OperationT::<ChangeOp>::OPCODE as u8 }>(),
            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
            c"test.graph().Get(ret->return_values()[0]).Is<ChangeOp>()",
            600
        );
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_float64_to_int64_to_float64_reversibility_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64ToInt64ToFloat64Reversibility".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 563)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 563), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 563), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest>(TestFactoryImpl::<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest>::new_machine_optimization_reducer_test_float64_to_int64_to_float64_reversibility_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let x = t.get_parameter::<Float64>(0);
        let i64_ = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .reversible_float64_to_int64(ConstOrV::from_v(x));
        let f64_ = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .reversible_int64_to_float64(ConstOrV::from_v(i64_));
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(f64_.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let x = t.get_parameter::<Float64>(0);
        let i64_ = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .truncate_float64_to_int64_overflow_undefined_2(ConstOrV::from_v(x));
        let f64_ = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .reversible_int64_to_float64(ConstOrV::from_v(i64_));
        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(f64_.base);
    }
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest),
    pub setup: unsafe fn(
        *mut MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestVtable {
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

/// Bit fields of a Smi, also when it was extended to 64 bits after the first
/// shift, need one shift. If the field ends with the word, no mask is needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestBitFieldOfSmiTest {
    pub base: ReducerTest,
}

rt::derives!(MachineOptimizationReducerTestBitFieldOfSmiTest, base: ReducerTest);

impl MachineOptimizationReducerTestBitFieldOfSmiTest {
    pub unsafe fn test_body(&self) {
        for mut c in rt::values_in(TEST_BODY_CASES.p()) {
            let mut extend: i32 = 0;
            while extend < 3 {
                {
                    let rep32 = RegisterRepresentation::word32();
                    rt::object!(TestInstance, test = self.create_from_graph_register_representation::<MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure>(vector_of_initializer_list(initializer_list::of(&[rep32])), Ptr::to(&mut MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure { extend: extend.p(), c: c.p() })));
                    // Each run only removes what the one before left without a use.
                    for _ in 0..4i32 {
                        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                        >>();
                    }
                    expect_eq!(
                        Ptr::to(&mut test.count_op(Opcode::Shift)),
                        Ptr::to(&mut if c.one_shift { 1 } else { 2 }),
                        usize,
                        u32,
                        c"test.CountOp(Opcode::kShift)",
                        c"c.one_shift ? 1u : 2u",
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                        639
                    );
                    expect_eq_2!(
                        Ptr::to(&mut test.count_op(Opcode::WordBinop)),
                        c.masks.p(),
                        usize,
                        usize,
                        c"test.CountOp(Opcode::kWordBinop)",
                        c"c.masks",
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc",
                        640
                    );
                }
                extend = extend.wrapping_add(1);
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_BIT_FIELD_OF_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_bit_field_of_smi_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_BIT_FIELD_OF_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MachineOptimizationReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BitFieldOfSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 606)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 606), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".p(), 606), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMachineOptimizationReducerTestBitFieldOfSmiTest>(TestFactoryImpl::<MachineOptimizationReducerTestBitFieldOfSmiTest>::new_machine_optimization_reducer_test_bit_field_of_smi_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct {
    pub shift: u32,
    pub mask: u32,
    pub one_shift: bool,
    pub masks: usize,
}

pub static TEST_BODY_CASES: rt::Const<[MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct; 4]> =
    rt::Const::new([
        MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct {
            shift: 4,
            mask: 0x3ff,
            one_shift: true,
            masks: 1,
        },
        MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct {
            shift: 20,
            mask: 0x7ff,
            one_shift: true,
            masks: 0,
        },
        MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct {
            shift: 21,
            mask: 0x7ff,
            one_shift: false,
            masks: 0,
        },
        MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct {
            shift: 4,
            mask: 0x8000000,
            one_shift: false,
            masks: 1,
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure {
    pub extend: Ptr<i32>,
    pub c: Ptr<MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyStruct>,
}

impl MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<TestInstance>) {
        let untagged = rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_shift_right_arithmetic_shift_out_zeros(
                ConstOrV::from_v(t.get_parameter::<Word32>(0)),
                <ConstOrV<Word32, u32>>::new(1),
            );
        if *self.extend == 0 {
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .word32_bitwise_and(
                        ConstOrV::from_v(
                            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .word32_shift_right_logical(
                                    ConstOrV::from_v(untagged),
                                    <ConstOrV<Word32, u32>>::new(self.c.shift),
                                ),
                        ),
                        <ConstOrV<Word32, u32>>::new(self.c.mask),
                    )
                    .base,
            );
        } else {
            let extended: V<Word64> = if *self.extend == 1 {
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .change_uint32_to_uint64(ConstOrV::from_v(untagged))
            } else {
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .change_int32_to_int64(ConstOrV::from_v(untagged))
            };
            rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
                rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .truncate_word64_to_word32(ConstOrV::from_v(
                        rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .word64_bitwise_and(
                                ConstOrV::from_v(
                                    rt::base_after!(t.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                        .word64_shift_right_logical(
                                            ConstOrV::from_v(extended),
                                            <ConstOrV<Word32, u32>>::new(self.c.shift),
                                        ),
                                ),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(self.c.mask as usize),
                            ),
                    ))
                    .base,
            );
        }
    }
}

impl MachineOptimizationReducerTestBitFieldOfSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACHINE_OPTIMIZATION_REDUCER_TEST_BIT_FIELD_OF_SMI_TEST_VTABLE));
        // Bit fields of a Smi, also when it was extended to 64 bits after the first
        // shift, need one shift. If the field ends with the word, no mask is needed.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestBitFieldOfSmiTestVtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTestBitFieldOfSmiTest),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTestBitFieldOfSmiTest),
    pub set_up: unsafe fn(*mut MachineOptimizationReducerTestBitFieldOfSmiTest),
    pub tear_down: unsafe fn(*mut MachineOptimizationReducerTestBitFieldOfSmiTest),
    pub test_body: unsafe fn(*mut MachineOptimizationReducerTestBitFieldOfSmiTest),
    pub setup: unsafe fn(*mut MachineOptimizationReducerTestBitFieldOfSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_BIT_FIELD_OF_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTestBitFieldOfSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MachineOptimizationReducerTestBitFieldOfSmiTestVtable {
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
