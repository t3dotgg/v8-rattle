// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3b70_742c3ef93b2f3b70, __Cr_unique_ptr_52bd_06cc6e73241452bd, make_unique_T_712, unique_ptr_1533,
    unique_ptr_54a2, unique_ptr_61d1, unique_ptr_6923, unique_ptr_72a8, unique_ptr_8670, unique_ptr_9082,
    unique_ptr_a2fa, unique_ptr_a61c, unique_ptr_fdde,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_OpIndex_hash_OpIndex;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::{
    base_SmallVector_fb147, base_kInlineSize_ac348, base_kInlineSize_be768, base_kInlineSize_c63ae,
    base_kInlineSize_d423a,
};
use crate::src::base::vector::base_VectorOf_T_256_5c07f;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_c6a5, ReducerBase};
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, FloatWithBits, OpIndex, V, Word, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp_Kind, ConstantOp, MakeTupleOp, OpMaskT_WordBinopOp_ea70, Operation, OperationT, ParameterOp,
    ProjectionOp, ReturnOp, ShiftOp, SupportedOperations, Word64Add3Op, WordBinopOp, comparison_op_kind,
    constant_op_kind, opcode, opcode_, overflow_checked_binop_op_kind, shift_op_kind, turboshaft_mask_4d841,
    word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::flags::flags::FlagValues;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::base::small_vector::base_kInlineSize_b9ba5;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ReducerTest;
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
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_vtable {
        destroy: MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 3>);
        <base_SmallVector_fb147<RegisterRepresentation, 3>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_c63ae }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep32, rep32, rep32] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation,
                __size_: 3,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__05589(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 3>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let mut found_ror = false;
        let range_1 = Graph::AllOperationIndices(TestInstance::graph(test));
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let index = begin_1.op_deref();
            let shift = Operation::turboshaft_TryCast_1029_2b969::<
                ShiftOp,
                { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
            >(Graph::Get(TestInstance::graph(test), index)) as *const ShiftOp;
            if !shift.is_null() {
                if (*shift).kind == shift_op_kind::kRotateRight {
                    found_ror = true;
                    break;
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_ror),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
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
    }
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_test_info_() {
    *MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1533);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceToWord32RorWithXorChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_1533::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test,
                >::internal_new_b4678());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let other1 = TestInstance::GetParameter::<WordWithBits<32>>(t, 1);
        let other2 = TestInstance::GetParameter::<WordWithBits<32>>(t, 2);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 7)), shift_op_kind::kShiftLeft, WordRepresentation::Word32());
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 25)), shift_op_kind::kShiftRightLogical, WordRepresentation::Word32());
        let xor1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, shl, V::<Word>::new_T::<WordWithBits<32>>(other1), word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        let xor2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, xor1, V::<Word>::new_T::<WordWithBits<32>>(other2), word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        let xor3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, xor2, shr, word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"xor3".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture_T::<Word>(t, xor3, t_1.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            xor3.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_vtable {
        destroy: MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 3>);
        <base_SmallVector_fb147<RegisterRepresentation, 3>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_c63ae }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep32, rep32, rep32] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation,
                __size_: 3,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__f685b(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 3>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let mut found_ror = false;
        let range_1 = Graph::AllOperationIndices(TestInstance::graph(test));
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let index = begin_1.op_deref();
            let shift = Operation::turboshaft_TryCast_1029_2b969::<
                ShiftOp,
                { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
            >(Graph::Get(TestInstance::graph(test), index)) as *const ShiftOp;
            if !shift.is_null() {
                if (*shift).kind == shift_op_kind::kRotateRight {
                    found_ror = true;
                    break;
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_ror),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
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
    }
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_test_info_() {
    *MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8670);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceToWord32RorWithOrChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_8670::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test,
                >::internal_new_0249b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let other1 = TestInstance::GetParameter::<WordWithBits<32>>(t, 1);
        let other2 = TestInstance::GetParameter::<WordWithBits<32>>(t, 2);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 7)), shift_op_kind::kShiftLeft, WordRepresentation::Word32());
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 25)), shift_op_kind::kShiftRightLogical, WordRepresentation::Word32());
        let or1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, shl, V::<Word>::new_T::<WordWithBits<32>>(other1), word_binop_op_kind::kBitwiseOr, WordRepresentation::Word32());
        let or2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, or1, V::<Word>::new_T::<WordWithBits<32>>(other2), word_binop_op_kind::kBitwiseOr, WordRepresentation::Word32());
        let or3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, or2, shr, word_binop_op_kind::kBitwiseOr, WordRepresentation::Word32());
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"or3".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture_T::<Word>(t, or3, t_1.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            or3.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_vtable {
        destroy: MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 3>);
        <base_SmallVector_fb147<RegisterRepresentation, 3>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_c63ae }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep32, rep32, rep32] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation,
                __size_: 3,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__1e7b8(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 3>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let mut found_ror = false;
        let range_1 = Graph::AllOperationIndices(TestInstance::graph(test));
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let index = begin_1.op_deref();
            let shift = Operation::turboshaft_TryCast_1029_2b969::<
                ShiftOp,
                { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
            >(Graph::Get(TestInstance::graph(test), index)) as *const ShiftOp;
            if !shift.is_null() {
                if (*shift).kind == shift_op_kind::kRotateRight {
                    found_ror = true;
                    break;
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_ror),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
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
    }
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_test_info_() {
    *MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceToWord32RorWithXorTree".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_72a8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test,
                >::internal_new_ab362());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let other1 = TestInstance::GetParameter::<WordWithBits<32>>(t, 1);
        let other2 = TestInstance::GetParameter::<WordWithBits<32>>(t, 2);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 7)), shift_op_kind::kShiftLeft, WordRepresentation::Word32());
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 25)), shift_op_kind::kShiftRightLogical, WordRepresentation::Word32());
        let xor_left = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, shl, V::<Word>::new_T::<WordWithBits<32>>(other1), word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        let xor_right = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(other2), shr, word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        let xor_root = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, xor_left, xor_right, word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"xor_root".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture_T::<Word>(t, xor_root, t_1.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            xor_root.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_vtable {
        destroy: MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 9>);
        <base_SmallVector_fb147<RegisterRepresentation, 9>>::ctor::<{ base_kInlineSize_b9ba5 }>(reps);
        let _reps = rt::guard(reps);
        for _ in 0..9i32 {
            <base_SmallVector_fb147<RegisterRepresentation, 9>>::base_push_back_T_aa061(reps, rep32);
        }
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__4b4ed(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 9>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let mut found_ror = false;
        let mut reachable_xors: i32 = 0;
        rt::local!(worklist, base_SmallVector_fb147<OpIndex, 32>);
        <base_SmallVector_fb147<OpIndex, 32>>::ctor::<{ base_kInlineSize_ac348 }>(worklist);
        let _worklist = rt::guard(worklist);
        let range_1 = Graph::AllOperationIndices(TestInstance::graph(test));
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let index = begin_1.op_deref();
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ReturnOp>::turboshaft_opcode_127d9 }>(
                Graph::Get(TestInstance::graph(test), index),
            ) {
                <base_SmallVector_fb147<OpIndex, 32>>::base_push_back_T_935c9(
                    worklist,
                    *ReturnOp::return_values(Operation::Cast::<ReturnOp>(Graph::Get(TestInstance::graph(test), index)))
                        .op_index(0),
                );
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        let mut visited = unordered_set_OpIndex_hash_OpIndex::new();
        let _visited = rt::guard(&raw mut visited);
        while !<base_SmallVector_fb147<OpIndex, 32>>::empty(worklist) {
            let index = *<base_SmallVector_fb147<OpIndex, 32>>::back(worklist);
            <base_SmallVector_fb147<OpIndex, 32>>::base_pop_back_usize_7af63(worklist, 1);
            if !unordered_set_OpIndex_hash_OpIndex::__Cr_insert_OpIndex_ref_0a5bd(&raw mut visited, &raw const index)
                .second
            {
                continue;
            }
            let op = Graph::Get(TestInstance::graph(test), index) as *const Operation;
            let shift = Operation::turboshaft_TryCast_const_1024_c504d::<
                ShiftOp,
                { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
            >(op);
            if !shift.is_null() {
                if (*shift).kind == shift_op_kind::kRotateRight {
                    found_ror = true;
                }
            } else {
                let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                    WordBinopOp,
                    { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
                >(op);
                if !binop.is_null() {
                    if (*binop).kind == word_binop_op_kind::kBitwiseXor {
                        reachable_xors = reachable_xors.wrapping_add(1);
                    }
                }
            }
            let range_2 = Operation::inputs(op);
            for input in rt::values(range_2.begin(), range_2.end()) {
                <base_SmallVector_fb147<OpIndex, 32>>::base_push_back_T_935c9(worklist, input);
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_ror),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_i32_i32(
                &raw mut gtest_ar,
                c"reachable_xors".as_ptr(),
                c"8".as_ptr(),
                &raw const reachable_xors,
                &8,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_test_info_() {
    *MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3b70_742c3ef93b2f3b70);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceToWord32RorWithXorTreeMoreThan8Operands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                140,
            ),
            __Cr_unique_ptr_3b70_742c3ef93b2f3b70::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test,
                >::internal_new_a4659());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 7)), shift_op_kind::kShiftLeft, WordRepresentation::Word32());
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 25)), shift_op_kind::kShiftRightLogical, WordRepresentation::Word32());
        let mut curr = shl;
        for i in 0..8i32 {
            curr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, curr, V::<Word>::new_T::<WordWithBits<32>>(TestInstance::GetParameter::<WordWithBits<32>>(t, i + 1)), word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        }
        curr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, curr, shr, word_binop_op_kind::kBitwiseXor, WordRepresentation::Word32());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            curr.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_vtable {
        destroy: MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 9>);
        <base_SmallVector_fb147<RegisterRepresentation, 9>>::ctor::<{ base_kInlineSize_b9ba5 }>(reps);
        let _reps = rt::guard(reps);
        for _ in 0..9i32 {
            <base_SmallVector_fb147<RegisterRepresentation, 9>>::base_push_back_T_aa061(reps, rep32);
        }
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__a8742(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 9>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda {
                _empty: 0,
            },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let mut found_ror = false;
        let mut reachable_ors: i32 = 0;
        rt::local!(worklist, base_SmallVector_fb147<OpIndex, 32>);
        <base_SmallVector_fb147<OpIndex, 32>>::ctor::<{ base_kInlineSize_ac348 }>(worklist);
        let _worklist = rt::guard(worklist);
        let range_1 = Graph::AllOperationIndices(TestInstance::graph(test));
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let index = begin_1.op_deref();
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<ReturnOp>::turboshaft_opcode_127d9 }>(
                Graph::Get(TestInstance::graph(test), index),
            ) {
                <base_SmallVector_fb147<OpIndex, 32>>::base_push_back_T_935c9(
                    worklist,
                    *ReturnOp::return_values(Operation::Cast::<ReturnOp>(Graph::Get(TestInstance::graph(test), index)))
                        .op_index(0),
                );
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        let mut visited = unordered_set_OpIndex_hash_OpIndex::new();
        let _visited = rt::guard(&raw mut visited);
        while !<base_SmallVector_fb147<OpIndex, 32>>::empty(worklist) {
            let index = *<base_SmallVector_fb147<OpIndex, 32>>::back(worklist);
            <base_SmallVector_fb147<OpIndex, 32>>::base_pop_back_usize_7af63(worklist, 1);
            if !unordered_set_OpIndex_hash_OpIndex::__Cr_insert_OpIndex_ref_0a5bd(&raw mut visited, &raw const index)
                .second
            {
                continue;
            }
            let op = Graph::Get(TestInstance::graph(test), index) as *const Operation;
            let shift = Operation::turboshaft_TryCast_const_1024_c504d::<
                ShiftOp,
                { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
            >(op);
            if !shift.is_null() {
                if (*shift).kind == shift_op_kind::kRotateRight {
                    found_ror = true;
                }
            } else {
                let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                    WordBinopOp,
                    { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
                >(op);
                if !binop.is_null() {
                    if (*binop).kind == word_binop_op_kind::kBitwiseOr {
                        reachable_ors = reachable_ors.wrapping_add(1);
                    }
                }
            }
            let range_2 = Operation::inputs(op);
            for input in rt::values(range_2.begin(), range_2.end()) {
                <base_SmallVector_fb147<OpIndex, 32>>::base_push_back_T_935c9(worklist, input);
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_ror),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_ror".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_i32_i32(
                &raw mut gtest_ar,
                c"reachable_ors".as_ptr(),
                c"8".as_ptr(),
                &raw const reachable_ors,
                &8,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_test_info_() {
    *MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9082);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceToWord32RorWithOrTreeMoreThan8Operands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_9082::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test,
                >::internal_new_bc02f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let shl = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 7)), shift_op_kind::kShiftLeft, WordRepresentation::Word32());
        let shr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 25)), shift_op_kind::kShiftRightLogical, WordRepresentation::Word32());
        let mut curr = shl;
        for i in 0..8i32 {
            curr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, curr, V::<Word>::new_T::<WordWithBits<32>>(TestInstance::GetParameter::<WordWithBits<32>>(t, i + 1)), word_binop_op_kind::kBitwiseOr, WordRepresentation::Word32());
        }
        curr = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, curr, shr, word_binop_op_kind::kBitwiseOr, WordRepresentation::Word32());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            curr.base,
        );
    }
}

