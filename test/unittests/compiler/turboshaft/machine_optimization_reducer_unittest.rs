// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetOpIndexOpIndexAllocator;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::vector_of;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitterVariableReducer, ReducerBase};
use crate::src::compiler::turboshaft::graph::{Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{
    ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, FloatWithBits, OpIndex, UntaggedUnionWord32, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOpKind, ConstantOp, ConstantOpKind, MakeTupleOp, OPERATION_T_OPCODE,
    OP_MASK_T_MASK_281470681743615, OpMaskT17179869248, Opcode, Operation, OperationT, OverflowCheckedBinopOpKind,
    ParameterOp, ProjectionOp, ReturnOp, ShiftOp, ShiftOpKind, SupportedOperations, Word64Add3Op, WordBinopOp,
    WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_2, INLINE_SIZE_3};
use crate::test_::unittests::compiler::turboshaft::duplication_optimization_reducer_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_reducer_test;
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
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init_initializer_list::<{ INLINE_SIZE_3 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32, rep32, rep32] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation, __size: 3 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 3>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let mut found_ror = false;
        let range = Graph::all_operation_indices(TestInstance::graph(test));
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            let shift = Operation::try_cast_mut::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                index,
            )) as *const ShiftOp;
            if !shift.is_null() {
                if matches!((*shift).kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                    break;
                }
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_ror),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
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
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorChainTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceToWord32RorWithXorChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let other1 = TestInstance::get_parameter::<WordWithBits<32>>(t, 1);
        let other2 = TestInstance::get_parameter::<WordWithBits<32>>(t, 2);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    7,
                ),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    25,
                ),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let xor1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            shl,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(other1),
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            xor1,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(other2),
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            xor2,
            shr,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t_2.p(), c"xor3".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture_v::<UntaggedUnionWord32>(t, xor3, t_2.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            xor3.base,
        );
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_CHAIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestVtable {
        destroy: MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestReduceToWord32RorWithXorChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init_initializer_list::<{ INLINE_SIZE_3 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32, rep32, rep32] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation, __size: 3 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 3>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let mut found_ror = false;
        let range = Graph::all_operation_indices(TestInstance::graph(test));
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            let shift = Operation::try_cast_mut::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                index,
            )) as *const ShiftOp;
            if !shift.is_null() {
                if matches!((*shift).kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                    break;
                }
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_ror),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_chain_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrChainTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceToWord32RorWithOrChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let other1 = TestInstance::get_parameter::<WordWithBits<32>>(t, 1);
        let other2 = TestInstance::get_parameter::<WordWithBits<32>>(t, 2);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    7,
                ),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    25,
                ),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let or1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            shl,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(other1),
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        let or2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            or1,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(other2),
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        let or3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            or2,
            shr,
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t_2.p(), c"or3".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture_v::<UntaggedUnionWord32>(t, or3, t_2.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            or3.base,
        );
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_CHAIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestVtable {
        destroy: MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestReduceToWord32RorWithOrChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init_initializer_list::<{ INLINE_SIZE_3 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32, rep32, rep32] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation, __size: 3 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 3>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let mut found_ror = false;
        let range = Graph::all_operation_indices(TestInstance::graph(test));
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            let shift = Operation::try_cast_mut::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                index,
            )) as *const ShiftOp;
            if !shift.is_null() {
                if matches!((*shift).kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                    break;
                }
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_ror),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceToWord32RorWithXorTree".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                96,
            ),
            UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let other1 = TestInstance::get_parameter::<WordWithBits<32>>(t, 1);
        let other2 = TestInstance::get_parameter::<WordWithBits<32>>(t, 2);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    7,
                ),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    25,
                ),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let xor_left = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            shl,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(other1),
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor_right = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(other2),
            shr,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        let xor_root = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            xor_left,
            xor_right,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t_2.p(), c"xor_root".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture_v::<UntaggedUnionWord32>(t, xor_root, t_2.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            xor_root.base,
        );
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestVtable {
        destroy: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 9>, reps = <SmallVector<RegisterRepresentation, 9>>::construct_9_2());
        for _ in 0..9i32 {
            <SmallVector<RegisterRepresentation, 9>>::push_back_2(reps, rep32);
        }
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 9>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let mut found_ror = false;
        let mut reachable_xors: i32 = 0;
        rt::object!(SmallVector<OpIndex, 32>, worklist = <SmallVector<OpIndex, 32>>::construct_6());
        let range = Graph::all_operation_indices(TestInstance::graph(test));
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                index,
            )) {
                <SmallVector<OpIndex, 32>>::push_back(
                    worklist,
                    *ReturnOp::return_values(Operation::cast::<ReturnOp>(Graph::get_mut(
                        TestInstance::graph(test),
                        index,
                    )))
                    .index(0),
                );
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        rt::scoped!(UnorderedSetOpIndexOpIndexAllocator, visited = UnorderedSetOpIndexOpIndexAllocator::new());
        while !<SmallVector<OpIndex, 32>>::empty(worklist) {
            let index = *<SmallVector<OpIndex, 32>>::back(worklist);
            <SmallVector<OpIndex, 32>>::pop_back(worklist, 1);
            if !UnorderedSetOpIndexOpIndexAllocator::insert_x(&raw mut visited, &raw const index).second {
                continue;
            }
            let op = Graph::get_mut(TestInstance::graph(test), index) as *const Operation;
            let shift = Operation::try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(op);
            if !shift.is_null() {
                if matches!((*shift).kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                }
            } else {
                let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op);
                if !binop.is_null() {
                    if matches!((*binop).kind, WordBinopOpKind::BitwiseXor) {
                        reachable_xors = reachable_xors.wrapping_add(1);
                    }
                }
            }
            let range_2 = Operation::inputs(op);
            for input in rt::values(range_2.begin(), range_2.end()) {
                <SmallVector<OpIndex, 32>>::push_back(worklist, input);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_ror),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_i32(
                &raw mut gtest_ar,
                c"reachable_xors".as_ptr(),
                c"8".as_ptr(),
                &raw const reachable_xors,
                &8,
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
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_more_than8_operands_test_test_info()
 {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceToWord32RorWithXorTreeMoreThan8Operands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest>::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_xor_tree_more_than8_operands_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    7,
                ),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    25,
                ),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let mut curr = shl;
        for i in 0..8i32 {
            curr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
                &raw mut (*TestInstance::asm(t)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                curr,
                V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(
                    TestInstance::get_parameter::<WordWithBits<32>>(t, i + 1),
                ),
                WordBinopOpKind::BitwiseXor,
                WordRepresentation::word32(),
            );
        }
        curr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            curr,
            shr,
            WordBinopOpKind::BitwiseXor,
            WordRepresentation::word32(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            curr.base,
        );
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_XOR_TREE_MORE_THAN8_OPERANDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
        type_info: std::ptr::null(),
        slots: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestVtable {
            destroy: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest::destroy,
            delete: |p0| unsafe {
                MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call for MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 9>, reps = <SmallVector<RegisterRepresentation, 9>>::construct_9_2());
        for _ in 0..9i32 {
            <SmallVector<RegisterRepresentation, 9>>::push_back_2(reps, rep32);
        }
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 9>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure {
                    _empty: 0
                }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let mut found_ror = false;
        let mut reachable_ors: i32 = 0;
        rt::object!(SmallVector<OpIndex, 32>, worklist = <SmallVector<OpIndex, 32>>::construct_6());
        let range = Graph::all_operation_indices(TestInstance::graph(test));
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            if Operation::is::<{ OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                index,
            )) {
                <SmallVector<OpIndex, 32>>::push_back(
                    worklist,
                    *ReturnOp::return_values(Operation::cast::<ReturnOp>(Graph::get_mut(
                        TestInstance::graph(test),
                        index,
                    )))
                    .index(0),
                );
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        rt::scoped!(UnorderedSetOpIndexOpIndexAllocator, visited = UnorderedSetOpIndexOpIndexAllocator::new());
        while !<SmallVector<OpIndex, 32>>::empty(worklist) {
            let index = *<SmallVector<OpIndex, 32>>::back(worklist);
            <SmallVector<OpIndex, 32>>::pop_back(worklist, 1);
            if !UnorderedSetOpIndexOpIndexAllocator::insert_x(&raw mut visited, &raw const index).second {
                continue;
            }
            let op = Graph::get_mut(TestInstance::graph(test), index) as *const Operation;
            let shift = Operation::try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(op);
            if !shift.is_null() {
                if matches!((*shift).kind, ShiftOpKind::RotateRight) {
                    found_ror = true;
                }
            } else {
                let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op);
                if !binop.is_null() {
                    if matches!((*binop).kind, WordBinopOpKind::BitwiseOr) {
                        reachable_ors = reachable_ors.wrapping_add(1);
                    }
                }
            }
            let range_2 = Operation::inputs(op);
            for input in rt::values(range_2.begin(), range_2.end()) {
                <SmallVector<OpIndex, 32>>::push_back(worklist, input);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_ror),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_i32(
                &raw mut gtest_ar,
                c"reachable_ors".as_ptr(),
                c"8".as_ptr(),
                &raw const reachable_ors,
                &8,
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
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_tree_more_than8_operands_test_test_info()
 {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceToWord32RorWithOrTreeMoreThan8Operands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrMachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest,
                    >::new_machine_optimization_reducer_test_reduce_to_word32_ror_with_or_tree_more_than8_operands_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    7,
                ),
            ),
            ShiftOpKind::ShiftLeft,
            WordRepresentation::word32(),
        );
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::asm(t)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    25,
                ),
            ),
            ShiftOpKind::ShiftRightLogical,
            WordRepresentation::word32(),
        );
        let mut curr = shl;
        for i in 0..8i32 {
            curr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
                &raw mut (*TestInstance::asm(t)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                curr,
                V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(
                    TestInstance::get_parameter::<WordWithBits<32>>(t, i + 1),
                ),
                WordBinopOpKind::BitwiseOr,
                WordRepresentation::word32(),
            );
        }
        curr = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            curr,
            shr,
            WordBinopOpKind::BitwiseOr,
            WordRepresentation::word32(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            curr.base,
        );
    }
}

