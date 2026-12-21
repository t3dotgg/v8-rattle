// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use crate::lib::span::span;
use crate::src::base::vector::Vector;
use rt::{Place as _, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "tests")]
use crate::test_::common::c_signature::CSignature;
#[cfg(feature = "tests")]
use crate::test_::common::value_helper::ValueHelper;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrTurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic1Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic2Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic1Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic2Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic1Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic2Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic1Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic2Test,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest,
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    CompareWrapper, IntBinopWrapper, RawMachineAssemblerTester, TurboshaftBinop, TurboshaftComparison,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::compiler::turboshaft_compare_combine_unittest::{
    NUM_COMPARES_1, NUM_COMPARES_2, NUM_COMPARES_3, NUM_INPUTS, combine_compare_logic3_one_combine_compare_word32,
    combine_compare_logic3_one_combine_compare_word64, combine_compare_logic3_thirty_two_combine_compare_word32,
    combine_compare_logic3_thirty_two_combine_compare_word64, combine_compare_logic3_zero_combine_compare_word32,
    combine_compare_logic3_zero_combine_compare_word64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_eq, unreachable};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::BranchHint;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{ConstOrV, Float32, Float64, OpIndex, V, Word32};
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::simulator::{CallWith4Args, GeneratedCode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::HandleScope;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::call_tester::{FromAddress_2, VerifyParams_2};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

#[cfg(feature = "unittests")]
pub static LOGIC_OPCODES: rt::Const<[TurboshaftBinop; 2]> =
    rt::Const::new([TurboshaftBinop::Word32BitwiseAnd, TurboshaftBinop::Word32BitwiseOr]);

#[cfg(feature = "unittests")]
pub static INT32_CMP_OPCODES: rt::Const<array<TurboshaftComparison, 6>> =
    rt::Const::new(array::<TurboshaftComparison, 6> {
        __elems: [
            TurboshaftComparison::TaggedEqual,
            TurboshaftComparison::Word32Equal,
            TurboshaftComparison::Int32LessThan,
            TurboshaftComparison::Int32LessThanOrEqual,
            TurboshaftComparison::Uint32LessThan,
            TurboshaftComparison::Uint32LessThanOrEqual,
        ],
    });

#[cfg(feature = "unittests")]
pub static INT64_CMP_OPCODES: rt::Const<array<TurboshaftComparison, 5>> =
    rt::Const::new(array::<TurboshaftComparison, 5> {
        __elems: [
            TurboshaftComparison::Word64Equal,
            TurboshaftComparison::Int64LessThan,
            TurboshaftComparison::Int64LessThanOrEqual,
            TurboshaftComparison::Uint64LessThan,
            TurboshaftComparison::Uint64LessThanOrEqual,
        ],
    });

#[cfg(feature = "unittests")]
pub static FLOAT32_CMP_OPCODES: rt::Const<array<TurboshaftComparison, 3>> =
    rt::Const::new(array::<TurboshaftComparison, 3> {
        __elems: [
            TurboshaftComparison::Float32Equal,
            TurboshaftComparison::Float32LessThan,
            TurboshaftComparison::Float32LessThanOrEqual,
        ],
    });

#[cfg(feature = "unittests")]
pub static FLOAT64_CMP_OPCODES: rt::Const<array<TurboshaftComparison, 3>> =
    rt::Const::new(array::<TurboshaftComparison, 3> {
        __elems: [
            TurboshaftComparison::Float64Equal,
            TurboshaftComparison::Float64LessThan,
            TurboshaftComparison::Float64LessThanOrEqual,
        ],
    });

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphShape {
    Balanced,
    Unbalanced,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvertPattern {
    NoInvert,
    InvertCompare,
    InvertLogic,
    InvertCompareAndLogic,
    InvertCompareDouble,
    InvertLogicDouble,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BranchPattern {
    None,
    Direct,
    EqualZero,
    NotEqualZero,
}

pub static GRAPH_SHAPES: rt::Const<[GraphShape; 2]> = rt::Const::new([GraphShape::Balanced, GraphShape::Unbalanced]);

pub static INVERT_PATTERNS: rt::Const<[InvertPattern; 6]> = rt::Const::new([
    InvertPattern::NoInvert,
    InvertPattern::InvertCompare,
    InvertPattern::InvertLogic,
    InvertPattern::InvertCompareAndLogic,
    InvertPattern::InvertCompareDouble,
    InvertPattern::InvertLogicDouble,
]);

pub static BRANCH_PATTERNS: rt::Const<[BranchPattern; 4]> =
    rt::Const::new([BranchPattern::None, BranchPattern::Direct, BranchPattern::EqualZero, BranchPattern::NotEqualZero]);

/// These are shorter versions of ValueHelper::uint32_vector() and
/// ValueHelper::uint64_vector() (which are used by FOR_UINT32_INPUTS and
/// FOR_UINT64_INPUTS).
pub static UINT32_TEST_ARRAY: rt::Const<[u32; 13]> = rt::Const::new([
    0, 1, 0xFFFFFFFF, 0x1B09788B, 5, 8, 0x273A798E, 0x56123761, 0xFFFFFFFD, 0x001FFFFF, 0x0007FFFF, 0x7FC00000,
    0x7F876543,
]);

pub static UINT32_TEST_VECTOR: rt::Const<Vector<u32>> = rt::Const::new(Vector::<u32> {
    span: span::<u32> { __data: UINT32_TEST_ARRAY.p().cast(), __size: rt::len(UINT32_TEST_ARRAY.p()) },
});

pub static UINT64_TEST_ARRAY: rt::Const<[usize; 16]> = rt::Const::new([
    0,
    1,
    0xFFFFFFFF,
    0x1B09788B,
    8,
    0xFFFFFFFFFFFFFFFF,
    0xFFFFFFFFFFFFFFFE,
    0x0000000100000000,
    0x1B09788B00000000,
    0x273A798E187937A3,
    0xECE3AF835495A16B,
    0x80000000EEEEEEEE,
    0x007FFFFFDDDDDDDD,
    0x8000000000000000,
    0x7FF8000000000000,
    0x7FF7654321FEDCBA,
]);

pub static UINT64_TEST_VECTOR: rt::Const<Vector<usize>> = rt::Const::new(Vector::<usize> {
    span: span::<usize> { __data: UINT64_TEST_ARRAY.p().cast(), __size: rt::len(UINT64_TEST_ARRAY.p()) },
});

pub static FLOAT32_TEST_ARRAY: rt::Const<[f32; 16]> = rt::Const::new([
    -9.223372e18,
    -1.45381e10,
    -2.147484e09,
    -2.1474836e09,
    -2.1474835e09,
    -1.3956e09,
    -1.0,
    -0.0,
    0.0,
    1.0,
    2.1474836e09,
    2.147484e09,
    4.2949673e09,
    f32::INFINITY,
    f32::NAN,
    f32::from_bits(0xFFC00000),
]);

pub static FLOAT32_TEST_VECTOR: rt::Const<Vector<f32>> = rt::Const::new(Vector::<f32> {
    span: span::<f32> { __data: FLOAT32_TEST_ARRAY.p().cast(), __size: rt::len(FLOAT32_TEST_ARRAY.p()) },
});

pub static FLOAT64_TEST_ARRAY: rt::Const<[f64; 15]> = rt::Const::new([
    -9223372036854775808.0,
    -1.0,
    -0.5,
    -0.0,
    0.0,
    3e-88,
    0.5,
    1.0,
    9223372036854775808.0,
    9223373136366403584.0,
    18446744073709551616.0,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    f64::from_bits(0xFFF8000000000000),
]);

pub static FLOAT64_TEST_VECTOR: rt::Const<Vector<f64>> = rt::Const::new(Vector::<f64> {
    span: span::<f64> { __data: FLOAT64_TEST_ARRAY.p().cast(), __size: rt::len(FLOAT64_TEST_ARRAY.p()) },
});

// Given GRAPH_SHAPES and INVERT_PATTERNS, defined above, the graphs produced by
// the test framework, with four compares, are illustrated below. In the cases
// where we insert a branch, this takes the final logic node as the input.

// Balanced - NoInvert
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           ---------> logic <--------

// Balanced - InvertCompare
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           |                         |
//           ---------> logic <--------

// Balanced - InvertCompareDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           |                         |
//           ---------> logic <--------

// Balanced - InvertLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           ---------> logic <--------

// Balanced - InvertLogicDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           |                         |
//          not                        |
//           ---------> logic <--------

// Balanced - InvertCompareAndLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           ---------> logic <--------

// Unbalanced - NoInvert
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//            --------> logic <--             |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertCompare
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//            --------> logic <--             |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertCompareDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//            --------> logic <--             |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//          not                  |            |
//            --------> logic <--             |
//                        |                   |
//                       not                  |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertLogicDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//          not                  |            |
//           |                   |            |
//          not                  |            |
//            --------> logic <--             |
//                        |                   |
//                       not                  |
//                        |                   |
//                       not                  |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertCompareAndLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//          not                  |            |
//            --------> logic <--             |
//                        |                   |
//                       not                  |
//                        |                   |
//                         -----> logic <-----

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares<const NUM_LOGIC: u32, CompareType, const N: usize, const M: usize> {
    pub vptr: Ptr<rt::Table>,
    pub m: Ptr<RawMachineAssemblerTester<u32>>,
    pub graph_shape: GraphShape,
    pub invert_pattern: InvertPattern,
    pub branch_pattern: BranchPattern,
    pub blocka: Ptr<Block>,
    pub blockb: Ptr<Block>,
    pub logic_ops: array<TurboshaftBinop, N>,
    pub compare_ops: array<TurboshaftComparison, M>,
    pub _of: PhantomData<CompareType>,
}

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, CompareType: Copy, const N: usize, const M: usize>
    CombineCompares<NUM_LOGIC, CompareType, N, M>
{
    #[inline]
    pub unsafe fn generate_return(&self, combine: V<Word32>) {
        if matches!(self.branch_pattern(), BranchPattern::None) {
            self.m_().base_assembler.base_reducer_stack.return_(combine.base);
        } else {
            self.m().blocka = self.m_().base_assembler.new_block();
            self.m().blockb = self.m_().base_assembler.new_block();
            if matches!(self.branch_pattern(), BranchPattern::Direct) {
                self.m_().base_assembler.base_reducer_stack.branch_word32(
                    combine,
                    self.blocka(),
                    self.blockb(),
                    BranchHint::None,
                );
            } else if matches!(self.branch_pattern(), BranchPattern::EqualZero) {
                self.m_().base_assembler.base_reducer_stack.branch_word32(
                    self.m_().base_assembler.base_reducer_stack.word32_equal(
                        ConstOrV::from_v(combine),
                        ConstOrV::from_v(self.m_().base_assembler.base_reducer_stack.word32_constant_i32(0)),
                    ),
                    self.blocka(),
                    self.blockb(),
                    BranchHint::None,
                );
            } else {
                let cond = self.make_not(self.m_().base_assembler.base_reducer_stack.word32_equal(
                    ConstOrV::from_v(combine),
                    ConstOrV::from_v(self.m_().base_assembler.base_reducer_stack.word32_constant_i32(0)),
                ));
                self.m_().base_assembler.base_reducer_stack.branch_word32(
                    cond,
                    self.blocka(),
                    self.blockb(),
                    BranchHint::None,
                );
            }
            self.m_().base_assembler.bind(self.blocka());
            self.m_()
                .base_assembler
                .base_reducer_stack
                .return_(self.m_().base_assembler.base_reducer_stack.word32_constant_i32(1).base);
            self.m_().base_assembler.bind(self.blockb());
            self.m_()
                .base_assembler
                .base_reducer_stack
                .return_(self.m_().base_assembler.base_reducer_stack.word32_constant_i32(0).base);
        }
    }

    #[inline]
    pub unsafe fn make_binop(&self, op: TurboshaftBinop, lhs: V<Word32>, rhs: V<Word32>) -> V<Word32> {
        match op {
            TurboshaftBinop::Word32BitwiseAnd => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .word32_bitwise_and(ConstOrV::from_v(lhs), ConstOrV::from_v(rhs)),
            TurboshaftBinop::Word32BitwiseOr => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .word32_bitwise_or(ConstOrV::from_v(lhs), ConstOrV::from_v(rhs)),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn make_compare(&self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V<Word32> {
        match op {
            TurboshaftComparison::TaggedEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .word32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Word32Equal => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .word32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Int32LessThan => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .int32_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Int32LessThanOrEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .int32_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Uint32LessThan => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .uint32_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Uint32LessThanOrEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .uint32_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Word64Equal => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .word64_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Int64LessThan => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .int64_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Int64LessThanOrEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .int64_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Uint64LessThan => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .uint64_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Uint64LessThanOrEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .uint64_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Float32Equal => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .float32_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Float32LessThan => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .float32_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Float32LessThanOrEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .float32_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Float64Equal => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .float64_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Float64LessThan => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .float64_less_than(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
            TurboshaftComparison::Float64LessThanOrEqual => self
                .m_()
                .base_assembler
                .base_reducer_stack
                .float64_less_than_or_equal(ConstOrV::from_op_index(lhs), ConstOrV::from_op_index(rhs)),
        }
    }

    #[inline]
    pub unsafe fn make_not(&self, node: V<Word32>) -> V<Word32> {
        self.m_().base_assembler.base_reducer_stack.word32_equal(
            ConstOrV::from_v(node),
            ConstOrV::from_v(self.m_().base_assembler.base_reducer_stack.word32_constant_i32(0)),
        )
    }

    #[inline]
    pub unsafe fn make_not_compare(&self, node: V<Word32>) -> V<Word32> {
        let inverted = self.make_not(node);
        if matches!(self.invert_pattern(), InvertPattern::InvertCompareDouble) {
            self.make_not(inverted)
        } else {
            inverted
        }
    }

    #[inline]
    pub unsafe fn make_not_logic(&self, node: V<Word32>) -> V<Word32> {
        let inverted = self.make_not(node);
        if matches!(self.invert_pattern(), InvertPattern::InvertLogicDouble) {
            self.make_not(inverted)
        } else {
            inverted
        }
    }

    #[inline]
    pub unsafe fn should_invert_logic(&self) -> bool {
        matches!(self.invert_pattern(), InvertPattern::InvertLogic)
            || matches!(self.invert_pattern(), InvertPattern::InvertCompareAndLogic)
            || matches!(self.invert_pattern(), InvertPattern::InvertLogicDouble)
    }

    #[inline]
    pub unsafe fn should_invert_compare(&self) -> bool {
        matches!(self.invert_pattern(), InvertPattern::InvertCompare)
            || matches!(self.invert_pattern(), InvertPattern::InvertCompareAndLogic)
            || matches!(self.invert_pattern(), InvertPattern::InvertCompareDouble)
    }

    #[inline]
    pub unsafe fn build_graph<const K: u32>(&self, inputs: Ptr<array<OpIndex, 4>>)
    where
        array<V<Word32>, M>: New,
    {
        let compares = <array<V<Word32>, M> as New>::new();
        for i in 0..K {
            let a = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let b = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let cmp = self.make_compare(self.compare_opcode(i), a, b);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compares.index_mut(i as usize).m() = self.make_not_compare(cmp);
            } else {
                *compares.index_mut(i as usize).m() = cmp;
            }
        }
        let first_combine = self.make_binop(self.logic_opcode(0), *compares.index_mut(0), *compares.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..NUM_LOGIC {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.make_not_logic(combine);
                }
                combine = self.make_binop(self.logic_opcode(i), *compares.at_mut((i + 1) as usize), combine);
            }
            self.generate_return(combine);
        } else {
            let num_first_layer_logic = K / 2;
            let first_layer_logic = array::<V<Word32>, 2> { __elems: [first_combine, V::<Word32>::new()] };
            for i in 1..num_first_layer_logic {
                *first_layer_logic.index_mut(i as usize).m() = self.make_binop(
                    self.logic_opcode(i),
                    *compares.at_mut((2 * i) as usize),
                    *compares.at_mut((2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.make_not_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_node = self.make_not_logic(logic_node);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                combine = self.make_binop(self.logic_opcode(logic_idx), logic_node, combine);
            }
            self.generate_return(combine);
        }
    }

    #[inline]
    pub unsafe fn expected_return(&self, combine: u32) -> u32 {
        if matches!(self.branch_pattern(), BranchPattern::None) {
            combine
        } else if matches!(self.branch_pattern(), BranchPattern::Direct) {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if matches!(self.branch_pattern(), BranchPattern::EqualZero) {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }

    #[inline]
    pub unsafe fn invert_compare(&self, v: u32) -> u32 {
        if matches!(self.invert_pattern(), InvertPattern::InvertCompareDouble) { v } else { (v == 0) as u32 }
    }

    #[inline]
    pub unsafe fn invert_logic(&self, v: u32) -> u32 {
        if matches!(self.invert_pattern(), InvertPattern::InvertLogicDouble) { v } else { (v == 0) as u32 }
    }

    #[inline]
    pub unsafe fn m_(&self) -> Ptr<RawMachineAssemblerTester<u32>> { self.m }

    #[inline]
    pub unsafe fn graph_shape(&self) -> GraphShape { self.graph_shape }

    #[inline]
    pub unsafe fn invert_pattern(&self) -> InvertPattern { self.invert_pattern }

    #[inline]
    pub unsafe fn branch_pattern(&self) -> BranchPattern { self.branch_pattern }

    #[inline]
    pub unsafe fn logic_opcode(&self, i: u32) -> TurboshaftBinop { *self.logic_ops.at(i as usize) }

    #[inline]
    pub unsafe fn compare_opcode(&self, i: u32) -> TurboshaftComparison { *self.compare_ops.at(i as usize) }

    #[inline]
    pub unsafe fn blocka(&self) -> Ptr<Block> { self.blocka }

    #[inline]
    pub unsafe fn blockb(&self) -> Ptr<Block> { self.blockb }
}

#[cfg(feature = "unittests")]
impl<CompareType: Copy> CombineCompares<1, CompareType, 1, 2> {
    #[inline]
    pub unsafe fn build_graph_op_index(&self, inputs: Ptr<array<OpIndex, 4>>) {
        let compares = array::<V<Word32>, 2>::new();
        for i in 0..NUM_COMPARES_1 {
            let a = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let b = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let cmp = self.make_compare(self.compare_opcode(i), a, b);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compares.index_mut(i as usize).m() = self.make_not_compare(cmp);
            } else {
                *compares.index_mut(i as usize).m() = cmp;
            }
        }
        let first_combine = self.make_binop(self.logic_opcode(0), *compares.index_mut(0), *compares.index_mut(1));
        if self.should_invert_logic() {
            self.generate_return(self.make_not_logic(first_combine));
            return;
        }
        self.generate_return(first_combine);
    }

    #[inline]
    pub unsafe fn expected<T: Copy>(&self, inputs: Ptr<array<CompareType, 4>>) -> u32
    where
        T: EvalCompare<CompareType>,
    {
        let compare_results = rt::room!(array<u32, 2>);
        for i in 0..NUM_COMPARES_1 {
            let cmp_lhs = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let cmp_rhs = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(self.compare_opcode(i));
            let cmp_res = self.p().cast::<T>().eval_compare(cmpw.p(), cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compare_results.index_mut(i as usize).m() = self.invert_compare(cmp_res);
            } else {
                *compare_results.index_mut(i as usize).m() = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(0));
        let mut first_combine = logicw.eval(*compare_results.index_mut(0), *compare_results.index_mut(1));
        if self.should_invert_logic() {
            first_combine = self.invert_logic(first_combine);
        }
        self.expected_return(first_combine)
    }
}

#[cfg(feature = "unittests")]
impl<CompareType: Copy> CombineCompares<2, CompareType, 2, 3> {
    #[inline]
    pub unsafe fn build_graph_op_index(&self, inputs: Ptr<array<OpIndex, 4>>) {
        let compares = array::<V<Word32>, 3>::new();
        for i in 0..NUM_COMPARES_2 {
            let a = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let b = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let cmp = self.make_compare(self.compare_opcode(i), a, b);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compares.index_mut(i as usize).m() = self.make_not_compare(cmp);
            } else {
                *compares.index_mut(i as usize).m() = cmp;
            }
        }
        let first_combine = self.make_binop(self.logic_opcode(0), *compares.index_mut(0), *compares.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.make_not_logic(combine);
                }
                combine = self.make_binop(self.logic_opcode(i), *compares.at_mut((i + 1) as usize), combine);
            }
            self.generate_return(combine);
        } else {
            let num_first_layer_logic = NUM_COMPARES_2 / 2;
            let first_layer_logic = array::<V<Word32>, 1> { __elems: [first_combine] };
            for i in 1..num_first_layer_logic {
                *first_layer_logic.index_mut(i as usize).m() = self.make_binop(
                    self.logic_opcode(i),
                    *compares.at_mut((2 * i) as usize),
                    *compares.at_mut((2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.make_not_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_node = self.make_not_logic(logic_node);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                combine = self.make_binop(self.logic_opcode(logic_idx), logic_node, combine);
            }
            self.generate_return(combine);
        }
    }

    #[inline]
    pub unsafe fn expected<T: Copy>(&self, inputs: Ptr<array<CompareType, 4>>) -> u32
    where
        T: EvalCompare<CompareType>,
    {
        let compare_results = rt::room!(array<u32, 3>);
        for i in 0..NUM_COMPARES_2 {
            let cmp_lhs = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let cmp_rhs = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(self.compare_opcode(i));
            let cmp_res = self.p().cast::<T>().eval_compare(cmpw.p(), cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compare_results.index_mut(i as usize).m() = self.invert_compare(cmp_res);
            } else {
                *compare_results.index_mut(i as usize).m() = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(0));
        let first_combine = logicw.eval(*compare_results.index_mut(0), *compare_results.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.invert_logic(combine);
                }
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                combine = logicw.eval(*compare_results.at_mut((i + 1) as usize), combine);
            }
            self.expected_return(combine)
        } else {
            let num_first_layer_logic = NUM_COMPARES_2 / 2;
            let first_layer_logic = array::<u32, 1> { __elems: [first_combine] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                *first_layer_logic.index_mut(i as usize).m() = logicw
                    .eval(*compare_results.at_mut((2 * i) as usize), *compare_results.at_mut((2 * i + 1) as usize));
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.invert_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_res = self.invert_logic(logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            self.expected_return(combine)
        }
    }
}

#[cfg(feature = "unittests")]
impl<CompareType: Copy> CombineCompares<3, CompareType, 3, 4> {
    #[inline]
    pub unsafe fn expected<T: Copy>(&self, inputs: Ptr<array<CompareType, 4>>) -> u32
    where
        T: EvalCompare<CompareType>,
    {
        let compare_results = rt::room!(array<u32, 4>);
        for i in 0..NUM_COMPARES_3 {
            let cmp_lhs = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let cmp_rhs = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(self.compare_opcode(i));
            let cmp_res = self.p().cast::<T>().eval_compare(cmpw.p(), cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compare_results.index_mut(i as usize).m() = self.invert_compare(cmp_res);
            } else {
                *compare_results.index_mut(i as usize).m() = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(0));
        let first_combine = logicw.eval(*compare_results.index_mut(0), *compare_results.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.invert_logic(combine);
                }
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                combine = logicw.eval(*compare_results.at_mut((i + 1) as usize), combine);
            }
            self.expected_return(combine)
        } else {
            let num_first_layer_logic = NUM_COMPARES_3 / 2;
            let first_layer_logic = array::<u32, 2> { __elems: [first_combine, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                *first_layer_logic.index_mut(i as usize).m() = logicw
                    .eval(*compare_results.at_mut((2 * i) as usize), *compare_results.at_mut((2 * i + 1) as usize));
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.invert_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_res = self.invert_logic(logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            self.expected_return(combine)
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineComparesVtable<const NUM_LOGIC: u32, CompareType, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(
        *const CombineCompares<NUM_LOGIC, CompareType, N, M>,
        *mut CompareWrapper,
        CompareType,
        CompareType,
    ) -> u32,
    pub zero: unsafe fn(*const CombineCompares<NUM_LOGIC, CompareType, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompares<NUM_LOGIC, CompareType, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompares<NUM_LOGIC, CompareType, N, M>) -> OpIndex,
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub trait EvalCompare<T>: Sized {
    unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: T, rhs: T) -> u32;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, u32, N, M>,
}

#[cfg(feature = "unittests")]
rt::derives!([const NUM_LOGIC: u32, const N: usize, const M: usize] CombineCompareWord32<NUM_LOGIC, N, M>, base: CombineCompares<NUM_LOGIC, u32, N, M>);

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord32<1, 1, 2> as NewWithU32: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord32<2, 2, 3> as NewWithU32_2: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> CombineCompareWord32<NUM_LOGIC, N, M> {
    #[inline]
    pub unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: u32, rhs: u32) -> u32 {
        cmpw.int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, u32, N, M>::m_(self).base_assembler.base_reducer_stack.word32_constant_i32(0).base
    }

    #[inline]
    pub unsafe fn one(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, u32, N, M>::m_(self).base_assembler.base_reducer_stack.word32_constant_i32(1).base
    }

    #[inline]
    pub unsafe fn thirty_two(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, u32, N, M>::m_(self).base_assembler.base_reducer_stack.word32_constant_i32(32).base
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32Vtable<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>, *mut CompareWrapper, u32, u32) -> u32,
    pub zero: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>) -> OpIndex,
}

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> EvalCompare<u32> for CombineCompareWord32<NUM_LOGIC, N, M> {
    #[inline(always)]
    unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: u32, rhs: u32) -> u32 {
        CombineCompareWord32::<NUM_LOGIC, N, M>::eval_compare(self, cmpw, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, usize, N, M>,
}

#[cfg(feature = "unittests")]
rt::derives!([const NUM_LOGIC: u32, const N: usize, const M: usize] CombineCompareWord64<NUM_LOGIC, N, M>, base: CombineCompares<NUM_LOGIC, usize, N, M>);

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord64<1, 1, 2> as NewWithU32: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord64<2, 2, 3> as NewWithU32_2: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> CombineCompareWord64<NUM_LOGIC, N, M> {
    #[inline]
    pub unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: usize, rhs: usize) -> u32 {
        cmpw.int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, usize, N, M>::m_(self).base_assembler.base_reducer_stack.word64_constant(0).base
    }

    #[inline]
    pub unsafe fn one(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, usize, N, M>::m_(self).base_assembler.base_reducer_stack.word64_constant(1).base
    }

    #[inline]
    pub unsafe fn thirty_two(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, usize, N, M>::m_(self).base_assembler.base_reducer_stack.word64_constant(32).base
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64Vtable<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>, *mut CompareWrapper, usize, usize) -> u32,
    pub zero: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>) -> OpIndex,
}

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> EvalCompare<usize>
    for CombineCompareWord64<NUM_LOGIC, N, M>
{
    #[inline(always)]
    unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: usize, rhs: usize) -> u32 {
        CombineCompareWord64::<NUM_LOGIC, N, M>::eval_compare(self, cmpw, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, f32, N, M>,
}

#[cfg(feature = "unittests")]
rt::derives!([const NUM_LOGIC: u32, const N: usize, const M: usize] CombineCompareFloat32<NUM_LOGIC, N, M>, base: CombineCompares<NUM_LOGIC, f32, N, M>);

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat32<1, 1, 2> as NewWithU32: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat32<2, 2, 3> as NewWithU32_2: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> CombineCompareFloat32<NUM_LOGIC, N, M> {
    #[inline]
    pub unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: f32, rhs: f32) -> u32 {
        cmpw.float32_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, f32, N, M>::m_(self)
            .base_assembler
            .base_reducer_stack
            .float32_constant_f32(0.0f64 as f32)
            .base
    }

    #[inline]
    pub unsafe fn one(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, f32, N, M>::m_(self)
            .base_assembler
            .base_reducer_stack
            .float32_constant_f32(1.0f64 as f32)
            .base
    }

    #[inline]
    pub unsafe fn thirty_two(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, f32, N, M>::m_(self)
            .base_assembler
            .base_reducer_stack
            .float32_constant_f32(32.0f64 as f32)
            .base
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32Vtable<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(*const CombineCompareFloat32<NUM_LOGIC, N, M>, *mut CompareWrapper, f32, f32) -> u32,
    pub zero: unsafe fn(*const CombineCompareFloat32<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareFloat32<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareFloat32<NUM_LOGIC, N, M>) -> OpIndex,
}

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> EvalCompare<f32> for CombineCompareFloat32<NUM_LOGIC, N, M> {
    #[inline(always)]
    unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: f32, rhs: f32) -> u32 {
        CombineCompareFloat32::<NUM_LOGIC, N, M>::eval_compare(self, cmpw, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, f64, N, M>,
}

#[cfg(feature = "unittests")]
rt::derives!([const NUM_LOGIC: u32, const N: usize, const M: usize] CombineCompareFloat64<NUM_LOGIC, N, M>, base: CombineCompares<NUM_LOGIC, f64, N, M>);

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat64<1, 1, 2> as NewWithU32: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat64<2, 2, 3> as NewWithU32_2: new(p1: Ptr<RawMachineAssemblerTester<u32>>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> CombineCompareFloat64<NUM_LOGIC, N, M> {
    #[inline]
    pub unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: f64, rhs: f64) -> u32 {
        cmpw.float64_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, f64, N, M>::m_(self)
            .base_assembler
            .base_reducer_stack
            .float64_constant_f64(0.0)
            .base
    }

    #[inline]
    pub unsafe fn one(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, f64, N, M>::m_(self)
            .base_assembler
            .base_reducer_stack
            .float64_constant_f64(1.0)
            .base
    }

    #[inline]
    pub unsafe fn thirty_two(&self) -> OpIndex {
        CombineCompares::<NUM_LOGIC, f64, N, M>::m_(self)
            .base_assembler
            .base_reducer_stack
            .float64_constant_f64(32.0)
            .base
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64Vtable<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(*const CombineCompareFloat64<NUM_LOGIC, N, M>, *mut CompareWrapper, f64, f64) -> u32,
    pub zero: unsafe fn(*const CombineCompareFloat64<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareFloat64<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareFloat64<NUM_LOGIC, N, M>) -> OpIndex,
}

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, const N: usize, const M: usize> EvalCompare<f64> for CombineCompareFloat64<NUM_LOGIC, N, M> {
    #[inline(always)]
    unsafe fn eval_compare(&self, cmpw: Ptr<CompareWrapper>, lhs: f64, rhs: f64) -> u32 {
        CombineCompareFloat64::<NUM_LOGIC, N, M>::eval_compare(self, cmpw, lhs, rhs)
    }
}

#[cfg(feature = "unittests")]
pub trait NewWithU32: Sized {
    unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self;
}

#[cfg(feature = "unittests")]
pub unsafe fn combine_compare_logic1<Combiner: Copy, InputType: Copy, const NUM_CMPS: usize>(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, NUM_CMPS>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<InputType>>,
) where
    Combiner: NewWithU32 + EvalCompare<InputType>,
    CSignature: VerifyParams_2<InputType, InputType, InputType>,
    GeneratedCode<unsafe fn(InputType, InputType, InputType, InputType) -> u32>:
        FromAddress_2 + CallWith4Args<InputType, InputType, InputType, InputType, u32>,
{
    let shape = GraphShape::Balanced;
    for cmp0 in rt::values(cmp_opcodes.begin().__i, cmp_opcodes.end().__i) {
        for cmp1 in rt::values(cmp_opcodes.begin().__i, cmp_opcodes.end().__i) {
            for logic in rt::values_in(LOGIC_OPCODES.p()) {
                for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                    for branch_pattern in rt::values_in(BRANCH_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic1".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 1> { __elems: [logic] };
                        let compare_ops = array::<TurboshaftComparison, 2> { __elems: [cmp0, cmp1] };
                        let mut gen_ = <Combiner as NewWithU32>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [m.parameter(0), m.parameter(1), m.parameter(2), m.parameter(3)],
                        };
                        gen_.p().cast::<CombineCompares<1, InputType, 1, 2>>().build_graph_op_index(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<InputType, 4> { __elems: [a, b, b, a] };
                                let expected = gen_
                                    .p()
                                    .cast::<CombineCompares<1, InputType, 1, 2>>()
                                    .expected::<Combiner>(call_inputs.p());
                                let actual = m.call_with_4_args::<InputType, InputType, InputType, InputType, InputType, InputType>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord32Logic1Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic1::<CombineCompareWord32<1, 1, 2>, _, 6>(
            TestWithIsolate::i_isolate(self),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord32Logic1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 730)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 730), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 730), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_word32_logic1_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic1Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic1Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic1Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic1Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic1Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord32Logic1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord32Logic1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic1::<CombineCompareFloat32<1, 1, 2>, _, 3>(
            TestWithIsolate::i_isolate(self),
            FLOAT32_CMP_OPCODES.p(),
            Some(MachineType::Float32),
            FLOAT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float32_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareFloat32Logic1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 735)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 735), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 735), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_float32_logic1_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareFloat32Logic1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat32Logic1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord64Logic1Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic1::<CombineCompareWord64<1, 1, 2>, _, 5>(
            TestWithIsolate::i_isolate(self),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord64Logic1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 742)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 742), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 742), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_word64_logic1_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic1Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic1Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic1Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic1Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic1Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord64Logic1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord64Logic1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic1::<CombineCompareFloat64<1, 1, 2>, _, 3>(
            TestWithIsolate::i_isolate(self),
            FLOAT64_CMP_OPCODES.p(),
            Some(MachineType::Float64),
            FLOAT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float64_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareFloat64Logic1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 747)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 747), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 747), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_float64_logic1_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareFloat64Logic1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat64Logic1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
pub trait NewWithU32_2: Sized {
    unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self;
}

#[cfg(feature = "unittests")]
pub unsafe fn combine_compare_logic2<Combiner: Copy, InputType: Copy, const NUM_CMPS: usize>(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, NUM_CMPS>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<InputType>>,
) where
    Combiner: NewWithU32_2 + EvalCompare<InputType>,
    CSignature: VerifyParams_2<InputType, InputType, InputType>,
    GeneratedCode<unsafe fn(InputType, InputType, InputType, InputType) -> u32>:
        FromAddress_2 + CallWith4Args<InputType, InputType, InputType, InputType, u32>,
{
    let shape = GraphShape::Unbalanced;
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(2);
    let cmp1 = *cmp_opcodes.index(1);
    let cmp2 = *cmp_opcodes.index(0);
    let compare_ops = array::<TurboshaftComparison, 3> { __elems: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic2".p()));
                rt::object!(
                    m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                        isolate,
                        zone,
                        rt::known(input_type)(),
                        rt::known(input_type)(),
                        rt::known(input_type)(),
                        rt::known(input_type)()
                    )
                );
                let logic_ops = array::<TurboshaftBinop, 2> { __elems: [logic0, logic1] };
                let mut gen_ =
                    <Combiner as NewWithU32_2>::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs =
                    array::<OpIndex, 4> { __elems: [m.parameter(0), m.parameter(1), m.parameter(2), m.parameter(3)] };
                gen_.p().cast::<CombineCompares<2, InputType, 2, 3>>().build_graph_op_index(inputs.p());
                for a in rt::values(input_vector.begin(), input_vector.end()) {
                    for b in rt::values(input_vector.begin(), input_vector.end()) {
                        let mut call_inputs = array::<InputType, 4> { __elems: [a, b, b, a] };
                        let expected = gen_
                            .p()
                            .cast::<CombineCompares<2, InputType, 2, 3>>()
                            .expected::<Combiner>(call_inputs.p());
                        let actual = m
                            .call_with_4_args::<InputType, InputType, InputType, InputType, InputType, InputType>(
                                a, b, b, a,
                            );
                        check_eq!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord32Logic2Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic2::<CombineCompareWord32<2, 2, 3>, _, 6>(
            TestWithIsolate::i_isolate(self),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord32Logic2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 798)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 798), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 798), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_word32_logic2_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic2TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic2Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic2Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic2Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic2Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic2Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord32Logic2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord32Logic2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic2::<CombineCompareFloat32<2, 2, 3>, _, 3>(
            TestWithIsolate::i_isolate(self),
            FLOAT32_CMP_OPCODES.p(),
            Some(MachineType::Float32),
            FLOAT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float32_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareFloat32Logic2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 803)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 803), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 803), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_float32_logic2_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic2TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareFloat32Logic2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat32Logic2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord64Logic2Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic2::<CombineCompareWord64<2, 2, 3>, _, 5>(
            TestWithIsolate::i_isolate(self),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord64Logic2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 810)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 810), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 810), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_word64_logic2_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic2TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic2Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic2Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic2Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic2Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic2Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord64Logic2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord64Logic2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    pub unsafe fn test_body(&self) {
        combine_compare_logic2::<CombineCompareFloat64<2, 2, 3>, _, 3>(
            TestWithIsolate::i_isolate(self),
            FLOAT64_CMP_OPCODES.p(),
            Some(MachineType::Float64),
            FLOAT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float64_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareFloat64Logic2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 815)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 815), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 815), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_float64_logic2_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic2TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareFloat64Logic2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat64Logic2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    pub unsafe fn test_body(&self) {
        combine_compare_logic3_zero_combine_compare_word32(
            TestWithIsolate::i_isolate(self),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_zero_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord32Logic3Zero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 870), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_zero_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    pub unsafe fn test_body(&self) {
        combine_compare_logic3_zero_combine_compare_word64(
            TestWithIsolate::i_isolate(self),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_zero_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord64Logic3Zero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 875)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 875), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 875), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_zero_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    pub unsafe fn test_body(&self) {
        combine_compare_logic3_one_combine_compare_word32(
            TestWithIsolate::i_isolate(self),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord32Logic3One".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 928)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 928), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 928), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_one_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    pub unsafe fn test_body(&self) {
        combine_compare_logic3_one_combine_compare_word64(
            TestWithIsolate::i_isolate(self),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord64Logic3One".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 933)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 933), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 933), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_one_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    pub unsafe fn test_body(&self) {
        combine_compare_logic3_thirty_two_combine_compare_word32(
            TestWithIsolate::i_isolate(self),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_thirty_two_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord32Logic3ThirtyTwo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 986)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 986), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 986), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_thirty_two_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    pub unsafe fn test_body(&self) {
        combine_compare_logic3_thirty_two_combine_compare_word64(
            TestWithIsolate::i_isolate(self),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_thirty_two_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareWord64Logic3ThirtyTwo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 992)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 992), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 992), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_thirty_two_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// a       b    b       a    a        b   b       a   a       b
/// |       |    |       |    |        |   |       |   |       |
/// |       |    |       |    |        |   |       |   |       |
/// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-   -> cmp <-
///     |            |            |            |           |
///     ---> and <---             |            |           |
///           |                   |            |           |
///            ---------> or <----             |           |
///                        |                   |           |
///                         ------> and <------            |
///                                  |                     |
///                                  --------> or <--------
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareMaxDepthTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    pub unsafe fn test_body(&self) {
        let shape = GraphShape::Unbalanced;
        let branch_pattern = BranchPattern::None;
        let logic_ops = array::<TurboshaftBinop, 4> {
            __elems: [
                TurboshaftBinop::Word32BitwiseAnd,
                TurboshaftBinop::Word32BitwiseOr,
                TurboshaftBinop::Word32BitwiseAnd,
                TurboshaftBinop::Word32BitwiseOr,
            ],
        };
        let compare_ops = array::<TurboshaftComparison, 5> {
            __elems: [
                TurboshaftComparison::Word32Equal,
                TurboshaftComparison::Int32LessThan,
                TurboshaftComparison::Int32LessThanOrEqual,
                TurboshaftComparison::Uint32LessThan,
                TurboshaftComparison::Uint32LessThanOrEqual,
            ],
        };
        for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
            rt::object!(
                m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                    TestWithIsolate::i_isolate(self),
                    zone,
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32()
                )
            );
            let gen_ =
                CombineCompareWord32::<4, 4, 5>::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
            let mut inputs =
                array::<OpIndex, 4> { __elems: [m.parameter(0), m.parameter(1), m.parameter(2), m.parameter(3)] };
            gen_.build_graph::<{ CombineCompares::<4, u32, 4, 5>::NUM_COMPARES }>(inputs.p());
            let range = ValueHelper::uint32_vector();
            for a in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::uint32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                    let expected = gen_.expected(call_inputs.p());
                    let actual = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, b, a);
                    check_eq!(expected, actual, c"expected == actual");
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareMaxDepth".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1012)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1012), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1012), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_max_depth_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_VTABLE));
        // a       b    b       a    a        b   b       a   a       b
        // |       |    |       |    |        |   |       |   |       |
        // |       |    |       |    |        |   |       |   |       |
        // -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-   -> cmp <-
        //     |            |            |            |           |
        //     ---> and <---             |            |           |
        //           |                   |            |           |
        //            ---------> or <----             |           |
        //                        |                   |           |
        //                         ------> and <------            |
        //                                  |                     |
        //                                  --------> or <--------
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthTest),
    pub setup:
        unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareMaxDepthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareMaxDepthTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    pub unsafe fn test_body(&self) {
        let shape = GraphShape::Unbalanced;
        let logic_ops = array::<TurboshaftBinop, 4> {
            __elems: [
                TurboshaftBinop::Word32BitwiseAnd,
                TurboshaftBinop::Word32BitwiseOr,
                TurboshaftBinop::Word32BitwiseAnd,
                TurboshaftBinop::Word32BitwiseOr,
            ],
        };
        let compare_ops = array::<TurboshaftComparison, 5> {
            __elems: [
                TurboshaftComparison::Word32Equal,
                TurboshaftComparison::Int32LessThan,
                TurboshaftComparison::Int32LessThanOrEqual,
                TurboshaftComparison::Uint32LessThan,
                TurboshaftComparison::Uint32LessThanOrEqual,
            ],
        };
        for branch_pattern in rt::values_in(BRANCH_PATTERNS.p()) {
            for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
                rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
                rt::object!(
                    m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                        TestWithIsolate::i_isolate(self),
                        zone,
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32()
                    )
                );
                let gen_ = CombineCompareWord32::<4, 4, 5>::new(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs =
                    array::<OpIndex, 4> { __elems: [m.parameter(0), m.parameter(1), m.parameter(2), m.parameter(3)] };
                gen_.build_graph::<{ CombineCompares::<4, u32, 4, 5>::NUM_COMPARES }>(inputs.p());
                let range = ValueHelper::uint32_vector();
                for a in rt::values(range.begin(), range.end()) {
                    let range_2 = ValueHelper::uint32_vector();
                    for b in rt::values(range_2.begin(), range_2.end()) {
                        let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                        let expected = gen_.expected(call_inputs.p());
                        let actual = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, b, a);
                        check_eq!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_branches_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareBranchesMaxDepth".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1050)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1050), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1050), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_branches_max_depth_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    pub unsafe fn test_body(&self) {
        let logic_ops = array::<TurboshaftBinop, 5> {
            __elems: [
                TurboshaftBinop::Word32BitwiseAnd,
                TurboshaftBinop::Word32BitwiseOr,
                TurboshaftBinop::Word32BitwiseAnd,
                TurboshaftBinop::Word32BitwiseOr,
                TurboshaftBinop::Word32BitwiseAnd,
            ],
        };
        let compare_ops = array::<TurboshaftComparison, 6> {
            __elems: [
                TurboshaftComparison::Word32Equal,
                TurboshaftComparison::Int32LessThan,
                TurboshaftComparison::Int32LessThanOrEqual,
                TurboshaftComparison::Uint32LessThan,
                TurboshaftComparison::Uint32LessThanOrEqual,
                TurboshaftComparison::Word32Equal,
            ],
        };
        let branch_pattern = BranchPattern::None;
        for shape in rt::values_in(GRAPH_SHAPES.p()) {
            for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
                rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
                rt::object!(
                    m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                        TestWithIsolate::i_isolate(self),
                        zone,
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32()
                    )
                );
                let gen_ = CombineCompareWord32::<5, 5, 6>::new(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs =
                    array::<OpIndex, 4> { __elems: [m.parameter(0), m.parameter(1), m.parameter(2), m.parameter(3)] };
                gen_.build_graph_5(inputs.p());
                let range = ValueHelper::uint32_vector();
                for a in rt::values(range.begin(), range.end()) {
                    let range_2 = ValueHelper::uint32_vector();
                    for b in rt::values(range_2.begin(), range_2.end()) {
                        let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                        let expected = gen_.expected(call_inputs.p());
                        let actual = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, b, a);
                        check_eq!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_max_depth_plus_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareMaxDepthPlusOne".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1089)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1089), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1089), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest>::new_turboshaft_compare_combine_test_combine_compare_max_depth_plus_one_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    pub unsafe fn test_body(&self) {
        // cmp cmp cmp cmp cmp cmp
        //  |   |   |   |   |   |
        //  logic   logic   logic
        //    |       |       |
        //     - cmp -        |
        //        |           |
        //         -- logic --
        let run = |a: u32, b: u32, c: u32, d: u32| -> u32 {
            let cmp1 = (a as i32) < b as i32;
            let cmp2 = a as i32 <= 1024;
            let cmp3 = (c as i32) < d as i32;
            let cmp4 = (c as i32) < 4096;
            let cmp5 = a < d;
            let cmp6 = b <= c;
            let logic1 = cmp1 && cmp2;
            let logic2 = cmp3 || cmp4;
            let logic3 = cmp5 && cmp6;
            let cmp7 = logic1 == logic2;
            (cmp7 || logic3) as u32
        };
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                TestWithIsolate::i_isolate(self),
                zone,
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let cmp1 = m
            .base_assembler
            .base_reducer_stack
            .int32_less_than(ConstOrV::from_op_index(m.parameter(0)), ConstOrV::from_op_index(m.parameter(1)));
        let cmp2 = m.base_assembler.base_reducer_stack.int32_less_than_or_equal(
            ConstOrV::from_op_index(m.parameter(0)),
            ConstOrV::from_v(m.base_assembler.base_reducer_stack.word32_constant_i32(1024)),
        );
        let cmp3 = m
            .base_assembler
            .base_reducer_stack
            .int32_less_than(ConstOrV::from_op_index(m.parameter(2)), ConstOrV::from_op_index(m.parameter(3)));
        let cmp4 = m.base_assembler.base_reducer_stack.int32_less_than_or_equal(
            ConstOrV::from_op_index(m.parameter(2)),
            ConstOrV::from_v(m.base_assembler.base_reducer_stack.word32_constant_i32(4096)),
        );
        let cmp5 = m
            .base_assembler
            .base_reducer_stack
            .uint32_less_than(ConstOrV::from_op_index(m.parameter(0)), ConstOrV::from_op_index(m.parameter(3)));
        let cmp6 = m.base_assembler.base_reducer_stack.uint32_less_than_or_equal(
            ConstOrV::from_op_index(m.parameter(1)),
            ConstOrV::from_op_index(m.parameter(2)),
        );
        let logic1 =
            m.base_assembler.base_reducer_stack.word32_bitwise_and(ConstOrV::from_v(cmp1), ConstOrV::from_v(cmp2));
        let logic2 =
            m.base_assembler.base_reducer_stack.word32_bitwise_or(ConstOrV::from_v(cmp3), ConstOrV::from_v(cmp4));
        let logic3 =
            m.base_assembler.base_reducer_stack.word32_bitwise_and(ConstOrV::from_v(cmp5), ConstOrV::from_v(cmp6));
        let cmp7 = m.base_assembler.base_reducer_stack.word32_equal(ConstOrV::from_v(logic1), ConstOrV::from_v(logic2));
        m.base_assembler.base_reducer_stack.return_(
            m.base_assembler
                .base_reducer_stack
                .word32_bitwise_or(ConstOrV::from_v(cmp7), ConstOrV::from_v(logic3))
                .base,
        );
        for a in rt::values(UINT32_TEST_VECTOR.p().begin(), UINT32_TEST_VECTOR.p().end()) {
            for b in rt::values(UINT32_TEST_VECTOR.p().begin(), UINT32_TEST_VECTOR.p().end()) {
                for c in rt::values(UINT32_TEST_VECTOR.p().begin(), UINT32_TEST_VECTOR.p().end()) {
                    for d in rt::values(UINT32_TEST_VECTOR.p().begin(), UINT32_TEST_VECTOR.p().end()) {
                        let result = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, c, d);
                        let expected: u32 = run(a, b, c, d);
                        check_eq!(result, expected, c"result == expected");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_two_logic_inputs_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareTwoLogicInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1132)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1132), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest>::new_turboshaft_compare_combine_test_combine_compare_two_logic_inputs_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
rt::derives!(TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest, base: TestWithIsolateAndZone);

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    pub unsafe fn test_body(&self) {
        let run = |a: u32, b: u32, c: f32, d: f64| -> bool {
            let fcmp0 = 0.0 <= c;
            let icmp0 = b as i32 >= a as i32;
            let and0 = fcmp0 || icmp0;
            let fcmp1 = c < -1.0;
            let or0 = and0 || fcmp1;
            let icmp1 = b > a;
            let and1 = or0 && icmp1;
            let fcmp2 = 1.0 == d;
            and1 || fcmp2
        };
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"TestBody".p()));
        rt::object!(
            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                TestWithIsolate::i_isolate(self),
                zone,
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Float32(),
                MachineType::Float64()
            )
        );
        let a = V::<Word32>::from_op_index(m.parameter(0));
        let b = V::<Word32>::from_op_index(m.parameter(1));
        let c = V::<Float32>::from_op_index(m.parameter(2));
        let d = V::<Float64>::from_op_index(m.parameter(3));
        let fcmp0 = m.base_assembler.base_reducer_stack.float32_less_than_or_equal(
            ConstOrV::from_v(m.base_assembler.base_reducer_stack.float32_constant_f32(0.0f64 as f32)),
            ConstOrV::from_v(c),
        );
        let icmp0 = m.int32_greater_than_or_equal(b, a);
        let and0 =
            m.base_assembler.base_reducer_stack.word32_bitwise_or(ConstOrV::from_v(fcmp0), ConstOrV::from_v(icmp0));
        let fcmp1 = m.base_assembler.base_reducer_stack.float32_less_than(
            ConstOrV::from_v(c),
            ConstOrV::from_v(m.base_assembler.base_reducer_stack.float32_constant_f32(-1.0f64 as f32)),
        );
        let or0 =
            m.base_assembler.base_reducer_stack.word32_bitwise_or(ConstOrV::from_v(and0), ConstOrV::from_v(fcmp1));
        let icmp1 = m.uint32_greater_than(b, a);
        let and1 =
            m.base_assembler.base_reducer_stack.word32_bitwise_and(ConstOrV::from_v(or0), ConstOrV::from_v(icmp1));
        let fcmp2 = m.base_assembler.base_reducer_stack.float64_equal(
            ConstOrV::from_v(m.base_assembler.base_reducer_stack.float64_constant_f64(1.0)),
            ConstOrV::from_v(d),
        );
        m.base_assembler.base_reducer_stack.return_(
            m.base_assembler.base_reducer_stack.word32_bitwise_or(ConstOrV::from_v(and1), ConstOrV::from_v(fcmp2)).base,
        );
        for a in rt::values(UINT32_TEST_VECTOR.p().begin(), UINT32_TEST_VECTOR.p().end()) {
            for b in rt::values(UINT32_TEST_VECTOR.p().begin(), UINT32_TEST_VECTOR.p().end()) {
                for c in rt::values(FLOAT32_TEST_VECTOR.p().begin(), FLOAT32_TEST_VECTOR.p().end()) {
                    for d in rt::values(FLOAT64_TEST_VECTOR.p().begin(), FLOAT64_TEST_VECTOR.p().end()) {
                        let result = m.call_with_4_args::<u32, f32, f64, u32, f32, f64>(a, b, c, d);
                        let expected = run(a, b, c, d) as u32;
                        check_eq!(result, expected, c"result == expected");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float_and_int_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftCompareCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineCompareFloatAndIntMaxDepth".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1191)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1191), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".p(), 1191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_float_and_int_max_depth_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest),
    pub set_up: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest),
    pub tear_down: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest),
    pub test_body: unsafe fn(*mut TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest),
    pub setup: unsafe fn(
        *mut TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