/// SupportedOperations is initialized by the Assembler constructor. These tests
/// query it before building their graph, so initialize it explicitly.
pub unsafe fn Word32ShiftIsSafe() -> bool {
    SupportedOperations::Initialize();
    SupportedOperations::word32_shift_is_safe()
}

/// A mask of the shift amount that the machine instruction applies anyway is
/// redundant and should be dropped, whether or not it is exactly 0x1f.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_vtable {
        destroy: MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A mask of the shift amount that the machine instruction applies anyway is
        // redundant and should be dropped, whether or not it is exactly 0x1f.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Word32ShiftIsSafe() {
            return;
        }
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 2>);
        <base_SmallVector_fb147<RegisterRepresentation, 2>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_be768 }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep32, rep32] as *const [RegisterRepresentation; 2] as *const RegisterRepresentation,
                __size_: 2,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        {
            let mut t_1 = rt::room!([u32; 3]);
            *(&raw mut t_1 as *mut u32) = 0x1f;
            *(&raw mut t_1 as *mut u32).add(1) = 0x3f;
            *(&raw mut t_1 as *mut u32).add(2) = 0xffffffff;
            let range_1 = initializer_list::<u32> { __begin_: &raw mut t_1 as *const u32, __size_: 3 };
            for mask in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(test, TestInstance);
                ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__c13f5(
                    test,
                    this as *mut ReducerTest,
                    base_VectorOf_T_256_5c07f::<RegisterRepresentation, 2>(reps)
                        .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
                    &MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda { mask },
                );
                let _test = rt::guard(test);
                TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
                let shift: *const ShiftOp = {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_2.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
                    TestInstance::GetCapturedAs::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(
                        test,
                        t_2.live(),
                    )
                };
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ShiftOp>(
                        &raw mut gtest_ar,
                        c"shift".as_ptr(),
                        c"nullptr".as_ptr(),
                        &raw const shift,
                        &std::ptr::null_mut::<rt::c_void>(),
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
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                                293,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_5.live(), a_4);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_4d841 },
                            { OpMaskT_WordBinopOp_ea70::turboshaft_value_4e65f },
                        >(Graph::Get(
                            TestInstance::graph(test),
                            ShiftOp::right(shift).base,
                        ))),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, basic_string<i8>);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(t_8.p(), TestPartResult::kNonFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), __size_: 81, _of: std::marker::PhantomData }, 296, <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"test.graph() .Get(shift->right()) .template Is<Opmask::kWord32BitwiseAnd>()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_9.live()
                            }));
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_test_info_() {
    *MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_61d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DropRedundantShiftAmountMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                272,
            ),
            unique_ptr_61d1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test,
                >::internal_new_4a94d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda {
    pub mask: u32,
}