impl MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_TO_WORD32_ROR_WITH_OR_TREE_MORE_THAN8_OPERANDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
        type_info: std::ptr::null(),
        slots: MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestVtable {
            destroy: MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest::destroy,
            delete: |p0| unsafe {
                MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call for MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure::call(this, t)
    }
}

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

impl MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !word32_shift_is_safe() {
            return;
        }
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 2>, reps = <SmallVector<RegisterRepresentation, 2>>::construct_with_init_initializer_list::<{ INLINE_SIZE_2 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32, rep32] as *const [RegisterRepresentation; 2] as *const RegisterRepresentation, __size: 2 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        {
            let mut t = rt::room!([u32; 3]);
            *(&raw mut t as *mut u32) = 0x1f;
            *(&raw mut t as *mut u32).add(1) = 0x3f;
            *(&raw mut t as *mut u32).add(2) = 0xffffffff;
            let range = initializer_list::<u32> { __begin: &raw mut t as *const u32, __size: 3 };
            for mask in rt::values(range.begin(), range.end()) {
                rt::object!(
                    TestInstance,
                    test = ReducerTest::create_from_graph_register_representation::<
                        MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure,
                    >(
                        this as *mut ReducerTest,
                        vector_of::<SmallVector<RegisterRepresentation, 2>, RegisterRepresentation>(reps)
                            .to_register_representation_vector(),
                        &MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure { mask }
                    )
                );
                TestInstance::run_machine_optimization_reducer(test);
                let shift: *const ShiftOp = {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
                    TestInstance::get_captured_as::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(test, t_2.live())
                };
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_ptr_mutrtcvoid::<ShiftOp>(
                        &raw mut gtest_ar,
                        c"shift".as_ptr(),
                        c"nullptr".as_ptr(),
                        &raw const shift,
                        &std::ptr::null_mut::<rt::c_void>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                                293,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Operation::is_op_mask_t::<
                                { OP_MASK_T_MASK_281470681743615 },
                                { OpMaskT17179869248::VALUE },
                            >(Graph::get_mut(
                                TestInstance::graph(test),
                                ShiftOp::right(shift).base
                            ))),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(t_4.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), __size: 81, _of: std::marker::PhantomData }, 296, <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_3.p(), &raw const gtest_are_.assertion_result, c"test.graph() .Get(shift->right()) .template Is<Opmask::kWord32BitwiseAnd>()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_3.live()
                            }));
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_drop_redundant_shift_amount_mask_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestDropRedundantShiftAmountMaskTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DropRedundantShiftAmountMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    272,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                272,
            ),
            UniquePtrMachineOptimizationReducerTestDropRedundantShiftAmountMaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest>::new_machine_optimization_reducer_test_drop_redundant_shift_amount_mask_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure {
    pub mask: u32,
}

