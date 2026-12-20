// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use crate::lib::span::span;
use crate::src::base::vector::ConstVector;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer;
#[cfg(feature = "unittests")]
use crate::test_::common::call_tester::{CallHelper, FromAddress_2, VerifyParams_2};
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
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLoadStoreSimplificationReducer_2;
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
use crate::src::base::logging::{check_eq_2, unreachable};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::BranchHint;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{ConstOrV, Float32, Float64, OpIndex, V, Word32, Word64};
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::simulator::{CallWith4Args, GeneratedCode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::HandleScope;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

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

pub static UINT32_TEST_VECTOR: rt::Const<ConstVector<u32>> = rt::Const::new(ConstVector::<u32> {
    span: span::<u32, *const u32> {
        __data: UINT32_TEST_ARRAY.p() as *const u32,
        __size: rt::len(UINT32_TEST_ARRAY.p()),
        _of: std::marker::PhantomData,
    },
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

pub static UINT64_TEST_VECTOR: rt::Const<ConstVector<usize>> = rt::Const::new(ConstVector::<usize> {
    span: span::<usize, *const usize> {
        __data: UINT64_TEST_ARRAY.p() as *const usize,
        __size: rt::len(UINT64_TEST_ARRAY.p()),
        _of: std::marker::PhantomData,
    },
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

pub static FLOAT32_TEST_VECTOR: rt::Const<ConstVector<f32>> = rt::Const::new(ConstVector::<f32> {
    span: span::<f32, *const f32> {
        __data: FLOAT32_TEST_ARRAY.p() as *const f32,
        __size: rt::len(FLOAT32_TEST_ARRAY.p()),
        _of: std::marker::PhantomData,
    },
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

pub static FLOAT64_TEST_VECTOR: rt::Const<ConstVector<f64>> = rt::Const::new(ConstVector::<f64> {
    span: span::<f64, *const f64> {
        __data: FLOAT64_TEST_ARRAY.p() as *const f64,
        __size: rt::len(FLOAT64_TEST_ARRAY.p()),
        _of: std::marker::PhantomData,
    },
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
    pub vptr: *const rt::Table,
    pub m: *mut RawMachineAssemblerTester<u32>,
    pub graph_shape: GraphShape,
    pub invert_pattern: InvertPattern,
    pub branch_pattern: BranchPattern,
    pub blocka: *mut Block,
    pub blockb: *mut Block,
    pub logic_ops: array<TurboshaftBinop, N>,
    pub compare_ops: array<TurboshaftComparison, M>,
    pub _of: std::marker::PhantomData<CompareType>,
}

#[cfg(feature = "unittests")]
impl<const NUM_LOGIC: u32, CompareType: Copy, const N: usize, const M: usize>
    CombineCompares<NUM_LOGIC, CompareType, N, M>
{
    #[inline]
    pub unsafe fn generate_return(this: *mut Self, combine: V<Word32>) {
        if matches!(Self::branch_pattern(this), BranchPattern::None) {
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                combine.base,
            );
        } else {
            (*this).blocka =
                AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*Self::m(this)).base_assembler);
            (*this).blockb =
                AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*Self::m(this)).base_assembler);
            if matches!(Self::branch_pattern(this), BranchPattern::Direct) {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    BranchHint::None,
                );
            } else if matches!(Self::branch_pattern(this), BranchPattern::EqualZero) {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, ConstOrV::<Word32, u32>::from_v(combine), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, 0))), Self::blocka(this), Self::blockb(this), BranchHint::None);
            } else {
                let cond = Self::make_not(this, AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, ConstOrV::<Word32, u32>::from_v(combine), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, 0))));
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    BranchHint::None,
                );
            }
            AssemblerLoadStoreSimplificationReducer_2::bind(
                &raw mut (*Self::m(this)).base_assembler,
                Self::blocka(this),
            );
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    1,
                )
                .base,
            );
            AssemblerLoadStoreSimplificationReducer_2::bind(
                &raw mut (*Self::m(this)).base_assembler,
                Self::blockb(this),
            );
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                )
                .base,
            );
        }
    }

    #[inline]
    pub unsafe fn make_binop(this: *mut Self, op: TurboshaftBinop, lhs: V<Word32>, rhs: V<Word32>) -> V<Word32> {
        match op {
            TurboshaftBinop::Word32BitwiseAnd => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_v(lhs),
                    ConstOrV::<Word32, u32>::from_v(rhs),
                )
            }
            TurboshaftBinop::Word32BitwiseOr => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_or(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_v(lhs),
                    ConstOrV::<Word32, u32>::from_v(rhs),
                )
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn make_compare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V<Word32> {
        match op {
            TurboshaftComparison::TaggedEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Word32Equal => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Int32LessThan => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Int32LessThanOrEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Uint32LessThan => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Uint32LessThanOrEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than_or_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Word64Equal => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Int64LessThan => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int64_less_than(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Int64LessThanOrEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int64_less_than_or_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Uint64LessThan => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint64_less_than(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Uint64LessThanOrEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint64_less_than_or_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word64, usize>::from_op_index(lhs),
                    ConstOrV::<Word64, usize>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Float32Equal => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Float32LessThan => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_less_than(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Float32LessThanOrEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_less_than_or_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Float64Equal => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Float64LessThan => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_less_than(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
            }
            TurboshaftComparison::Float64LessThanOrEqual => {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_less_than_or_equal(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn make_not(this: *mut Self, node: V<Word32>) -> V<Word32> {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
            &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(node),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn make_not_compare(this: *mut Self, node: V<Word32>) -> V<Word32> {
        let inverted = Self::make_not(this, node);
        if matches!(Self::invert_pattern(this), InvertPattern::InvertCompareDouble) {
            Self::make_not(this, inverted)
        } else {
            inverted
        }
    }

    #[inline]
    pub unsafe fn make_not_logic(this: *mut Self, node: V<Word32>) -> V<Word32> {
        let inverted = Self::make_not(this, node);
        if matches!(Self::invert_pattern(this), InvertPattern::InvertLogicDouble) {
            Self::make_not(this, inverted)
        } else {
            inverted
        }
    }

    #[inline]
    pub unsafe fn should_invert_logic(this: *const Self) -> bool {
        matches!(Self::invert_pattern(this), InvertPattern::InvertLogic)
            || matches!(Self::invert_pattern(this), InvertPattern::InvertCompareAndLogic)
            || matches!(Self::invert_pattern(this), InvertPattern::InvertLogicDouble)
    }

    #[inline]
    pub unsafe fn should_invert_compare(this: *const Self) -> bool {
        matches!(Self::invert_pattern(this), InvertPattern::InvertCompare)
            || matches!(Self::invert_pattern(this), InvertPattern::InvertCompareAndLogic)
            || matches!(Self::invert_pattern(this), InvertPattern::InvertCompareDouble)
    }

    #[inline]
    pub unsafe fn build_graph<const K: u32>(this: *mut Self, inputs: *mut array<OpIndex, 4>)
    where
        array<V<Word32>, M>: New,
    {
        let mut compares = <array<V<Word32>, M> as New>::new();
        for i in 0..K {
            let a = *array::<OpIndex, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<V<Word32>, M>::index_mut(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *array::<V<Word32>, M>::index_mut(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *array::<V<Word32>, M>::index_mut(&raw mut compares, 0),
            *array::<V<Word32>, M>::index_mut(&raw mut compares, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..NUM_LOGIC {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::make_not_logic(this, combine);
                }
                combine = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<Word32>, M>::at_mut(&raw mut compares, (i + 1) as usize),
                    combine,
                );
            }
            Self::generate_return(this, combine);
        } else {
            let num_first_layer_logic = K / 2;
            let mut first_layer_logic = array::<V<Word32>, 2> { __elems: [first_combine, V::<Word32>::new()] };
            for i in 1..num_first_layer_logic {
                *array::<V<Word32>, 2>::index_mut(&raw mut first_layer_logic, i as usize) = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<Word32>, M>::at_mut(&raw mut compares, (2 * i) as usize),
                    *array::<V<Word32>, M>::at_mut(&raw mut compares, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::make_not_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *array::<V<Word32>, 2>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_node = Self::make_not_logic(this, logic_node);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                combine = Self::make_binop(this, Self::logic_opcode(this, logic_idx), logic_node, combine);
            }
            Self::generate_return(this, combine);
        }
    }

    #[inline]
    pub unsafe fn expected_return(this: *const Self, combine: u32) -> u32 {
        if matches!(Self::branch_pattern(this), BranchPattern::None) {
            combine
        } else if matches!(Self::branch_pattern(this), BranchPattern::Direct) {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if matches!(Self::branch_pattern(this), BranchPattern::EqualZero) {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }

    #[inline]
    pub unsafe fn invert_compare(this: *const Self, v: u32) -> u32 {
        if matches!(Self::invert_pattern(this), InvertPattern::InvertCompareDouble) { v } else { (v == 0) as u32 }
    }

    #[inline]
    pub unsafe fn invert_logic(this: *const Self, v: u32) -> u32 {
        if matches!(Self::invert_pattern(this), InvertPattern::InvertLogicDouble) { v } else { (v == 0) as u32 }
    }

    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester<u32> { (*this).m }

    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape }

    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern }

    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern }

    #[inline]
    pub unsafe fn logic_opcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array::<TurboshaftBinop, N>::at(&raw const (*this).logic_ops, i as usize)
    }

    #[inline]
    pub unsafe fn compare_opcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array::<TurboshaftComparison, M>::at(&raw const (*this).compare_ops, i as usize)
    }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb }
}

#[cfg(feature = "unittests")]
impl<CompareType: Copy> CombineCompares<1, CompareType, 1, 2> {
    #[inline]
    pub unsafe fn build_graph_op_index(this: *mut Self, inputs: *mut array<OpIndex, 4>) {
        let mut compares = array::<V<Word32>, 2>::new();
        for i in 0..NUM_COMPARES_1 {
            let a = *array::<OpIndex, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<V<Word32>, 2>::index_mut(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *array::<V<Word32>, 2>::index_mut(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *array::<V<Word32>, 2>::index_mut(&raw mut compares, 0),
            *array::<V<Word32>, 2>::index_mut(&raw mut compares, 1),
        );
        if Self::should_invert_logic(this) {
            Self::generate_return(this, Self::make_not_logic(this, first_combine));
            return;
        }
        Self::generate_return(this, first_combine);
    }

    #[inline]
    pub unsafe fn expected<T: Copy>(this: *mut Self, inputs: *mut array<CompareType, 4>) -> u32
    where
        T: EvalCompare<CompareType>,
    {
        let mut compare_results = rt::room!(array<u32, 2>);
        for i in 0..NUM_COMPARES_1 {
            let cmp_lhs = *array::<CompareType, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<CompareType, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res =
                <T as EvalCompare<CompareType>>::eval_compare(this as *const T, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 2>::index_mut(&raw mut compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 2>::index_mut(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let mut first_combine = logicw.eval(
            *array::<u32, 2>::index_mut(&raw mut compare_results, 0),
            *array::<u32, 2>::index_mut(&raw mut compare_results, 1),
        );
        if Self::should_invert_logic(this) {
            first_combine = Self::invert_logic(this, first_combine);
        }
        Self::expected_return(this, first_combine)
    }
}

#[cfg(feature = "unittests")]
impl<CompareType: Copy> CombineCompares<2, CompareType, 2, 3> {
    #[inline]
    pub unsafe fn build_graph_op_index(this: *mut Self, inputs: *mut array<OpIndex, 4>) {
        let mut compares = array::<V<Word32>, 3>::new();
        for i in 0..NUM_COMPARES_2 {
            let a = *array::<OpIndex, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<V<Word32>, 3>::index_mut(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *array::<V<Word32>, 3>::index_mut(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *array::<V<Word32>, 3>::index_mut(&raw mut compares, 0),
            *array::<V<Word32>, 3>::index_mut(&raw mut compares, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::make_not_logic(this, combine);
                }
                combine = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<Word32>, 3>::at_mut(&raw mut compares, (i + 1) as usize),
                    combine,
                );
            }
            Self::generate_return(this, combine);
        } else {
            let num_first_layer_logic = NUM_COMPARES_2 / 2;
            let mut first_layer_logic = array::<V<Word32>, 1> { __elems: [first_combine] };
            for i in 1..num_first_layer_logic {
                *array::<V<Word32>, 1>::index_mut(&raw mut first_layer_logic, i as usize) = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<Word32>, 3>::at_mut(&raw mut compares, 2u32.wrapping_mul(i) as usize),
                    *array::<V<Word32>, 3>::at_mut(&raw mut compares, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::make_not_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *array::<V<Word32>, 1>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_node = Self::make_not_logic(this, logic_node);
                }
                let logic_idx = num_first_layer_logic.wrapping_add(i).wrapping_sub(1);
                combine = Self::make_binop(this, Self::logic_opcode(this, logic_idx), logic_node, combine);
            }
            Self::generate_return(this, combine);
        }
    }

    #[inline]
    pub unsafe fn expected<T: Copy>(this: *mut Self, inputs: *mut array<CompareType, 4>) -> u32
    where
        T: EvalCompare_2<CompareType>,
    {
        let mut compare_results = rt::room!(array<u32, 3>);
        for i in 0..NUM_COMPARES_2 {
            let cmp_lhs = *array::<CompareType, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<CompareType, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res =
                <T as EvalCompare_2<CompareType>>::eval_compare(this as *const T, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 3>::index_mut(&raw mut compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 3>::index_mut(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine = logicw.eval(
            *array::<u32, 3>::index_mut(&raw mut compare_results, 0),
            *array::<u32, 3>::index_mut(&raw mut compare_results, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 3>::at_mut(&raw mut compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = NUM_COMPARES_2 / 2;
            let mut first_layer_logic = array::<u32, 1> { __elems: [first_combine] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 1>::index_mut(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 3>::at_mut(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array::<u32, 3>::at_mut(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 1>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_res = Self::invert_logic(this, logic_res);
                }
                let logic_idx = num_first_layer_logic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::expected_return(this, combine)
        }
    }
}

#[cfg(feature = "unittests")]
impl<CompareType: Copy> CombineCompares<3, CompareType, 3, 4> {
    #[inline]
    pub unsafe fn expected<T: Copy>(this: *mut Self, inputs: *mut array<CompareType, 4>) -> u32
    where
        T: EvalCompare_3<CompareType>,
    {
        let mut compare_results = rt::room!(array<u32, 4>);
        for i in 0..NUM_COMPARES_3 {
            let cmp_lhs = *array::<CompareType, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<CompareType, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res =
                <T as EvalCompare_3<CompareType>>::eval_compare(this as *const T, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 4>::index_mut(&raw mut compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 4>::index_mut(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine = logicw.eval(
            *array::<u32, 4>::index_mut(&raw mut compare_results, 0),
            *array::<u32, 4>::index_mut(&raw mut compare_results, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 4>::at_mut(&raw mut compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = NUM_COMPARES_3 / 2;
            let mut first_layer_logic = array::<u32, 2> { __elems: [first_combine, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 2>::index_mut(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 4>::at_mut(&raw mut compare_results, (2 * i) as usize),
                    *array::<u32, 4>::at_mut(&raw mut compare_results, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 2>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_res = Self::invert_logic(this, logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::expected_return(this, combine)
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
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: T, rhs: T) -> u32;
}

#[cfg(feature = "unittests")]
pub trait EvalCompare_2<T>: Sized {
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: T, rhs: T) -> u32;
}

#[cfg(feature = "unittests")]
pub trait EvalCompare_3<T>: Sized {
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: T, rhs: T) -> u32;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, u32, N, M>,
}

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord32<1, 1, 2> as NewWithU32: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = CombineCompareWord32::<1, 1, 2>::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord32<2, 2, 3> as NewWithU32_2: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = CombineCompareWord32::<2, 2, 3>::new);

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
rt::forward!(CombineCompareWord32<1, 1, 2> as EvalCompare<u32>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 = CombineCompareWord32::<1, 1, 2>::eval_compare);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord32<2, 2, 3> as EvalCompare_2<u32>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 = CombineCompareWord32::<2, 2, 3>::eval_compare);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord32<3, 3, 4> as EvalCompare_3<u32>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 = CombineCompareWord32::<3, 3, 4>::eval_compare);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, usize, N, M>,
}

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord64<1, 1, 2> as NewWithU32: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = CombineCompareWord64::<1, 1, 2>::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord64<2, 2, 3> as NewWithU32_2: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = CombineCompareWord64::<2, 2, 3>::new);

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
rt::forward!(CombineCompareWord64<1, 1, 2> as EvalCompare<usize>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 = CombineCompareWord64::<1, 1, 2>::eval_compare);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord64<2, 2, 3> as EvalCompare_2<usize>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 = CombineCompareWord64::<2, 2, 3>::eval_compare);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareWord64<3, 3, 4> as EvalCompare_3<usize>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 = CombineCompareWord64::<3, 3, 4>::eval_compare);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, f32, N, M>,
}

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat32<1, 1, 2> as NewWithU32: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = CombineCompareFloat32::<1, 1, 2>::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat32<2, 2, 3> as NewWithU32_2: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = CombineCompareFloat32::<2, 2, 3>::new);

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
rt::forward!(CombineCompareFloat32<1, 1, 2> as EvalCompare<f32>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 = CombineCompareFloat32::<1, 1, 2>::eval_compare);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat32<2, 2, 3> as EvalCompare_2<f32>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 = CombineCompareFloat32::<2, 2, 3>::eval_compare);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NUM_LOGIC, f64, N, M>,
}

#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat64<1, 1, 2> as NewWithU32: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 1>, p6: array<TurboshaftComparison, 2>) -> Self = CombineCompareFloat64::<1, 1, 2>::new);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat64<2, 2, 3> as NewWithU32_2: new(p1: *mut RawMachineAssemblerTester<u32>, p2: GraphShape, p3: InvertPattern, p4: BranchPattern, p5: array<TurboshaftBinop, 2>, p6: array<TurboshaftComparison, 3>) -> Self = CombineCompareFloat64::<2, 2, 3>::new);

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
rt::forward!(CombineCompareFloat64<1, 1, 2> as EvalCompare<f64>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 = CombineCompareFloat64::<1, 1, 2>::eval_compare);
#[cfg(feature = "unittests")]
rt::forward!(CombineCompareFloat64<2, 2, 3> as EvalCompare_2<f64>: eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 = CombineCompareFloat64::<2, 2, 3>::eval_compare);

#[cfg(feature = "unittests")]
pub trait NewWithU32: Sized {
    unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self;
}

#[cfg(feature = "unittests")]
pub unsafe fn combine_compare_logic1<const NUM_CMPS: usize, InputType: Copy, Combiner: Copy>(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, NUM_CMPS>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<InputType>,
) where
    Combiner: NewWithU32 + EvalCompare<InputType>,
    CSignature: VerifyParams_2<InputType, InputType, InputType>,
    GeneratedCode<unsafe fn(InputType, InputType, InputType, InputType) -> u32>:
        FromAddress_2 + CallWith4Args<InputType, InputType, InputType, InputType, u32>,
{
    let shape = GraphShape::Balanced;
    for cmp0 in rt::values(
        array::<TurboshaftComparison, NUM_CMPS>::begin(cmp_opcodes).__i,
        array::<TurboshaftComparison, NUM_CMPS>::end(cmp_opcodes).__i,
    ) {
        for cmp1 in rt::values(
            array::<TurboshaftComparison, NUM_CMPS>::begin(cmp_opcodes).__i,
            array::<TurboshaftComparison, NUM_CMPS>::end(cmp_opcodes).__i,
        ) {
            for logic in rt::values_in(LOGIC_OPCODES.p()) {
                for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                    for branch_pattern in rt::values_in(BRANCH_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                RawMachineAssemblerTester::<u32>::parameter(m, 0),
                                RawMachineAssemblerTester::<u32>::parameter(m, 1),
                                RawMachineAssemblerTester::<u32>::parameter(m, 2),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<1, InputType, 1, 2>::build_graph_op_index(
                            &raw mut gen_ as *mut CombineCompares<1, InputType, 1, 2>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<InputType, 4> { __elems: [a, b, b, a] };
                                let expected = CombineCompares::<1, InputType, 1, 2>::expected::<Combiner>(
                                    &raw mut gen_ as *mut CombineCompares<1, InputType, 1, 2>,
                                    &raw mut call_inputs,
                                );
                                let actual = CallHelper::<u32>::call_8::<InputType, InputType, InputType>(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                check_eq_2!(expected, actual, c"expected == actual");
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
impl TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<6, u32, CombineCompareWord32<1, 1, 2>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareWord32Logic1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 730)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 730), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 730), UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord32Logic1Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_word32_logic1_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic1TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord32Logic1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord32Logic1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord32Logic1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<3, f32, CombineCompareFloat32<1, 1, 2>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            FLOAT32_CMP_OPCODES.p(),
            Some(MachineType::Float32),
            FLOAT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float32_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareFloat32Logic1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 735)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 735), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 735), UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_float32_logic1_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat32Logic1TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<5, usize, CombineCompareWord64<1, 1, 2>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareWord64Logic1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 742)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 742), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 742), UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord64Logic1Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_word64_logic1_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic1TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord64Logic1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord64Logic1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord64Logic1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<3, f64, CombineCompareFloat64<1, 1, 2>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            FLOAT64_CMP_OPCODES.p(),
            Some(MachineType::Float64),
            FLOAT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float64_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareFloat64Logic1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 747)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 747), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 747), UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic1Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test>::new_turboshaft_compare_combine_test_combine_compare_float64_logic1_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat64Logic1TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub trait NewWithU32_2: Sized {
    unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self;
}

#[cfg(feature = "unittests")]
pub unsafe fn combine_compare_logic2<const NUM_CMPS: usize, InputType: Copy, Combiner: Copy>(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, NUM_CMPS>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<InputType>,
) where
    Combiner: NewWithU32_2 + EvalCompare_2<InputType>,
    CSignature: VerifyParams_2<InputType, InputType, InputType>,
    GeneratedCode<unsafe fn(InputType, InputType, InputType, InputType) -> u32>:
        FromAddress_2 + CallWith4Args<InputType, InputType, InputType, InputType, u32>,
{
    let shape = GraphShape::Unbalanced;
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, NUM_CMPS>::index(cmp_opcodes, 2);
    let cmp1 = *array::<TurboshaftComparison, NUM_CMPS>::index(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, NUM_CMPS>::index(cmp_opcodes, 0);
    let compare_ops = array::<TurboshaftComparison, 3> { __elems: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr()));
                rt::object!(
                    m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                let mut inputs = array::<OpIndex, 4> {
                    __elems: [
                        RawMachineAssemblerTester::<u32>::parameter(m, 0),
                        RawMachineAssemblerTester::<u32>::parameter(m, 1),
                        RawMachineAssemblerTester::<u32>::parameter(m, 2),
                        RawMachineAssemblerTester::<u32>::parameter(m, 3),
                    ],
                };
                CombineCompares::<2, InputType, 2, 3>::build_graph_op_index(
                    &raw mut gen_ as *mut CombineCompares<2, InputType, 2, 3>,
                    &raw mut inputs,
                );
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = array::<InputType, 4> { __elems: [a, b, b, a] };
                        let expected = CombineCompares::<2, InputType, 2, 3>::expected::<Combiner>(
                            &raw mut gen_ as *mut CombineCompares<2, InputType, 2, 3>,
                            &raw mut call_inputs,
                        );
                        let actual = CallHelper::<u32>::call_8::<InputType, InputType, InputType>(
                            m as *mut CallHelper<u32>,
                            a,
                            b,
                            b,
                            a,
                        );
                        check_eq_2!(expected, actual, c"expected == actual");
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
impl TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<6, u32, CombineCompareWord32<2, 2, 3>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareWord32Logic2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 798)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 798), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 798), UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord32Logic2Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_word32_logic2_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic2TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord32Logic2Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord32Logic2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord32Logic2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<3, f32, CombineCompareFloat32<2, 2, 3>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            FLOAT32_CMP_OPCODES.p(),
            Some(MachineType::Float32),
            FLOAT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float32_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareFloat32Logic2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 803)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 803), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 803), UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_float32_logic2_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat32Logic2TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<5, usize, CombineCompareWord64<2, 2, 3>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareWord64Logic2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 810)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 810), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 810), UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord64Logic2Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_word64_logic2_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic2TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord64Logic2Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord64Logic2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord64Logic2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<3, f64, CombineCompareFloat64<2, 2, 3>>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            FLOAT64_CMP_OPCODES.p(),
            Some(MachineType::Float64),
            FLOAT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float64_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareFloat64Logic2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 815)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 815), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 815), UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test>, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic2Test>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test>::new_turboshaft_compare_combine_test_combine_compare_float64_logic2_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloat64Logic2TestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_zero_combine_compare_word32(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_zero_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareWord32Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                870,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_zero_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_zero_combine_compare_word64(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_zero_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareWord64Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                875,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_zero_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_one_combine_compare_word32(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareWord32Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                928,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_one_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_one_combine_compare_word64(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareWord64Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                933,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_one_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_thirty_two_combine_compare_word32(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT32_CMP_OPCODES.p(),
            Some(MachineType::Uint32),
            UINT32_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_thirty_two_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareWord32Logic3ThirtyTwo".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 986)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 986), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 986), UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_thirty_two_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_thirty_two_combine_compare_word64(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            INT64_CMP_OPCODES.p(),
            Some(MachineType::Uint64),
            UINT64_TEST_VECTOR.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_thirty_two_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareWord64Logic3ThirtyTwo".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 992)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 992), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 992), UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_thirty_two_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
impl TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    pub unsafe fn test_body(this: *mut Self) {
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
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            rt::object!(
                zone = Zone::construct(
                    Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    c"TestBody".as_ptr()
                )
            );
            rt::object!(
                m = RawMachineAssemblerTester::<u32>::construct_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    zone,
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32()
                )
            );
            let mut gen_ =
                CombineCompareWord32::<4, 4, 5>::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
            let mut inputs = array::<OpIndex, 4> {
                __elems: [
                    RawMachineAssemblerTester::<u32>::parameter(m, 0),
                    RawMachineAssemblerTester::<u32>::parameter(m, 1),
                    RawMachineAssemblerTester::<u32>::parameter(m, 2),
                    RawMachineAssemblerTester::<u32>::parameter(m, 3),
                ],
            };
            CombineCompares::<4, u32, 4, 5>::build_graph::<{ CombineCompares::<4, u32, 4, 5>::NUM_COMPARES }>(
                &raw mut gen_.base,
                &raw mut inputs,
            );
            let range = ValueHelper::uint32_vector();
            for a in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::uint32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                    let expected = CombineCompares::<4, u32, 4, 5>::expected(&raw mut gen_.base, &raw mut call_inputs);
                    let actual = CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                    check_eq_2!(expected, actual, c"expected == actual");
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1012,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareMaxDepthTest>,
                    UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthTest,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTestCombineCompareMaxDepthTest,
                >::new_turboshaft_compare_combine_test_combine_compare_max_depth_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_VTABLE);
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
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareMaxDepthTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareMaxDepthTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareMaxDepthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareMaxDepthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    pub unsafe fn test_body(this: *mut Self) {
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
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
                rt::object!(
                    zone = Zone::construct(
                        Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                        c"TestBody".as_ptr()
                    )
                );
                rt::object!(
                    m = RawMachineAssemblerTester::<u32>::construct_machine_type(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        zone,
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32()
                    )
                );
                let mut gen_ = CombineCompareWord32::<4, 4, 5>::new(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = array::<OpIndex, 4> {
                    __elems: [
                        RawMachineAssemblerTester::<u32>::parameter(m, 0),
                        RawMachineAssemblerTester::<u32>::parameter(m, 1),
                        RawMachineAssemblerTester::<u32>::parameter(m, 2),
                        RawMachineAssemblerTester::<u32>::parameter(m, 3),
                    ],
                };
                CombineCompares::<4, u32, 4, 5>::build_graph::<{ CombineCompares::<4, u32, 4, 5>::NUM_COMPARES }>(
                    &raw mut gen_.base,
                    &raw mut inputs,
                );
                let range = ValueHelper::uint32_vector();
                for a in rt::values(range.begin(), range.end()) {
                    let range_2 = ValueHelper::uint32_vector();
                    for b in rt::values(range_2.begin(), range_2.end()) {
                        let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                        let expected =
                            CombineCompares::<4, u32, 4, 5>::expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                        check_eq_2!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_branches_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareBranchesMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1050,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_branches_max_depth_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    pub unsafe fn test_body(this: *mut Self) {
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
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
                rt::object!(
                    zone = Zone::construct(
                        Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                        c"TestBody".as_ptr()
                    )
                );
                rt::object!(
                    m = RawMachineAssemblerTester::<u32>::construct_machine_type(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        zone,
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint32()
                    )
                );
                let mut gen_ = CombineCompareWord32::<5, 5, 6>::new(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = array::<OpIndex, 4> {
                    __elems: [
                        RawMachineAssemblerTester::<u32>::parameter(m, 0),
                        RawMachineAssemblerTester::<u32>::parameter(m, 1),
                        RawMachineAssemblerTester::<u32>::parameter(m, 2),
                        RawMachineAssemblerTester::<u32>::parameter(m, 3),
                    ],
                };
                CombineCompares::<5, u32, 5, 6>::build_graph_5(&raw mut gen_.base, &raw mut inputs);
                let range = ValueHelper::uint32_vector();
                for a in rt::values(range.begin(), range.end()) {
                    let range_2 = ValueHelper::uint32_vector();
                    for b in rt::values(range_2.begin(), range_2.end()) {
                        let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                        let expected =
                            CombineCompares::<5, u32, 5, 6>::expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                        check_eq_2!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_max_depth_plus_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareMaxDepthPlusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1089,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_max_depth_plus_one_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(
            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                zone,
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let cmp1 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 0)),
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 1)),
        );
        let cmp2 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 0)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    1024,
                ),
            ),
        );
        let cmp3 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 2)),
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 3)),
        );
        let cmp4 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 2)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    4096,
                ),
            ),
        );
        let cmp5 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 0)),
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 3)),
        );
        let cmp6 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than_or_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 1)),
            ConstOrV::<Word32, u32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 2)),
        );
        let logic1 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(cmp1),
            ConstOrV::<Word32, u32>::from_v(cmp2),
        );
        let logic2 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_or(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(cmp3),
            ConstOrV::<Word32, u32>::from_v(cmp4),
        );
        let logic3 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(cmp5),
            ConstOrV::<Word32, u32>::from_v(cmp6),
        );
        let cmp7 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(logic1),
            ConstOrV::<Word32, u32>::from_v(logic2),
        );
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_or(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_v(cmp7),
                ConstOrV::<Word32, u32>::from_v(logic3),
            )
            .base,
        );
        for a in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
            for b in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                for c in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                    for d in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                        let result = CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, c, d);
                        let expected: u32 = run(a, b, c, d);
                        check_eq_2!(result, expected, c"result == expected");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_two_logic_inputs_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombineCompareTwoLogicInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1132,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest>,
                        UniquePtrTurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest,
                    >(TestFactoryImpl::<
                        TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest,
                    >::new_turboshaft_compare_combine_test_combine_compare_two_logic_inputs_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    pub base: TestWithIsolateAndZone,
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(
            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                zone,
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Float32(),
                MachineType::Float64()
            )
        );
        let a = V::<Word32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 0));
        let b = V::<Word32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 1));
        let c = V::<Float32>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 2));
        let d = V::<Float64>::from_op_index(RawMachineAssemblerTester::<u32>::parameter(m, 3));
        let fcmp0 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_less_than_or_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Float32, f32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0.0f64 as f32,
                ),
            ),
            ConstOrV::<Float32, f32>::from_v(c),
        );
        let icmp0 = RawMachineAssemblerTester::<u32>::int32_greater_than_or_equal(m, b, a);
        let and0 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_or(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(fcmp0),
            ConstOrV::<Word32, u32>::from_v(icmp0),
        );
        let fcmp1 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Float32, f32>::from_v(c),
            ConstOrV::<Float32, f32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    -1.0f64 as f32,
                ),
            ),
        );
        let or0 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_or(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(and0),
            ConstOrV::<Word32, u32>::from_v(fcmp1),
        );
        let icmp1 = RawMachineAssemblerTester::<u32>::uint32_greater_than(m, b, a);
        let and1 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(or0),
            ConstOrV::<Word32, u32>::from_v(icmp1),
        );
        let fcmp2 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Float64, f64>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    1.0,
                ),
            ),
            ConstOrV::<Float64, f64>::from_v(d),
        );
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_or(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_v(and1),
                ConstOrV::<Word32, u32>::from_v(fcmp2),
            )
            .base,
        );
        for a in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
            for b in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                for c in rt::values((*FLOAT32_TEST_VECTOR.p()).begin(), (*FLOAT32_TEST_VECTOR.p()).end()) {
                    for d in rt::values((*FLOAT64_TEST_VECTOR.p()).begin(), (*FLOAT64_TEST_VECTOR.p()).end()) {
                        let result = CallHelper::<u32>::call_8::<u32, f32, f64>(m as *mut CallHelper<u32>, a, b, c, d);
                        let expected = run(a, b, c, d) as u32;
                        check_eq_2!(result, expected, c"result == expected");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float_and_int_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombineCompareFloatAndIntMaxDepth".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1191)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 1191), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(), 1191), UniquePtrTurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>, UniquePtrTurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>(TestFactoryImpl::<TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_float_and_int_max_depth_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestVtable {
        destroy: TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest::destroy,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