impl MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let amount = TestInstance::GetParameter::<WordWithBits<32>>(t, 1);
        let masked = V::<WordWithBits<32>>::Cast_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(amount), V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_u32_5eaab(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, (*this).mask)), word_binop_op_kind::kBitwiseAnd, WordRepresentation::Word32()));
        {
            rt::temp!(t_1, basic_string<i8>);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, TestInstance::Capture_T::<Word>(t, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(masked), shift_op_kind::kShiftLeft, WordRepresentation::Word32()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }).base);
        }
    }
}

/// A mask that clears bits the machine would have honoured must be kept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_vtable {
        destroy: MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A mask that clears bits the machine would have honoured must be kept.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Word32ShiftIsSafe() {
            return;
        }
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 2>);
        <base_SmallVector_fb147<RegisterRepresentation, 2>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_be768 }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep32, rep32] as *const [RegisterRepresentation; 2] as *const RegisterRepresentation,
                __size_: 2,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__bef2e(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 2>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let shift: *const ShiftOp = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::GetCapturedAs::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(test, t_1.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ShiftOp>(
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
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_4d841 },
                    { OpMaskT_WordBinopOp_ea70::turboshaft_value_4e65f },
                >(Graph::Get(
                    TestInstance::graph(test),
                    ShiftOp::right(shift).base,
                ))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test.graph() .Get(shift->right()) .template Is<Opmask::kWord32BitwiseAnd>()".as_ptr(),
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

pub static MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_test_info_() {
    *MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_54a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeepNarrowingShiftAmountMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                301,
            ),
            unique_ptr_54a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test,
                >::internal_new_36d2d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let value = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let amount = TestInstance::GetParameter::<WordWithBits<32>>(t, 1);
        let masked = V::<WordWithBits<32>>::Cast_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_47a38(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(amount), V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, 0x0f)), word_binop_op_kind::kBitwiseAnd, WordRepresentation::Word32()));
        {
            rt::temp!(t_1, basic_string<i8>);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, TestInstance::Capture_T::<Word>(t, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_ca6e9(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(value), ConstOrV_Word32_u32::new_Word32(masked), shift_op_kind::kShiftLeft, WordRepresentation::Word32()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"shift".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }).base);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_vtable {
        destroy: MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tuple = OpIndex::new();
        let mut proj0 = OpIndex::new();
        let mut proj1 = OpIndex::new();
        let mut consumer = OpIndex::new();
        let rep32 = RegisterRepresentation::Word32();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 2>);
        <base_SmallVector_fb147<RegisterRepresentation, 2>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_be768 }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep32, rep32] as *const [RegisterRepresentation; 2] as *const RegisterRepresentation,
                __size_: 2,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__7986e(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 2>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda {
                tuple: &raw mut tuple,
                rep32: &raw const rep32,
                proj0: &raw mut proj0,
                proj1: &raw mut proj1,
                consumer: &raw mut consumer,
            },
        );
        let _test = rt::guard(test);
        let graph = TestInstance::graph(test) as *const Graph;
        let tuple_op = Graph::Get_const(graph, tuple);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<MakeTupleOp>::turboshaft_opcode_59994 },
                >(tuple_op)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        381,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tuple_op.Is<MakeTupleOp>()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0((*tuple_op).saturated_use_count.Is(0)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        382,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tuple_op.saturated_use_count.Is(0)".as_ptr(),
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
        let proj0_op = Graph::Get_const(graph, proj0);
        let proj1_op = Graph::Get_const(graph, proj1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ProjectionOp>::turboshaft_opcode_f33da },
                >(proj0_op)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        386,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj0_op.Is<ProjectionOp>()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<ProjectionOp>::turboshaft_opcode_f33da },
                >(proj1_op)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        387,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj1_op.Is<ProjectionOp>()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*proj0_op).saturated_use_count.Is(1)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj0_op.saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*proj1_op).saturated_use_count.Is(0)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        389,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"proj1_op.saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Operation::IsOnlyUserOf(
                    Graph::Get_const(graph, consumer),
                    proj0_op,
                    graph,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        390,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph.Get(consumer).IsOnlyUserOf(proj0_op, graph)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Verify UseMap ignores MakeTupleOp: unused projection has no uses, and used
        // projection has only consumer (not MakeTupleOp).
        rt::local!(use_map, UseMap);
        UseMap::ctor(use_map, graph, TestInstance::zone(test));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UseMap::uses(use_map, proj1).empty()),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"use_map.uses(proj1).empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        let proj0_uses = UseMap::uses(use_map, proj0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"proj0_uses.size()".as_ptr(),
                c"1u".as_ptr(),
                &proj0_uses.size(),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OpIndex_OpIndex(
                &raw mut gtest_ar,
                c"proj0_uses[0]".as_ptr(),
                c"consumer".as_ptr(),
                proj0_uses.op_index(0),
                &raw const consumer,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_test_info_() {
    *MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a61c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MakeTupleOpExcludedFromUseCountAndUseMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                328,
            ),
            unique_ptr_a61c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test,
                >::internal_new_5773f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda {
    pub tuple: *mut OpIndex,
    pub rep32: *const RegisterRepresentation,
    pub proj0: *mut OpIndex,
    pub proj1: *mut OpIndex,
    /// Adding the actual consumer leaves saturated_use_count at 1.
    pub consumer: *mut OpIndex,
}

impl MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let b = TestInstance::GetParameter::<WordWithBits<32>>(t, 1);
        let binop = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::OverflowCheckedBinop(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            V::<Word>::new_T::<WordWithBits<32>>(a),
            V::<Word>::new_T::<WordWithBits<32>>(b),
            overflow_checked_binop_op_kind::kSignedAdd,
            WordRepresentation::Word32(),
        );
        *(*this).tuple = binop.base;
        let p0 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_V_Tuple_Word_Word32::<Word, 0>(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            binop,
            *(*this).rep32,
        );
        let p1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_V_Tuple_Word_Word32::<
            WordWithBits<32>,
            1,
        >(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            binop,
            *(*this).rep32,
        );
        *(*this).proj0 = p0.base;
        *(*this).proj1 = p1.base;
        // MakeTupleOp itself must have 0 uses.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).tuple)).saturated_use_count.Is(0),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(tuple).saturated_use_count.Is(0)".as_ptr(),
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
        // Both projections should initially have 0 uses despite being bundled in
        // MakeTupleOp.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.Is(0),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(0)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).proj1)).saturated_use_count.Is(0),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        354,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj1).saturated_use_count.Is(0)".as_ptr(),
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
        // Adding a temporary consumer increments proj0's saturated_use_count to 1.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast(*(*this).proj0)), ConstOrV_Word32_u32::new_Word32(a));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.Is(1),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Removing the consumer decrements proj0's saturated_use_count back to 0.
        Graph::RemoveLast(TestInstance::graph(t));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.Is(0),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        362,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // Adding the actual consumer leaves saturated_use_count at 1.
        *(*this).consumer = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast(*(*this).proj0)), ConstOrV_Word32_u32::new_Word32(a)).base;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.Is(1),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        366,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Operation::IsOnlyUserOf(
                    Graph::Get(TestInstance::graph(t), *(*this).consumer),
                    Graph::Get(TestInstance::graph(t), *(*this).proj0),
                    TestInstance::graph(t),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        368,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(consumer).IsOnlyUserOf(t.graph().Get(proj0), t.graph())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Adding and removing a MakeTupleOp leaves proj0's saturated_use_count
        // unchanged at 1.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_MakeTuple_OpIndex_OpIndex_e9f1a(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            *(*this).proj0,
            *(*this).proj1,
        );
        Graph::RemoveLast(TestInstance::graph(t));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Graph::Get(TestInstance::graph(t), *(*this).proj0)).saturated_use_count.Is(1),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.graph().Get(proj0).saturated_use_count.Is(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            *(*this).consumer,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_vtable {
        destroy: MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep64 = RegisterRepresentation::Word64();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 3>);
        <base_SmallVector_fb147<RegisterRepresentation, 3>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_c63ae }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep64, rep64, rep64] as *const [RegisterRepresentation; 3] as *const RegisterRepresentation,
                __size_: 3,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__efe58(
            test,
            this as *mut ReducerTest,
            base_VectorOf_T_256_5c07f::<RegisterRepresentation, 3>(reps)
                .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
            &MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let mut found_add3 = false;
        let range_1 = Graph::AllOperationIndices(TestInstance::graph(test));
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let index = begin_1.op_deref();
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Word64Add3Op>::turboshaft_opcode_01726 }>(
                Graph::Get(TestInstance::graph(test), index),
            ) {
                found_add3 = true;
                break;
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_add3),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        431,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_add3".as_ptr(),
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
    }
}