impl MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let amount = TestInstance::get_parameter::<WordWithBits<32>>(t, 1);
        let masked = V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(amount),
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                ReducerBase<GraphEmitterVariableReducer>,
            >::word32_constant(
                &raw mut (*TestInstance::asm(t)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                (*this).mask,
            )),
            WordBinopOpKind::BitwiseAnd,
            WordRepresentation::word32(),
        ));
        {
            rt::temp!(t_2, basic_string<i8>);
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                &raw mut (*TestInstance::asm(t)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                TestInstance::capture_v::<UntaggedUnionWord32>(
                    t,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
                        &raw mut (*TestInstance::asm(t)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
                        ConstOrVWord32::from_v(masked),
                        ShiftOpKind::ShiftLeft,
                        WordRepresentation::word32(),
                    ),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                )
                .base,
            );
        }
    }
}

impl MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_DROP_REDUNDANT_SHIFT_AMOUNT_MASK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A mask of the shift amount that the machine instruction applies anyway is
        // redundant and should be dropped, whether or not it is exactly 0x1f.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestVtable {
        destroy: MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestDropRedundantShiftAmountMaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure::call(this, t)
    }
}

/// A mask that clears bits the machine would have honoured must be kept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !word32_shift_is_safe() {
            return;
        }
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 2>, reps = <SmallVector<RegisterRepresentation, 2>>::construct_with_init_initializer_list::<{ INLINE_SIZE_2 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32, rep32] as *const [RegisterRepresentation; 2] as *const RegisterRepresentation, __size: 2 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 2>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let shift: *const ShiftOp = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_captured_as::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(test, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<ShiftOp>(
                &raw mut gtest_ar,
                c"shift".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const shift,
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
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        321,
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
                    assertion_result: AssertionResult::from_bool(Operation::is_op_mask_t::<
                        { OP_MASK_T_MASK_281470681743615 },
                        { OpMaskT17179869248::VALUE },
                    >(Graph::get_mut(
                        TestInstance::graph(test),
                        ShiftOp::right(shift).base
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.graph() .Get(shift->right()) .template Is<Opmask::kWord32BitwiseAnd>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_keep_narrowing_shift_amount_mask_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"KeepNarrowingShiftAmountMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                301,
            ),
            UniquePtrMachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest>::new_machine_optimization_reducer_test_keep_narrowing_shift_amount_mask_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let amount = TestInstance::get_parameter::<WordWithBits<32>>(t, 1);
        let masked = V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::word_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(amount),
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                ReducerBase<GraphEmitterVariableReducer>,
            >::word32_constant_i32(
                &raw mut (*TestInstance::asm(t)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                0x0f,
            )),
            WordBinopOpKind::BitwiseAnd,
            WordRepresentation::word32(),
        ));
        {
            rt::temp!(t_2, basic_string<i8>);
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
                &raw mut (*TestInstance::asm(t)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                TestInstance::capture_v::<UntaggedUnionWord32>(
                    t,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::shift(
                        &raw mut (*TestInstance::asm(t)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(value),
                        ConstOrVWord32::from_v(masked),
                        ShiftOpKind::ShiftLeft,
                        WordRepresentation::word32(),
                    ),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                )
                .base,
            );
        }
    }
}

impl MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_KEEP_NARROWING_SHIFT_AMOUNT_MASK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // A mask that clears bits the machine would have honoured must be kept.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestVtable {
        destroy: MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut tuple = OpIndex::new();
        let mut proj0 = OpIndex::new();
        let mut proj1 = OpIndex::new();
        let mut consumer = OpIndex::new();
        let rep32 = RegisterRepresentation::word32();
        rt::object!(SmallVector<RegisterRepresentation, 2>, reps = <SmallVector<RegisterRepresentation, 2>>::construct_with_init_initializer_list::<{ INLINE_SIZE_2 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32, rep32] as *const [RegisterRepresentation; 2] as *const RegisterRepresentation, __size: 2 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 2>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure {
                    tuple: &raw mut tuple,
                    rep32: &raw const rep32,
                    proj0: &raw mut proj0,
                    proj1: &raw mut proj1,
                    consumer: &raw mut consumer
                }
            )
        );
        let graph = TestInstance::graph(test) as *const Graph;
        let tuple_op = Graph::get(graph, tuple);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Operation::is::<
                        { OperationT::<MakeTupleOp>::OPCODE as u8 },
                    >(tuple_op)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        381,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tuple_op.Is<MakeTupleOp>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*tuple_op).saturated_use_count.is(0)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        382,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tuple_op.saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let proj0_op = Graph::get(graph, proj0);
        let proj1_op = Graph::get(graph, proj1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Operation::is::<
                        { OperationT::<ProjectionOp>::OPCODE as u8 },
                    >(proj0_op)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        386,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj0_op.Is<ProjectionOp>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Operation::is::<
                        { OperationT::<ProjectionOp>::OPCODE as u8 },
                    >(proj1_op)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        387,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj1_op.Is<ProjectionOp>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*proj0_op).saturated_use_count.is(1)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj0_op.saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*proj1_op).saturated_use_count.is(0)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        389,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj1_op.saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Operation::is_only_user_of(
                        Graph::get(graph, consumer),
                        proj0_op,
                        graph
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        390,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph.Get(consumer).IsOnlyUserOf(proj0_op, graph)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Verify UseMap ignores MakeTupleOp: unused projection has no uses, and used
        // projection has only consumer (not MakeTupleOp).
        rt::local!(use_map = UseMap::construct(graph, TestInstance::zone(test)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(UseMap::uses(use_map, proj1).empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"use_map.uses(proj1).empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let proj0_uses = UseMap::uses(use_map, proj0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"proj0_uses.size()".as_ptr(),
                c"1u".as_ptr(),
                &proj0_uses.size(),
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
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<OpIndex, OpIndex>(
                &raw mut gtest_ar,
                c"proj0_uses[0]".as_ptr(),
                c"consumer".as_ptr(),
                proj0_uses.index(0),
                &raw const consumer,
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
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_make_tuple_op_excluded_from_use_count_and_use_map_test_test_info()
{
    *MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"MakeTupleOpExcludedFromUseCountAndUseMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                328,
            ),
            UniquePtrMachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest,
                        >::new_machine_optimization_reducer_test_make_tuple_op_excluded_from_use_count_and_use_map_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure {
    pub tuple: *mut OpIndex,
    pub rep32: *const RegisterRepresentation,
    pub proj0: *mut OpIndex,
    pub proj1: *mut OpIndex,
    /// Adding the actual consumer leaves saturated_use_count at 1.
    pub consumer: *mut OpIndex,
}

impl MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let b = TestInstance::get_parameter::<WordWithBits<32>>(t, 1);
        let binop = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::overflow_checked_binop(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(a),
            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(b),
            OverflowCheckedBinopOpKind::SignedAdd,
            WordRepresentation::word32(),
        );
        *(*this).tuple = binop.base;
        let p0 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::projection_tuple_word::<
            UntaggedUnionWord32,
            0,
        >(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            binop,
            *(*this).rep32,
        );
        let p1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::projection_tuple_word::<
            WordWithBits<32>,
            1,
        >(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            binop,
            *(*this).rep32,
        );
        *(*this).proj0 = p0.base;
        *(*this).proj1 = p1.base;
        // MakeTupleOp itself must have 0 uses.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).tuple)).saturated_use_count.is(0)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(tuple).saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // Both projections should initially have 0 uses despite being bundled in
        // MakeTupleOp.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.is(0)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).proj1)).saturated_use_count.is(0)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        354,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj1).saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        // Adding a temporary consumer increments proj0's saturated_use_count to 1.
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast_op_index(*(*this).proj0)),
            ConstOrVWord32::from_v(a),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.is(1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        // Removing the consumer decrements proj0's saturated_use_count back to 0.
        Graph::remove_last(TestInstance::graph(t));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.is(0)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        362,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        // Adding the actual consumer leaves saturated_use_count at 1.
        *(*this).consumer = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast_op_index(*(*this).proj0)),
            ConstOrVWord32::from_v(a),
        )
        .base;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.is(1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        366,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Operation::is_only_user_of(
                        Graph::get_mut(TestInstance::graph(t), *(*this).consumer),
                        Graph::get_mut(TestInstance::graph(t), *(*this).proj0),
                        TestInstance::graph(t)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        368,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(consumer).IsOnlyUserOf(t.graph().Get(proj0), t.graph())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        // Adding and removing a MakeTupleOp leaves proj0's saturated_use_count
        // unchanged at 1.
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::make_tuple_op_index(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            *(*this).proj0,
            *(*this).proj1,
        );
        Graph::remove_last(TestInstance::graph(t));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Graph::get_mut(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.is(1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a_2);
                }
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            *(*this).consumer,
        );
    }
}

impl MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_MAKE_TUPLE_OP_EXCLUDED_FROM_USE_COUNT_AND_USE_MAP_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestVtable {
        destroy: MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let rep64 = RegisterRepresentation::word64();
        rt::object!(SmallVector<RegisterRepresentation, 3>, reps = <SmallVector<RegisterRepresentation, 3>>::construct_with_init_initializer_list::<{ INLINE_SIZE_3 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep64, rep64, rep64] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation, __size: 3 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_register_representation::<
                MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                vector_of::<SmallVector<RegisterRepresentation, 3>, RegisterRepresentation>(reps)
                    .to_register_representation_vector(),
                &MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        let mut found_add3 = false;
        let range = Graph::all_operation_indices(TestInstance::graph(test));
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let index = begin.deref();
            if Operation::is::<{ OperationT::<Word64Add3Op>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                index,
            )) {
                found_add3 = true;
                break;
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_add3),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        431,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_add3".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_reduce_nested_word64_add128_to_word64_add3_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceNestedWord64Add128ToWord64Add3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrMachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test>>(TestFactoryImplVtable::<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test>::new_machine_optimization_reducer_test_reduce_nested_word64_add128_to_word64_add3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let a = TestInstance::get_parameter::<WordWithBits<64>>(t, 0);
        let b = TestInstance::get_parameter::<WordWithBits<64>>(t, 1);
        let c = TestInstance::get_parameter::<WordWithBits<64>>(t, 2);
        let zero = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word64_constant(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            0,
        );
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::add128(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            a,
            zero,
            b,
            zero,
        );
        let add1_low = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::projection_word64::<64, 0>(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add1,
        );
        let add1_high = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::projection_word64::<64, 1>(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add1,
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::add128(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add1_low,
            add1_high,
            c,
            zero,
        );
        let sum = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::projection_word64::<64, 0>(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add2,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            sum.base,
        );
    }
}

impl MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_REDUCE_NESTED_WORD64_ADD128_TO_WORD64_ADD3_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestVtable {
        destroy: MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Word32
            let rep32 = RegisterRepresentation::word32();
            rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init_initializer_list::<{ INLINE_SIZE_1 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation, __size: 1 }, rt::zeroed!(allocator<RegisterRepresentation>)));
            {
                let mut t = rt::room!([ComparisonOpKind; 2]);
                *(&raw mut t as *mut ComparisonOpKind) = ComparisonOpKind::SignedLessThanOrEqual;
                *(&raw mut t as *mut ComparisonOpKind).add(1) = ComparisonOpKind::UnsignedLessThanOrEqual;
                let range =
                    initializer_list::<ComparisonOpKind> { __begin: &raw mut t as *const ComparisonOpKind, __size: 2 };
                for kind in rt::values(range.begin(), range.end()) {
                    rt::object!(
                        TestInstance,
                        test = ReducerTest::create_from_graph_register_representation::<
                            MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure,
                        >(
                            this as *mut ReducerTest,
                            vector_of::<SmallVector<RegisterRepresentation, 1>, RegisterRepresentation>(reps)
                                .to_register_representation_vector(),
                            &MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure { kind }
                        )
                    );
                    TestInstance::run_machine_optimization_reducer(test);
                    let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(
                        Graph::get_mut(TestInstance::graph(test), Graph::last_operation(TestInstance::graph(test))),
                    ) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ReturnOp>(
                            &raw mut gtest_ar,
                            c"ret".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const ret_,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 455, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 456, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    let constant = Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 461, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<ConstantOpKind, ConstantOpKind>(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &ConstantOpKind::Word32,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 462, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"1u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 463, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::count_op(test, Opcode::Comparison),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 464, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
        {
            // Word64
            let rep64 = RegisterRepresentation::word64();
            rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init_initializer_list::<{ INLINE_SIZE_1 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep64] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation, __size: 1 }, rt::zeroed!(allocator<RegisterRepresentation>)));
            {
                let mut t = rt::room!([ComparisonOpKind; 2]);
                *(&raw mut t as *mut ComparisonOpKind) = ComparisonOpKind::SignedLessThanOrEqual;
                *(&raw mut t as *mut ComparisonOpKind).add(1) = ComparisonOpKind::UnsignedLessThanOrEqual;
                let range =
                    initializer_list::<ComparisonOpKind> { __begin: &raw mut t as *const ComparisonOpKind, __size: 2 };
                for kind in rt::values(range.begin(), range.end()) {
                    rt::object!(
                        TestInstance,
                        test = ReducerTest::create_from_graph_register_representation::<
                            MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2,
                        >(
                            this as *mut ReducerTest,
                            vector_of::<SmallVector<RegisterRepresentation, 1>, RegisterRepresentation>(reps)
                                .to_register_representation_vector(),
                            &MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 { kind }
                        )
                    );
                    TestInstance::run_machine_optimization_reducer(test);
                    let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(
                        Graph::get_mut(TestInstance::graph(test), Graph::last_operation(TestInstance::graph(test))),
                    ) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ReturnOp>(
                            &raw mut gtest_ar,
                            c"ret".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const ret_,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 486, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 487, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    let constant = Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 492, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<ConstantOpKind, ConstantOpKind>(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &ConstantOpKind::Word32,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 493, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"1u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 494, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::count_op(test, Opcode::Comparison),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 495, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_self_comparison_less_than_or_equal_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SelfComparisonLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    435,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                435,
            ),
            UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest>::new_machine_optimization_reducer_test_self_comparison_less_than_or_equal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::comparison(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            x.base,
            x.base,
            (*this).kind,
            RegisterRepresentation::word32(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cmp.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::get_parameter::<WordWithBits<64>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::comparison(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            x.base,
            x.base,
            (*this).kind,
            RegisterRepresentation::word64(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cmp.base,
        );
    }
}

impl MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_OR_EQUAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestVtable {
        destroy: MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure::call(this, t)
    }
}

impl Call for MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Word32
            let rep32 = RegisterRepresentation::word32();
            rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init_initializer_list::<{ INLINE_SIZE_1 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep32] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation, __size: 1 }, rt::zeroed!(allocator<RegisterRepresentation>)));
            {
                let mut t = rt::room!([ComparisonOpKind; 2]);
                *(&raw mut t as *mut ComparisonOpKind) = ComparisonOpKind::SignedLessThan;
                *(&raw mut t as *mut ComparisonOpKind).add(1) = ComparisonOpKind::UnsignedLessThan;
                let range =
                    initializer_list::<ComparisonOpKind> { __begin: &raw mut t as *const ComparisonOpKind, __size: 2 };
                for kind in rt::values(range.begin(), range.end()) {
                    rt::object!(
                        TestInstance,
                        test = ReducerTest::create_from_graph_register_representation::<
                            MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure,
                        >(
                            this as *mut ReducerTest,
                            vector_of::<SmallVector<RegisterRepresentation, 1>, RegisterRepresentation>(reps)
                                .to_register_representation_vector(),
                            &MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure { kind }
                        )
                    );
                    TestInstance::run_machine_optimization_reducer(test);
                    let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(
                        Graph::get_mut(TestInstance::graph(test), Graph::last_operation(TestInstance::graph(test))),
                    ) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ReturnOp>(
                            &raw mut gtest_ar,
                            c"ret".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const ret_,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 519, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 520, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    let constant = Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 525, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<ConstantOpKind, ConstantOpKind>(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &ConstantOpKind::Word32,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 526, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"0u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 527, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::count_op(test, Opcode::Comparison),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 528, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
        {
            // Word64
            let rep64 = RegisterRepresentation::word64();
            rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init_initializer_list::<{ INLINE_SIZE_1 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep64] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation, __size: 1 }, rt::zeroed!(allocator<RegisterRepresentation>)));
            {
                let mut t = rt::room!([ComparisonOpKind; 2]);
                *(&raw mut t as *mut ComparisonOpKind) = ComparisonOpKind::SignedLessThan;
                *(&raw mut t as *mut ComparisonOpKind).add(1) = ComparisonOpKind::UnsignedLessThan;
                let range =
                    initializer_list::<ComparisonOpKind> { __begin: &raw mut t as *const ComparisonOpKind, __size: 2 };
                for kind in rt::values(range.begin(), range.end()) {
                    rt::object!(
                        TestInstance,
                        test = ReducerTest::create_from_graph_register_representation::<
                            MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2,
                        >(
                            this as *mut ReducerTest,
                            vector_of::<SmallVector<RegisterRepresentation, 1>, RegisterRepresentation>(reps)
                                .to_register_representation_vector(),
                            &MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 { kind }
                        )
                    );
                    TestInstance::run_machine_optimization_reducer(test);
                    let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(
                        Graph::get_mut(TestInstance::graph(test), Graph::last_operation(TestInstance::graph(test))),
                    ) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ReturnOp>(
                            &raw mut gtest_ar,
                            c"ret".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const ret_,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 549, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 550, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    let constant = Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_mutrtcvoid::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 555, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<ConstantOpKind, ConstantOpKind>(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &ConstantOpKind::Word32,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 556, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"0u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 557, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, u32>(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::count_op(test, Opcode::Comparison),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(t_3.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 558, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_self_comparison_less_than_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SelfComparisonLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    500,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                500,
            ),
            UniquePtrMachineOptimizationReducerTestSelfComparisonLessThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestSelfComparisonLessThanTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestSelfComparisonLessThanTest>::new_machine_optimization_reducer_test_self_comparison_less_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::get_parameter::<WordWithBits<32>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::comparison(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            x.base,
            x.base,
            (*this).kind,
            RegisterRepresentation::word32(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cmp.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 {
    pub kind: ComparisonOpKind,
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::get_parameter::<WordWithBits<64>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::comparison(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            x.base,
            x.base,
            (*this).kind,
            RegisterRepresentation::word64(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            cmp.base,
        );
    }
}

impl MachineOptimizationReducerTestSelfComparisonLessThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_SELF_COMPARISON_LESS_THAN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestSelfComparisonLessThanTestVtable {
        destroy: MachineOptimizationReducerTestSelfComparisonLessThanTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestSelfComparisonLessThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestSelfComparisonLessThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure::call(this, t)
    }
}

impl Call for MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2::call(this, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest {
    pub base: ReducerTest,
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest {
    pub unsafe fn test_body(this: *mut Self) {
        let rep_f64 = RegisterRepresentation::float64();
        rt::object!(SmallVector<RegisterRepresentation, 1>, reps = <SmallVector<RegisterRepresentation, 1>>::construct_with_init_initializer_list::<{ INLINE_SIZE_1 }>(initializer_list::<RegisterRepresentation> { __begin: &[rep_f64] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation, __size: 1 }, rt::zeroed!(allocator<RegisterRepresentation>)));
        // reversible_float64_to_int64 excludes -0, so converting back to Float64 folds
        // to the original input parameter.
        {
            rt::object!(
                TestInstance,
                test = ReducerTest::create_from_graph_register_representation::<
                    MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure,
                >(
                    this as *mut ReducerTest,
                    vector_of::<SmallVector<RegisterRepresentation, 1>, RegisterRepresentation>(reps)
                        .to_register_representation_vector(),
                    &MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure {
                        _empty: 0
                    }
                )
            );
            TestInstance::run_machine_optimization_reducer(test);
            let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                Graph::last_operation(TestInstance::graph(test)),
            )) as *const ReturnOp;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_mutrtcvoid::<ReturnOp>(
                    &raw mut gtest_ar,
                    c"ret".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const ret_,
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
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            580,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"ret->return_values().size()".as_ptr(),
                    c"1u".as_ptr(),
                    &ReturnOp::return_values(ret_).size(),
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
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            581,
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
                            { OperationT::<ParameterOp>::OPCODE as u8 },
                        >(Graph::get_mut(
                            TestInstance::graph(test),
                            *ReturnOp::return_values(ret_).index(0)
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data:
                                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                        .as_ptr(),
                                __size: 81,
                                _of: std::marker::PhantomData,
                            },
                            582,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.graph().Get(ret->return_values()[0]).Is<ParameterOp>()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // truncate_float64_to_int64_overflow_undefined maps -0 to 0, so converting back to
        // Float64 must not fold to the original input.
        {
            rt::object!(
                TestInstance,
                test = ReducerTest::create_from_graph_register_representation::<
                    MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2,
                >(
                    this as *mut ReducerTest,
                    vector_of::<SmallVector<RegisterRepresentation, 1>, RegisterRepresentation>(reps)
                        .to_register_representation_vector(),
                    &MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 {
                        _empty: 0
                    }
                )
            );
            TestInstance::run_machine_optimization_reducer(test);
            let ret_ = Operation::try_cast_mut::<ReturnOp, { OperationT::<ReturnOp>::OPCODE as u8 }>(Graph::get_mut(
                TestInstance::graph(test),
                Graph::last_operation(TestInstance::graph(test)),
            )) as *const ReturnOp;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_mutrtcvoid::<ReturnOp>(
                    &raw mut gtest_ar,
                    c"ret".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const ret_,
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
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            598,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"ret->return_values().size()".as_ptr(),
                    c"1u".as_ptr(),
                    &ReturnOp::return_values(ret_).size(),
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
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            599,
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
                            { OperationT::<ChangeOp>::OPCODE as u8 },
                        >(Graph::get_mut(
                            TestInstance::graph(test),
                            *ReturnOp::return_values(ret_).index(0)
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data:
                                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                        .as_ptr(),
                                __size: 81,
                                _of: std::marker::PhantomData,
                            },
                            600,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.graph().Get(ret->return_values()[0]).Is<ChangeOp>()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_machine_optimization_reducer_test_float64_to_int64_to_float64_reversibility_test_test_info() {
    *MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MachineOptimizationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Float64ToInt64ToFloat64Reversibility".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    563,
                );
                t_2.live()
            },
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                563,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                563,
            ),
            UniquePtrMachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest>>(TestFactoryImplVtable::<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest>::new_machine_optimization_reducer_test_float64_to_int64_to_float64_reversibility_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::get_parameter::<FloatWithBits<64>>(t, 0);
        let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::reversible_float64_to_int64(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVFloat64::from_v(x),
        );
        let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::reversible_int64_to_float64(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord64::from_v(i64_),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            f64_.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::get_parameter::<FloatWithBits<64>>(t, 0);
        let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::truncate_float64_to_int64_overflow_undefined_2(&raw mut (*TestInstance::asm(t)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, ConstOrVFloat64::from_v(x));
        let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::reversible_int64_to_float64(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord64::from_v(i64_),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::asm(t)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            f64_.base,
        );
    }
}

impl MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MACHINE_OPTIMIZATION_REDUCER_TEST_FLOAT64_TO_INT64_TO_FLOAT64_REVERSIBILITY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestVtable {
        destroy: MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest::destroy,
        delete: |p0| unsafe {
            MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure::call(this, t)
    }
}

impl Call for MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut TestInstance) {
        MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2::call(this, t)
    }
}