pub static MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_test_info_() {
    *MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceNestedWord64Add128ToWord64Add3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                404,
            ),
            unique_ptr_a2fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test,
                >::internal_new_4c314());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let a = TestInstance::GetParameter::<WordWithBits<64>>(t, 0);
        let b = TestInstance::GetParameter::<WordWithBits<64>>(t, 1);
        let c = TestInstance::GetParameter::<WordWithBits<64>>(t, 2);
        let zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word64Constant_usize_0880b(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            0,
        );
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Add128_V_Word64_V_Word64_V_Word64_V_Word64_29811(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, a, zero, b, zero);
        let add1_low = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_V_Word64Pair::<0>(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            add1,
        );
        let add1_high = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_V_Word64Pair::<1>(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            add1,
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Add128_V_Word64_V_Word64_V_Word64_V_Word64_29811(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, add1_low, add1_high, c, zero);
        let sum = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_V_Word64Pair::<0>(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            add2,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            sum.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_vtable {
        destroy: MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Word32
            let rep32 = RegisterRepresentation::Word32();
            rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 1>);
            <base_SmallVector_fb147<RegisterRepresentation, 1>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_d423a }>(
                reps,
                initializer_list::<RegisterRepresentation> {
                    __begin_: &[rep32] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation,
                    __size_: 1,
                },
                rt::zeroed!(allocator<RegisterRepresentation>),
            );
            let _reps = rt::guard(reps);
            {
                let mut t_1 = rt::room!([ComparisonOp_Kind; 2]);
                *(&raw mut t_1 as *mut ComparisonOp_Kind) = comparison_op_kind::kSignedLessThanOrEqual;
                *(&raw mut t_1 as *mut ComparisonOp_Kind).add(1) = comparison_op_kind::kUnsignedLessThanOrEqual;
                let range_1 = initializer_list::<u8> { __begin_: &raw mut t_1 as *const ComparisonOp_Kind, __size_: 2 };
                for kind in rt::values(range_1.begin(), range_1.end()) {
                    rt::local!(test, TestInstance);
                    ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d777d(test, this as *mut ReducerTest, base_VectorOf_T_256_5c07f::<RegisterRepresentation, 1>(reps).to_Vector_const_RegisterRepresentation_RegisterRepresentation(), &MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443 { kind });
                    let _test = rt::guard(test);
                    TestInstance::Run_MachineOptimizationReducer(
                        test,
                        FlagValues::turboshaft_trace_reduction.to_bool(),
                    );
                    let ret_ = Operation::turboshaft_TryCast_1029_2b969::<
                        ReturnOp,
                        { OperationT::<ReturnOp>::turboshaft_opcode_127d9 },
                    >(Graph::Get(
                        TestInstance::graph(test),
                        Graph::LastOperation(TestInstance::graph(test)),
                    )) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ReturnOp>(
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
                                rt::temp!(t_4, AssertHelper);
                                Message::ctor(t_2.p());
                                let a_3 = t_2.live() as *const Message;
                                AssertHelper::ctor(t_4.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 455, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_4.live(), a_3);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_5, Message);
                                rt::temp!(t_7, AssertHelper);
                                Message::ctor(t_5.p());
                                let a_6 = t_5.live() as *const Message;
                                AssertHelper::ctor(t_7.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 456, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_7.live(), a_6);
                            }
                            return;
                        }
                    }
                    let constant = Operation::turboshaft_TryCast_1029_2b969::<ConstantOp, { opcode_ }>(Graph::Get(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).op_index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_8, Message);
                                rt::temp!(t_10, AssertHelper);
                                Message::ctor(t_8.p());
                                let a_9 = t_8.live() as *const Message;
                                AssertHelper::ctor(t_10.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 461, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_10.live(), a_9);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &constant_op_kind::kWord32,
                        );
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_11, Message);
                                rt::temp!(t_13, AssertHelper);
                                Message::ctor(t_11.p());
                                let a_12 = t_11.live() as *const Message;
                                AssertHelper::ctor(t_13.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 462, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_13.live(), a_12);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u32_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"1u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &1,
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_14, Message);
                                rt::temp!(t_16, AssertHelper);
                                Message::ctor(t_14.p());
                                let a_15 = t_14.live() as *const Message;
                                AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 463, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_16.live(), a_15);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::CountOp(test, opcode::kComparison),
                            &0,
                        );
                        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_17, Message);
                                rt::temp!(t_19, AssertHelper);
                                Message::ctor(t_17.p());
                                let a_18 = t_17.live() as *const Message;
                                AssertHelper::ctor(t_19.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 464, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_19.live(), a_18);
                            }
                        }
                    }
                }
            }
        }
        {
            // Word64
            let rep64 = RegisterRepresentation::Word64();
            rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 1>);
            <base_SmallVector_fb147<RegisterRepresentation, 1>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_d423a }>(
                reps,
                initializer_list::<RegisterRepresentation> {
                    __begin_: &[rep64] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation,
                    __size_: 1,
                },
                rt::zeroed!(allocator<RegisterRepresentation>),
            );
            let _reps_2 = rt::guard(reps);
            {
                let mut t_20 = rt::room!([ComparisonOp_Kind; 2]);
                *(&raw mut t_20 as *mut ComparisonOp_Kind) = comparison_op_kind::kSignedLessThanOrEqual;
                *(&raw mut t_20 as *mut ComparisonOp_Kind).add(1) = comparison_op_kind::kUnsignedLessThanOrEqual;
                let range_2 =
                    initializer_list::<u8> { __begin_: &raw mut t_20 as *const ComparisonOp_Kind, __size_: 2 };
                for kind in rt::values(range_2.begin(), range_2.end()) {
                    rt::local!(test, TestInstance);
                    ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d7c7d(test, this as *mut ReducerTest, base_VectorOf_T_256_5c07f::<RegisterRepresentation, 1>(reps).to_Vector_const_RegisterRepresentation_RegisterRepresentation(), &MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474 { kind });
                    let _test_2 = rt::guard(test);
                    TestInstance::Run_MachineOptimizationReducer(
                        test,
                        FlagValues::turboshaft_trace_reduction.to_bool(),
                    );
                    let ret_ = Operation::turboshaft_TryCast_1029_2b969::<
                        ReturnOp,
                        { OperationT::<ReturnOp>::turboshaft_opcode_127d9 },
                    >(Graph::Get(
                        TestInstance::graph(test),
                        Graph::LastOperation(TestInstance::graph(test)),
                    )) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ReturnOp>(
                            &raw mut gtest_ar,
                            c"ret".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const ret_,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_21, Message);
                                rt::temp!(t_23, AssertHelper);
                                Message::ctor(t_21.p());
                                let a_22 = t_21.live() as *const Message;
                                AssertHelper::ctor(t_23.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 486, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_23.live(), a_22);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_24, Message);
                                rt::temp!(t_26, AssertHelper);
                                Message::ctor(t_24.p());
                                let a_25 = t_24.live() as *const Message;
                                AssertHelper::ctor(t_26.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 487, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_26.live(), a_25);
                            }
                            return;
                        }
                    }
                    let constant = Operation::turboshaft_TryCast_1029_2b969::<ConstantOp, { opcode_ }>(Graph::Get(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).op_index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_27, Message);
                                rt::temp!(t_29, AssertHelper);
                                Message::ctor(t_27.p());
                                let a_28 = t_27.live() as *const Message;
                                AssertHelper::ctor(t_29.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 492, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_29.live(), a_28);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &constant_op_kind::kWord32,
                        );
                        let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_30, Message);
                                rt::temp!(t_32, AssertHelper);
                                Message::ctor(t_30.p());
                                let a_31 = t_30.live() as *const Message;
                                AssertHelper::ctor(t_32.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 493, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_32.live(), a_31);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u32_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"1u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &1,
                        );
                        let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_33, Message);
                                rt::temp!(t_35, AssertHelper);
                                Message::ctor(t_33.p());
                                let a_34 = t_33.live() as *const Message;
                                AssertHelper::ctor(t_35.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 494, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_35.live(), a_34);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::CountOp(test, opcode::kComparison),
                            &0,
                        );
                        let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_36, Message);
                                rt::temp!(t_38, AssertHelper);
                                Message::ctor(t_36.p());
                                let a_37 = t_36.live() as *const Message;
                                AssertHelper::ctor(t_38.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 495, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_38.live(), a_37);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_test_info_() {
    *MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_52bd_06cc6e73241452bd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelfComparisonLessThanOrEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                435,
            ),
            __Cr_unique_ptr_52bd_06cc6e73241452bd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test,
                >::internal_new_e0289());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443 {
    pub kind: ComparisonOp_Kind,
}

impl MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_e2120(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, x.base, x.base, (*this).kind, RegisterRepresentation::Word32());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            cmp.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474 {
    pub kind: ComparisonOp_Kind,
}

impl MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::GetParameter::<WordWithBits<64>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_e2120(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, x.base, x.base, (*this).kind, RegisterRepresentation::Word64());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            cmp.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThan_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThan_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThan_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThan_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThan_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThan_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_SelfComparisonLessThan_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_SelfComparisonLessThan_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_SelfComparisonLessThan_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_SelfComparisonLessThan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_SelfComparisonLessThan_Test_vtable {
        destroy: MachineOptimizationReducerTest_SelfComparisonLessThan_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_SelfComparisonLessThan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_SelfComparisonLessThan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_SelfComparisonLessThan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_SelfComparisonLessThan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Word32
            let rep32 = RegisterRepresentation::Word32();
            rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 1>);
            <base_SmallVector_fb147<RegisterRepresentation, 1>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_d423a }>(
                reps,
                initializer_list::<RegisterRepresentation> {
                    __begin_: &[rep32] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation,
                    __size_: 1,
                },
                rt::zeroed!(allocator<RegisterRepresentation>),
            );
            let _reps = rt::guard(reps);
            {
                let mut t_1 = rt::room!([ComparisonOp_Kind; 2]);
                *(&raw mut t_1 as *mut ComparisonOp_Kind) = comparison_op_kind::kSignedLessThan;
                *(&raw mut t_1 as *mut ComparisonOp_Kind).add(1) = comparison_op_kind::kUnsignedLessThan;
                let range_1 = initializer_list::<u8> { __begin_: &raw mut t_1 as *const ComparisonOp_Kind, __size_: 2 };
                for kind in rt::values(range_1.begin(), range_1.end()) {
                    rt::local!(test, TestInstance);
                    ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__5df87(test, this as *mut ReducerTest, base_VectorOf_T_256_5c07f::<RegisterRepresentation, 1>(reps).to_Vector_const_RegisterRepresentation_RegisterRepresentation(), &MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507 { kind });
                    let _test = rt::guard(test);
                    TestInstance::Run_MachineOptimizationReducer(
                        test,
                        FlagValues::turboshaft_trace_reduction.to_bool(),
                    );
                    let ret_ = Operation::turboshaft_TryCast_1029_2b969::<
                        ReturnOp,
                        { OperationT::<ReturnOp>::turboshaft_opcode_127d9 },
                    >(Graph::Get(
                        TestInstance::graph(test),
                        Graph::LastOperation(TestInstance::graph(test)),
                    )) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ReturnOp>(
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
                                rt::temp!(t_4, AssertHelper);
                                Message::ctor(t_2.p());
                                let a_3 = t_2.live() as *const Message;
                                AssertHelper::ctor(t_4.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 519, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_4.live(), a_3);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_5, Message);
                                rt::temp!(t_7, AssertHelper);
                                Message::ctor(t_5.p());
                                let a_6 = t_5.live() as *const Message;
                                AssertHelper::ctor(t_7.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 520, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_7.live(), a_6);
                            }
                            return;
                        }
                    }
                    let constant = Operation::turboshaft_TryCast_1029_2b969::<ConstantOp, { opcode_ }>(Graph::Get(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).op_index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_8, Message);
                                rt::temp!(t_10, AssertHelper);
                                Message::ctor(t_8.p());
                                let a_9 = t_8.live() as *const Message;
                                AssertHelper::ctor(t_10.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 525, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_10.live(), a_9);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &constant_op_kind::kWord32,
                        );
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_11, Message);
                                rt::temp!(t_13, AssertHelper);
                                Message::ctor(t_11.p());
                                let a_12 = t_11.live() as *const Message;
                                AssertHelper::ctor(t_13.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 526, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_13.live(), a_12);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u32_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"0u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &0,
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_14, Message);
                                rt::temp!(t_16, AssertHelper);
                                Message::ctor(t_14.p());
                                let a_15 = t_14.live() as *const Message;
                                AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 527, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_16.live(), a_15);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::CountOp(test, opcode::kComparison),
                            &0,
                        );
                        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_17, Message);
                                rt::temp!(t_19, AssertHelper);
                                Message::ctor(t_17.p());
                                let a_18 = t_17.live() as *const Message;
                                AssertHelper::ctor(t_19.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 528, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_19.live(), a_18);
                            }
                        }
                    }
                }
            }
        }
        {
            // Word64
            let rep64 = RegisterRepresentation::Word64();
            rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 1>);
            <base_SmallVector_fb147<RegisterRepresentation, 1>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_d423a }>(
                reps,
                initializer_list::<RegisterRepresentation> {
                    __begin_: &[rep64] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation,
                    __size_: 1,
                },
                rt::zeroed!(allocator<RegisterRepresentation>),
            );
            let _reps_2 = rt::guard(reps);
            {
                let mut t_20 = rt::room!([ComparisonOp_Kind; 2]);
                *(&raw mut t_20 as *mut ComparisonOp_Kind) = comparison_op_kind::kSignedLessThan;
                *(&raw mut t_20 as *mut ComparisonOp_Kind).add(1) = comparison_op_kind::kUnsignedLessThan;
                let range_2 =
                    initializer_list::<u8> { __begin_: &raw mut t_20 as *const ComparisonOp_Kind, __size_: 2 };
                for kind in rt::values(range_2.begin(), range_2.end()) {
                    rt::local!(test, TestInstance);
                    ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__3d02b(test, this as *mut ReducerTest, base_VectorOf_T_256_5c07f::<RegisterRepresentation, 1>(reps).to_Vector_const_RegisterRepresentation_RegisterRepresentation(), &MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537 { kind });
                    let _test_2 = rt::guard(test);
                    TestInstance::Run_MachineOptimizationReducer(
                        test,
                        FlagValues::turboshaft_trace_reduction.to_bool(),
                    );
                    let ret_ = Operation::turboshaft_TryCast_1029_2b969::<
                        ReturnOp,
                        { OperationT::<ReturnOp>::turboshaft_opcode_127d9 },
                    >(Graph::Get(
                        TestInstance::graph(test),
                        Graph::LastOperation(TestInstance::graph(test)),
                    )) as *const ReturnOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ReturnOp>(
                            &raw mut gtest_ar,
                            c"ret".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const ret_,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_21, Message);
                                rt::temp!(t_23, AssertHelper);
                                Message::ctor(t_21.p());
                                let a_22 = t_21.live() as *const Message;
                                AssertHelper::ctor(t_23.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 549, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_23.live(), a_22);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"ret->return_values().size()".as_ptr(),
                            c"1u".as_ptr(),
                            &ReturnOp::return_values(ret_).size(),
                            &1,
                        );
                        let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_24, Message);
                                rt::temp!(t_26, AssertHelper);
                                Message::ctor(t_24.p());
                                let a_25 = t_24.live() as *const Message;
                                AssertHelper::ctor(t_26.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 550, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_26.live(), a_25);
                            }
                            return;
                        }
                    }
                    let constant = Operation::turboshaft_TryCast_1029_2b969::<ConstantOp, { opcode_ }>(Graph::Get(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).op_index(0),
                    )) as *const ConstantOp;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ConstantOp>(
                            &raw mut gtest_ar,
                            c"constant".as_ptr(),
                            c"nullptr".as_ptr(),
                            &raw const constant,
                            &std::ptr::null_mut::<rt::c_void>(),
                        );
                        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_27, Message);
                                rt::temp!(t_29, AssertHelper);
                                Message::ctor(t_27.p());
                                let a_28 = t_27.live() as *const Message;
                                AssertHelper::ctor(t_29.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 555, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_29.live(), a_28);
                            }
                            return;
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                            &raw mut gtest_ar,
                            c"constant->kind".as_ptr(),
                            c"ConstantOp::Kind::kWord32".as_ptr(),
                            &raw const (*constant).kind,
                            &constant_op_kind::kWord32,
                        );
                        let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_30, Message);
                                rt::temp!(t_32, AssertHelper);
                                Message::ctor(t_30.p());
                                let a_31 = t_30.live() as *const Message;
                                AssertHelper::ctor(t_32.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 556, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_32.live(), a_31);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u32_u32(
                            &raw mut gtest_ar,
                            c"constant->word32()".as_ptr(),
                            c"0u".as_ptr(),
                            &ConstantOp::word32(constant),
                            &0,
                        );
                        let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_33, Message);
                                rt::temp!(t_35, AssertHelper);
                                Message::ctor(t_33.p());
                                let a_34 = t_33.live() as *const Message;
                                AssertHelper::ctor(t_35.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 557, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_35.live(), a_34);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_u32(
                            &raw mut gtest_ar,
                            c"test.CountOp(Opcode::kComparison)".as_ptr(),
                            c"0u".as_ptr(),
                            &TestInstance::CountOp(test, opcode::kComparison),
                            &0,
                        );
                        let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_36, Message);
                                rt::temp!(t_38, AssertHelper);
                                Message::ctor(t_36.p());
                                let a_37 = t_36.live() as *const Message;
                                AssertHelper::ctor(t_38.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(), 558, AssertionResult::failure_message(&raw const gtest_ar));
                                AssertHelper::op_assign(t_38.live(), a_37);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_SelfComparisonLessThan_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_SelfComparisonLessThan_Test_test_info_() {
    *MachineOptimizationReducerTest_SelfComparisonLessThan_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fdde);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelfComparisonLessThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                500,
            ),
            unique_ptr_fdde::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_SelfComparisonLessThan_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_SelfComparisonLessThan_Test,
                >::internal_new_8a02a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_SelfComparisonLessThan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507 {
    pub kind: ComparisonOp_Kind,
}

impl MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::GetParameter::<WordWithBits<32>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_e2120(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, x.base, x.base, (*this).kind, RegisterRepresentation::Word32());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            cmp.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537 {
    pub kind: ComparisonOp_Kind,
}

impl MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::GetParameter::<WordWithBits<64>>(t, 0);
        let cmp = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_e2120(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, x.base, x.base, (*this).kind, RegisterRepresentation::Word64());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            cmp.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_vtable {
    pub destroy: unsafe fn(*mut MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test),
    pub delete: unsafe fn(*mut MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test),
    pub SetUp: unsafe fn(*mut MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test),
    pub TearDown: unsafe fn(*mut MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test),
    pub TestBody: unsafe fn(*mut MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test),
    pub Setup: unsafe fn(
        *mut MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_VTABLE: rt::Const<(
    rt::VTable<MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_vtable {
        destroy: MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test::dtor,
        delete: |p0| unsafe {
            MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let rep_f64 = RegisterRepresentation::Float64();
        rt::local!(reps, base_SmallVector_fb147<RegisterRepresentation, 1>);
        <base_SmallVector_fb147<RegisterRepresentation, 1>>::base_ctor_T_T_73ca7::<{ base_kInlineSize_d423a }>(
            reps,
            initializer_list::<RegisterRepresentation> {
                __begin_: &[rep_f64] as *const [RegisterRepresentation; 1] as *const RegisterRepresentation,
                __size_: 1,
            },
            rt::zeroed!(allocator<RegisterRepresentation>),
        );
        let _reps = rt::guard(reps);
        // ReversibleFloat64ToInt64 excludes -0, so converting back to Float64 folds
        // to the original input parameter.
        {
            rt::local!(test, TestInstance);
            ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__e1479(
                test,
                this as *mut ReducerTest,
                base_VectorOf_T_256_5c07f::<RegisterRepresentation, 1>(reps)
                    .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
                &MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570 {
                    _empty: 0,
                },
            );
            let _test = rt::guard(test);
            TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
            let ret_ = Operation::turboshaft_TryCast_1029_2b969::<
                ReturnOp,
                { OperationT::<ReturnOp>::turboshaft_opcode_127d9 },
            >(Graph::Get(
                TestInstance::graph(test),
                Graph::LastOperation(TestInstance::graph(test)),
            )) as *const ReturnOp;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ReturnOp>(
                    &raw mut gtest_ar,
                    c"ret".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const ret_,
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
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            580,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"ret->return_values().size()".as_ptr(),
                    c"1u".as_ptr(),
                    &ReturnOp::return_values(ret_).size(),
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
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            581,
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
                        { OperationT::<ParameterOp>::turboshaft_opcode_89d2a },
                    >(Graph::Get(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).op_index(0),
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
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                        .as_ptr(),
                                __size_: 81,
                                _of: std::marker::PhantomData,
                            },
                            582,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_10.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.graph().Get(ret->return_values()[0]).Is<ParameterOp>()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_10.live()
                            }),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        // TruncateFloat64ToInt64OverflowUndefined maps -0 to 0, so converting back to
        // Float64 must not fold to the original input.
        {
            rt::local!(test, TestInstance);
            ReducerTest::turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__a4705(
                test,
                this as *mut ReducerTest,
                base_VectorOf_T_256_5c07f::<RegisterRepresentation, 1>(reps)
                    .to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
                &MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588 {
                    _empty: 0,
                },
            );
            let _test_2 = rt::guard(test);
            TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
            let ret_ = Operation::turboshaft_TryCast_1029_2b969::<
                ReturnOp,
                { OperationT::<ReturnOp>::turboshaft_opcode_127d9 },
            >(Graph::Get(
                TestInstance::graph(test),
                Graph::LastOperation(TestInstance::graph(test)),
            )) as *const ReturnOp;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b::<ReturnOp>(
                    &raw mut gtest_ar,
                    c"ret".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const ret_,
                    &std::ptr::null_mut::<rt::c_void>(),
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
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            598,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"ret->return_values().size()".as_ptr(),
                    c"1u".as_ptr(),
                    &ReturnOp::return_values(ret_).size(),
                    &1,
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
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                .as_ptr(),
                            599,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_d8ecd::<
                        { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a },
                    >(Graph::Get(
                        TestInstance::graph(test),
                        *ReturnOp::return_values(ret_).op_index(0),
                    ))),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, basic_string<i8>);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc"
                                        .as_ptr(),
                                __size_: 81,
                                _of: std::marker::PhantomData,
                            },
                            600,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"test.graph().Get(ret->return_values()[0]).Is<ChangeOp>()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
        }
    }
}

pub static MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_test_info_() {
    *MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6923);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MachineOptimizationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64ToInt64ToFloat64Reversibility".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                563,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/machine-optimization-reducer-unittest.cc".as_ptr(),
                563,
            ),
            unique_ptr_6923::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test>,
                >(TestFactoryImpl::<
                    MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test,
                >::internal_new_57c88());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570 {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::GetParameter::<FloatWithBits<64>>(t, 0);
        let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ReversibleFloat64ToInt64_ConstOrV_Float64_f64_24fcb(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Float64_f64::new_Float64(x));
        let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ReversibleInt64ToFloat64_ConstOrV_Word64_usize_7a33f(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            f64_.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588 {
    pub _empty: u8,
}

impl MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588 {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, t: *mut TestInstance) {
        let x = TestInstance::GetParameter::<FloatWithBits<64>>(t, 0);
        let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_TruncateFloat64ToInt64OverflowUndefined_ConstOrV_Float64_f64_b9b71(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Float64_f64::new_Float64(x));
        let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ReversibleInt64ToFloat64_ConstOrV_Word64_usize_7a33f(&raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::Asm(t)).base_VariableReducer_c677.base.base.base.base,
            f64_.base,
        );
    }
}
