// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use crate::lib::array::{ArrayWord32_1, ArrayWord32_2, ArrayWord32_3, ArrayWord32_6, array};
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
    UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq_2, unreachable};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, FloatWithBits, OpIndex, V, WordWithBits,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{Call_4, FromAddress_3, GeneratedCode_5};
use crate::src::handles::handles::HandleScope;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{CSignature, VerifyParams_2};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    CompareWrapper, IntBinopWrapper, RawMachineAssemblerTesterVtable, TurboshaftBinop, TurboshaftComparison,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLoadStoreSimplificationReducer_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static LOGIC_OPCODES: rt::Const<[TurboshaftBinop; 2]> =
    rt::Const::new([TurboshaftBinop::Word32BitwiseAnd, TurboshaftBinop::Word32BitwiseOr]);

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

pub static FLOAT32_CMP_OPCODES: rt::Const<array<TurboshaftComparison, 3>> =
    rt::Const::new(array::<TurboshaftComparison, 3> {
        __elems: [
            TurboshaftComparison::Float32Equal,
            TurboshaftComparison::Float32LessThan,
            TurboshaftComparison::Float32LessThanOrEqual,
        ],
    });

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
        __size: 13,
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
        __size: 16,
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
        __size: 16,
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
        __size: 15,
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
//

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineComparesVtable<const NUM_LOGIC: u32, CompareType, const N: usize, const M: usize> {
    pub vptr: *const rt::Table,
    pub m: *mut RawMachineAssemblerTesterVtable<u32>,
    pub graph_shape: GraphShape,
    pub invert_pattern: InvertPattern,
    pub branch_pattern: BranchPattern,
    pub blocka: *mut Block,
    pub blockb: *mut Block,
    pub logic_ops: array<TurboshaftBinop, N>,
    pub compare_ops: array<TurboshaftComparison, M>,
    pub _of: std::marker::PhantomData<CompareType>,
}

pub type CombineCompares1F64 = CombineComparesVtable<1, f64, 1, 2>;

pub type CombineCompares1F32 = CombineComparesVtable<1, f32, 1, 2>;

pub type CombineCompares1U32 = CombineComparesVtable<1, u32, 1, 2>;

pub type CombineCompares1Usize = CombineComparesVtable<1, usize, 1, 2>;

pub type CombineCompares2F64 = CombineComparesVtable<2, f64, 2, 3>;

pub type CombineCompares2F32 = CombineComparesVtable<2, f32, 2, 3>;

pub type CombineCompares2U32 = CombineComparesVtable<2, u32, 2, 3>;

pub type CombineCompares2Usize = CombineComparesVtable<2, usize, 2, 3>;

pub type CombineCompares3U32 = CombineComparesVtable<3, u32, 3, 4>;

pub type CombineCompares3Usize = CombineComparesVtable<3, usize, 3, 4>;

pub type CombineCompares4 = CombineComparesVtable<4, u32, 4, 5>;

pub type CombineCompares5 = CombineComparesVtable<5, u32, 5, 6>;

pub const NUM_INPUTS: u32 = 4;

pub const NUM_COMPARES_1: u32 = 1 + 1;

pub const NUM_COMPARES_2: u32 = 2 + 1;

pub const NUM_COMPARES_3: u32 = 3 + 1;

impl CombineCompares4 {
    pub const NUM_COMPARES: u32 = 4 + 1;

    // a       b    c       d    a        b       NUM_INPUTS = 4
    // |       |    |       |    |        |
    // |       |    |       |    |        |
    // -> cmp <-    -> cmp <-    -> cmp <-        NUM_COMPARES = 3
    //     |            |            |
    //     --> logic <--             |            ---------
    //           |                   |            NumLogic = 2
    //           ------> logic <-----             ---------

    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 4>,
        compare_ops: array<TurboshaftComparison, 5>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES4_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected_4(this: *mut Self, inputs: *mut array<u32, 4>) -> u32 {
        rt::local!(compare_results, array<u32, 5>);
        for i in 0..Self::NUM_COMPARES {
            let cmp_lhs = *array::<u32, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<u32, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_4::eval_compare(
                this as *const CombineCompareWord32_4,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 5>::index(compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 5>::index(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine =
            logicw.eval(*array::<u32, 5>::index(compare_results, 0), *array::<u32, 5>::index(compare_results, 1));
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..4u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 5>::at(compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let mut first_layer_logic = array::<u32, 2> { __elems: [first_combine, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 2>::index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 5>::at(compare_results, (2 * i) as usize),
                    *array::<u32, 5>::at(compare_results, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 2>::at(&raw mut first_layer_logic, i as usize);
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

impl CombineCompares5 {
    pub const NUM_COMPARES: u32 = 5 + 1;

    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 5>,
        compare_ops: array<TurboshaftComparison, 6>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES5_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn build_graph_5(this: *mut Self, inputs: *mut array<OpIndex, 4>) {
        let mut compares = ArrayWord32_6::new_2();
        for i in 0..Self::NUM_COMPARES {
            let a = *array::<OpIndex, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *ArrayWord32_6::index(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *ArrayWord32_6::index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *ArrayWord32_6::index(&raw mut compares, 0),
            *ArrayWord32_6::index(&raw mut compares, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::make_not_logic(this, combine);
                }
                combine = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *ArrayWord32_6::at(&raw mut compares, (i + 1) as usize),
                    combine,
                );
            }
            Self::generate_return(this, combine);
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let mut first_layer_logic =
                ArrayWord32_3 { __elems: [first_combine, V::<WordWithBits<32>>::new(), V::<WordWithBits<32>>::new()] };
            for i in 1..num_first_layer_logic {
                *ArrayWord32_3::index(&raw mut first_layer_logic, i as usize) = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *ArrayWord32_6::at(&raw mut compares, (2 * i) as usize),
                    *ArrayWord32_6::at(&raw mut compares, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::make_not_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *ArrayWord32_3::at(&raw mut first_layer_logic, i as usize);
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
    pub unsafe fn expected_5(this: *mut Self, inputs: *mut array<u32, 4>) -> u32 {
        rt::local!(compare_results, array<u32, 6>);
        for i in 0..Self::NUM_COMPARES {
            let cmp_lhs = *array::<u32, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<u32, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_5::eval_compare(
                this as *const CombineCompareWord32_5,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 6>::index(compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 6>::index(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine =
            logicw.eval(*array::<u32, 6>::index(compare_results, 0), *array::<u32, 6>::index(compare_results, 1));
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 6>::at(compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let mut first_layer_logic = array::<u32, 3> { __elems: [first_combine, 0, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 3>::index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 6>::at(compare_results, (2 * i) as usize),
                    *array::<u32, 6>::at(compare_results, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 3>::at(&raw mut first_layer_logic, i as usize);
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

impl CombineCompares1F64 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES1_F64_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares1F32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES1_F32_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares1U32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES1_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares1Usize {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES1_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares2F64 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES2_F64_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares2F32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES2_F32_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares2U32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES2_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares2Usize {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES2_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares3U32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 3>,
        compare_ops: array<TurboshaftComparison, 4>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES3_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares3Usize {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTesterVtable<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 3>,
        compare_ops: array<TurboshaftComparison, 4>,
    ) -> Self {
        Self {
            vptr: &raw const COMBINE_COMPARES3_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl<const NUM_LOGIC: u32, CompareType: Copy, const N: usize, const M: usize>
    CombineComparesVtable<NUM_LOGIC, CompareType, N, M>
{
    #[inline]
    pub unsafe fn generate_return(this: *mut Self, combine: V<WordWithBits<32>>) {
        if matches!(Self::branch_pattern(this), BranchPattern::None) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, combine.base);
        } else {
            (*this).blocka =
                AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*Self::m(this)).base_assembler);
            (*this).blockb =
                AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*Self::m(this)).base_assembler);
            if matches!(Self::branch_pattern(this), BranchPattern::Direct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::branch_word32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, combine, Self::blocka(this), Self::blockb(this), BranchHint::None);
            } else if matches!(Self::branch_pattern(this), BranchPattern::EqualZero) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::branch_word32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_equal(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(combine), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0))), Self::blocka(this), Self::blockb(this), BranchHint::None);
            } else {
                let cond =
                    Self::make_not(
                        this,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >::word32_equal(
                            &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                                >,
                            ConstOrVWord32::from_v(combine),
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                                    >,
                                0,
                            )),
                        ),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::branch_word32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, cond, Self::blocka(this), Self::blockb(this), BranchHint::None);
            }
            AssemblerLoadStoreSimplificationReducer_2::bind(
                &raw mut (*Self::m(this)).base_assembler,
                Self::blocka(this),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base);
            AssemblerLoadStoreSimplificationReducer_2::bind(
                &raw mut (*Self::m(this)).base_assembler,
                Self::blockb(this),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base);
        }
    }

    #[inline]
    pub unsafe fn make_binop(
        this: *mut Self,
        op: TurboshaftBinop,
        lhs: V<WordWithBits<32>>,
        rhs: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        match op {
            TurboshaftBinop::Word32BitwiseAnd => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_bitwise_and(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_v(lhs),
                ConstOrVWord32::from_v(rhs),
            ),
            TurboshaftBinop::Word32BitwiseOr => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_bitwise_or(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_v(lhs),
                ConstOrVWord32::from_v(rhs),
            ),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn make_compare(
        this: *mut Self,
        op: TurboshaftComparison,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V<WordWithBits<32>> {
        match op {
            TurboshaftComparison::TaggedEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(lhs),
                ConstOrVWord32::from_op_index(rhs),
            ),
            TurboshaftComparison::Word32Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(lhs),
                ConstOrVWord32::from_op_index(rhs),
            ),
            TurboshaftComparison::Int32LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int32_less_than(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(lhs),
                ConstOrVWord32::from_op_index(rhs),
            ),
            TurboshaftComparison::Int32LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int32_less_than_or_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(lhs),
                ConstOrVWord32::from_op_index(rhs),
            ),
            TurboshaftComparison::Uint32LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint32_less_than(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(lhs),
                ConstOrVWord32::from_op_index(rhs),
            ),
            TurboshaftComparison::Uint32LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint32_less_than_or_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(lhs),
                ConstOrVWord32::from_op_index(rhs),
            ),
            TurboshaftComparison::Word64Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(lhs),
                ConstOrVWord64::from_op_index(rhs),
            ),
            TurboshaftComparison::Int64LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int64_less_than(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(lhs),
                ConstOrVWord64::from_op_index(rhs),
            ),
            TurboshaftComparison::Int64LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int64_less_than_or_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(lhs),
                ConstOrVWord64::from_op_index(rhs),
            ),
            TurboshaftComparison::Uint64LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint64_less_than(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(lhs),
                ConstOrVWord64::from_op_index(rhs),
            ),
            TurboshaftComparison::Uint64LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint64_less_than_or_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(lhs),
                ConstOrVWord64::from_op_index(rhs),
            ),
            TurboshaftComparison::Float32Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(lhs),
                ConstOrVFloat32::from_op_index(rhs),
            ),
            TurboshaftComparison::Float32LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_less_than(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(lhs),
                ConstOrVFloat32::from_op_index(rhs),
            ),
            TurboshaftComparison::Float32LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_less_than_or_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(lhs),
                ConstOrVFloat32::from_op_index(rhs),
            ),
            TurboshaftComparison::Float64Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(lhs),
                ConstOrVFloat64::from_op_index(rhs),
            ),
            TurboshaftComparison::Float64LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_less_than(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(lhs),
                ConstOrVFloat64::from_op_index(rhs),
            ),
            TurboshaftComparison::Float64LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_less_than_or_equal(
                &raw mut (*Self::m(this)).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(lhs),
                ConstOrVFloat64::from_op_index(rhs),
            ),
        }
    }

    #[inline]
    pub unsafe fn make_not(this: *mut Self, node: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_equal(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(node), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*Self::m(this)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0)))
    }

    #[inline]
    pub unsafe fn make_not_compare(this: *mut Self, node: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        let inverted = Self::make_not(this, node);
        if matches!(Self::invert_pattern(this), InvertPattern::InvertCompareDouble) {
            Self::make_not(this, inverted)
        } else {
            inverted
        }
    }

    #[inline]
    pub unsafe fn make_not_logic(this: *mut Self, node: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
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
        array<V<WordWithBits<32>>, M>: crate::lib::array::New,
    {
        let mut compares = <array<V<WordWithBits<32>>, M> as crate::lib::array::New>::new();
        for i in 0..K {
            let a = *array::<OpIndex, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<V<WordWithBits<32>>, M>::index(&raw mut compares, i as usize) =
                    Self::make_not_compare(this, cmp);
            } else {
                *array::<V<WordWithBits<32>>, M>::index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *array::<V<WordWithBits<32>>, M>::index(&raw mut compares, 0),
            *array::<V<WordWithBits<32>>, M>::index(&raw mut compares, 1),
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
                    *array::<V<WordWithBits<32>>, M>::at(&raw mut compares, (i + 1) as usize),
                    combine,
                );
            }
            Self::generate_return(this, combine);
        } else {
            let num_first_layer_logic = K / 2;
            let mut first_layer_logic = ArrayWord32_2 { __elems: [first_combine, V::<WordWithBits<32>>::new()] };
            for i in 1..num_first_layer_logic {
                *ArrayWord32_2::index(&raw mut first_layer_logic, i as usize) = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<WordWithBits<32>>, M>::at(&raw mut compares, (2 * i) as usize),
                    *array::<V<WordWithBits<32>>, M>::at(&raw mut compares, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::make_not_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *ArrayWord32_2::at(&raw mut first_layer_logic, i as usize);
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
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTesterVtable<u32> { (*this).m }

    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape }

    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern }

    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern }

    #[inline]
    pub unsafe fn logic_opcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array::<TurboshaftBinop, N>::at_const(&raw const (*this).logic_ops, i as usize)
    }

    #[inline]
    pub unsafe fn compare_opcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array::<TurboshaftComparison, M>::at_const(&raw const (*this).compare_ops, i as usize)
    }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb }
}

impl<CompareType: Copy> CombineComparesVtable<1, CompareType, 1, 2> {
    #[inline]
    pub unsafe fn build_graph_op_index(this: *mut Self, inputs: *mut array<OpIndex, 4>) {
        let mut compares = ArrayWord32_2::new();
        for i in 0..NUM_COMPARES_1 {
            let a = *array::<OpIndex, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *ArrayWord32_2::index(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *ArrayWord32_2::index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *ArrayWord32_2::index(&raw mut compares, 0),
            *ArrayWord32_2::index(&raw mut compares, 1),
        );
        if Self::should_invert_logic(this) {
            Self::generate_return(this, Self::make_not_logic(this, first_combine));
            return;
        }
        Self::generate_return(this, first_combine);
    }

    #[inline]
    pub unsafe fn expected_array_ref<T: Copy>(this: *mut Self, inputs: *mut array<CompareType, 4>) -> u32
    where
        T: EvalCompare<CompareType>,
    {
        let mut compare_results = rt::room!(array<u32, 2>);
        for i in 0..NUM_COMPARES_1 {
            let cmp_lhs = *array::<CompareType, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<CompareType, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res: u32 =
                <T as EvalCompare<CompareType>>::eval_compare(this as *const T, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 2>::index(&raw mut compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 2>::index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let mut first_combine = logicw.eval(
            *array::<u32, 2>::index(&raw mut compare_results, 0),
            *array::<u32, 2>::index(&raw mut compare_results, 1),
        );
        if Self::should_invert_logic(this) {
            first_combine = Self::invert_logic(this, first_combine);
        }
        Self::expected_return(this, first_combine)
    }
}

impl<CompareType: Copy> CombineComparesVtable<2, CompareType, 2, 3> {
    #[inline]
    pub unsafe fn build_graph_op_index_2(this: *mut Self, inputs: *mut array<OpIndex, 4>) {
        let mut compares = ArrayWord32_3::new();
        for i in 0..NUM_COMPARES_2 {
            let a = *array::<OpIndex, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *ArrayWord32_3::index(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *ArrayWord32_3::index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *ArrayWord32_3::index(&raw mut compares, 0),
            *ArrayWord32_3::index(&raw mut compares, 1),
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
                    *ArrayWord32_3::at(&raw mut compares, (i + 1) as usize),
                    combine,
                );
            }
            Self::generate_return(this, combine);
        } else {
            let num_first_layer_logic = NUM_COMPARES_2 / 2;
            let mut first_layer_logic = ArrayWord32_1 { __elems: [first_combine] };
            for i in 1..num_first_layer_logic {
                *ArrayWord32_1::index(&raw mut first_layer_logic, i as usize) = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *ArrayWord32_3::at(&raw mut compares, 2u32.wrapping_mul(i) as usize),
                    *ArrayWord32_3::at(&raw mut compares, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::make_not_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *ArrayWord32_1::at(&raw mut first_layer_logic, i as usize);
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
    pub unsafe fn expected_array_ref_2<T: Copy>(this: *mut Self, inputs: *mut array<CompareType, 4>) -> u32
    where
        T: EvalCompare_2<CompareType>,
    {
        let mut compare_results = rt::room!(array<u32, 3>);
        for i in 0..NUM_COMPARES_2 {
            let cmp_lhs = *array::<CompareType, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<CompareType, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res: u32 =
                <T as EvalCompare_2<CompareType>>::eval_compare(this as *const T, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 3>::index(&raw mut compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 3>::index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine = logicw.eval(
            *array::<u32, 3>::index(&raw mut compare_results, 0),
            *array::<u32, 3>::index(&raw mut compare_results, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 3>::at(&raw mut compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = NUM_COMPARES_2 / 2;
            let mut first_layer_logic = array::<u32, 1> { __elems: [first_combine] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 1>::index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 3>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array::<u32, 3>::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 1>::at(&raw mut first_layer_logic, i as usize);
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

impl<CompareType: Copy> CombineComparesVtable<3, CompareType, 3, 4> {
    #[inline]
    pub unsafe fn expected<T: Copy>(this: *mut Self, inputs: *mut array<CompareType, 4>) -> u32
    where
        T: EvalCompare_3<CompareType>,
    {
        let mut compare_results = rt::room!(array<u32, 4>);
        for i in 0..NUM_COMPARES_3 {
            let cmp_lhs = *array::<CompareType, 4>::at(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<CompareType, 4>::at(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res: u32 =
                <T as EvalCompare_3<CompareType>>::eval_compare(this as *const T, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 4>::index(&raw mut compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 4>::index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine = logicw.eval(
            *array::<u32, 4>::index(&raw mut compare_results, 0),
            *array::<u32, 4>::index(&raw mut compare_results, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 4>::at(&raw mut compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = NUM_COMPARES_3 / 2;
            let mut first_layer_logic = array::<u32, 2> { __elems: [first_combine, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 2>::index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 4>::at(&raw mut compare_results, (2 * i) as usize),
                    *array::<u32, 4>::at(&raw mut compare_results, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 2>::at(&raw mut first_layer_logic, i as usize);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineComparesVtable_2<const NUM_LOGIC: u32, CompareType, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(
        *const CombineComparesVtable<NUM_LOGIC, CompareType, N, M>,
        *mut CompareWrapper,
        CompareType,
        CompareType,
    ) -> u32,
    pub zero: unsafe fn(*const CombineComparesVtable<NUM_LOGIC, CompareType, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineComparesVtable<NUM_LOGIC, CompareType, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineComparesVtable<NUM_LOGIC, CompareType, N, M>) -> OpIndex,
}

pub type CombineComparesVtable1F64 = CombineComparesVtable_2<1, f64, 1, 2>;

pub static COMBINE_COMPARES1_F64_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable1F64>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable1F64 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable1F32 = CombineComparesVtable_2<1, f32, 1, 2>;

pub static COMBINE_COMPARES1_F32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable1F32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable1F32 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable1U32 = CombineComparesVtable_2<1, u32, 1, 2>;

pub static COMBINE_COMPARES1_U32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable1U32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable1U32 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable1Usize = CombineComparesVtable_2<1, usize, 1, 2>;

pub static COMBINE_COMPARES1_USIZE_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable1Usize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable1Usize {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable2F64 = CombineComparesVtable_2<2, f64, 2, 3>;

pub static COMBINE_COMPARES2_F64_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable2F64>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable2F64 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable2F32 = CombineComparesVtable_2<2, f32, 2, 3>;

pub static COMBINE_COMPARES2_F32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable2F32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable2F32 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable2U32 = CombineComparesVtable_2<2, u32, 2, 3>;

pub static COMBINE_COMPARES2_U32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable2U32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable2U32 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable2Usize = CombineComparesVtable_2<2, usize, 2, 3>;

pub static COMBINE_COMPARES2_USIZE_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable2Usize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable2Usize {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable3U32 = CombineComparesVtable_2<3, u32, 3, 4>;

pub static COMBINE_COMPARES3_U32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable3U32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable3U32 {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable3Usize = CombineComparesVtable_2<3, usize, 3, 4>;

pub static COMBINE_COMPARES3_USIZE_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable3Usize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineComparesVtable3Usize {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineComparesVtable4 = CombineComparesVtable_2<4, u32, 4, 5>;

pub static COMBINE_COMPARES4_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable4>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CombineComparesVtable4 {
        eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
        zero: |p0| rt::pure_virtual(),
        one: |p0| rt::pure_virtual(),
        thirty_two: |p0| rt::pure_virtual(),
    },
},));

pub type CombineComparesVtable5 = CombineComparesVtable_2<5, u32, 5, 6>;

pub static COMBINE_COMPARES5_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable5>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CombineComparesVtable5 {
        eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
        zero: |p0| rt::pure_virtual(),
        one: |p0| rt::pure_virtual(),
        thirty_two: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineComparesVtable<NUM_LOGIC, u32, N, M>,
}

pub type CombineCompareWord32_1 = CombineCompareWord32<1, 1, 2>;

pub trait New: Sized {
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self;
}

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares1U32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD32_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares1U32::m(this as *const CombineCompares1U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares1U32::m(this as *const CombineCompares1U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares1U32::m(this as *const CombineCompares1U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

pub type CombineCompareWord32_2_2 = CombineCompareWord32<2, 2, 3>;

pub trait New_2: Sized {
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self;
}

impl CombineCompareWord32_2_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares2U32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares2U32::m(this as *const CombineCompares2U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares2U32::m(this as *const CombineCompares2U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares2U32::m(this as *const CombineCompares2U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

pub type CombineCompareWord32_3 = CombineCompareWord32<3, 3, 4>;

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 3>,
        p6: array<TurboshaftComparison, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares3U32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD32_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares3U32::m(this as *const CombineCompares3U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares3U32::m(this as *const CombineCompares3U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares3U32::m(this as *const CombineCompares3U32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

pub type CombineCompareWord32_4 = CombineCompareWord32<4, 4, 5>;

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 4>,
        p6: array<TurboshaftComparison, 5>,
    ) -> Self {
        let mut this = Self { base: CombineCompares4::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD32_4_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares4::m(this as *const CombineCompares4)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares4::m(this as *const CombineCompares4)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares4::m(this as *const CombineCompares4)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

pub type CombineCompareWord32_5 = CombineCompareWord32<5, 5, 6>;

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 5>,
        p6: array<TurboshaftComparison, 6>,
    ) -> Self {
        let mut this = Self { base: CombineCompares5::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD32_5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares5::m(this as *const CombineCompares5)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares5::m(this as *const CombineCompares5)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*CombineCompares5::m(this as *const CombineCompares5)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

impl New for CombineCompareWord32_1 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        CombineCompareWord32_1::new(p1, p2, p3, p4, p5, p6)
    }
}

impl New_2 for CombineCompareWord32_2_2 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        CombineCompareWord32_2_2::new(p1, p2, p3, p4, p5, p6)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_2<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>, *mut CompareWrapper, u32, u32) -> u32,
    pub zero: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareWord32<NUM_LOGIC, N, M>) -> OpIndex,
}

pub type CombineCompareWord32Vtable1 = CombineCompareWord32_2<1, 1, 2>;

pub static COMBINE_COMPARE_WORD32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable1>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable1 {
            eval_compare: CombineCompareWord32_1::eval_compare,
            zero: CombineCompareWord32_1::zero,
            one: CombineCompareWord32_1::one,
            thirty_two: CombineCompareWord32_1::thirty_two,
        },
    },));

pub type CombineCompareWord32Vtable2 = CombineCompareWord32_2<2, 2, 3>;

pub static COMBINE_COMPARE_WORD32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable2 {
            eval_compare: CombineCompareWord32_2_2::eval_compare,
            zero: CombineCompareWord32_2_2::zero,
            one: CombineCompareWord32_2_2::one,
            thirty_two: CombineCompareWord32_2_2::thirty_two,
        },
    },));

pub type CombineCompareWord32Vtable3 = CombineCompareWord32_2<3, 3, 4>;

pub static COMBINE_COMPARE_WORD32_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable3 {
            eval_compare: CombineCompareWord32_3::eval_compare,
            zero: CombineCompareWord32_3::zero,
            one: CombineCompareWord32_3::one,
            thirty_two: CombineCompareWord32_3::thirty_two,
        },
    },));

pub type CombineCompareWord32Vtable4 = CombineCompareWord32_2<4, 4, 5>;

pub static COMBINE_COMPARE_WORD32_4_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable4 {
            eval_compare: CombineCompareWord32_4::eval_compare,
            zero: CombineCompareWord32_4::zero,
            one: CombineCompareWord32_4::one,
            thirty_two: CombineCompareWord32_4::thirty_two,
        },
    },));

pub type CombineCompareWord32Vtable5 = CombineCompareWord32_2<5, 5, 6>;

pub static COMBINE_COMPARE_WORD32_5_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable5>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable5 {
            eval_compare: CombineCompareWord32_5::eval_compare,
            zero: CombineCompareWord32_5::zero,
            one: CombineCompareWord32_5::one,
            thirty_two: CombineCompareWord32_5::thirty_two,
        },
    },));

pub trait EvalCompare<T>: Sized {
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: T, rhs: T) -> u32;
}

pub trait EvalCompare_2<T>: Sized {
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: T, rhs: T) -> u32;
}

pub trait EvalCompare_3<T>: Sized {
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: T, rhs: T) -> u32;
}

impl EvalCompare<u32> for CombineCompareWord32_1 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        CombineCompareWord32_1::eval_compare(this, cmpw, lhs, rhs)
    }
}

impl EvalCompare_2<u32> for CombineCompareWord32_2_2 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        CombineCompareWord32_2_2::eval_compare(this, cmpw, lhs, rhs)
    }
}

impl EvalCompare_3<u32> for CombineCompareWord32_3 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        CombineCompareWord32_3::eval_compare(this, cmpw, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineComparesVtable<NUM_LOGIC, usize, N, M>,
}

pub type CombineCompareWord64_1 = CombineCompareWord64<1, 1, 2>;

impl CombineCompareWord64_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares1Usize::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD64_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares1Usize::m(this as *const CombineCompares1Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares1Usize::m(this as *const CombineCompares1Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares1Usize::m(this as *const CombineCompares1Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

pub type CombineCompareWord64_2_2 = CombineCompareWord64<2, 2, 3>;

impl CombineCompareWord64_2_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares2Usize::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares2Usize::m(this as *const CombineCompares2Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares2Usize::m(this as *const CombineCompares2Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares2Usize::m(this as *const CombineCompares2Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

pub type CombineCompareWord64_3 = CombineCompareWord64<3, 3, 4>;

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 3>,
        p6: array<TurboshaftComparison, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares3Usize::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_WORD64_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares3Usize::m(this as *const CombineCompares3Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares3Usize::m(this as *const CombineCompares3Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*CombineCompares3Usize::m(this as *const CombineCompares3Usize)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32).base
    }
}

impl New for CombineCompareWord64_1 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        CombineCompareWord64_1::new(p1, p2, p3, p4, p5, p6)
    }
}

impl New_2 for CombineCompareWord64_2_2 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        CombineCompareWord64_2_2::new(p1, p2, p3, p4, p5, p6)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_2<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>, *mut CompareWrapper, usize, usize) -> u32,
    pub zero: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareWord64<NUM_LOGIC, N, M>) -> OpIndex,
}

pub type CombineCompareWord64Vtable1 = CombineCompareWord64_2<1, 1, 2>;

pub static COMBINE_COMPARE_WORD64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable1>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64Vtable1 {
            eval_compare: CombineCompareWord64_1::eval_compare,
            zero: CombineCompareWord64_1::zero,
            one: CombineCompareWord64_1::one,
            thirty_two: CombineCompareWord64_1::thirty_two,
        },
    },));

pub type CombineCompareWord64Vtable2 = CombineCompareWord64_2<2, 2, 3>;

pub static COMBINE_COMPARE_WORD64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64Vtable2 {
            eval_compare: CombineCompareWord64_2_2::eval_compare,
            zero: CombineCompareWord64_2_2::zero,
            one: CombineCompareWord64_2_2::one,
            thirty_two: CombineCompareWord64_2_2::thirty_two,
        },
    },));

pub type CombineCompareWord64Vtable3 = CombineCompareWord64_2<3, 3, 4>;

pub static COMBINE_COMPARE_WORD64_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64Vtable3 {
            eval_compare: CombineCompareWord64_3::eval_compare,
            zero: CombineCompareWord64_3::zero,
            one: CombineCompareWord64_3::one,
            thirty_two: CombineCompareWord64_3::thirty_two,
        },
    },));

impl EvalCompare<usize> for CombineCompareWord64_1 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        CombineCompareWord64_1::eval_compare(this, cmpw, lhs, rhs)
    }
}

impl EvalCompare_2<usize> for CombineCompareWord64_2_2 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        CombineCompareWord64_2_2::eval_compare(this, cmpw, lhs, rhs)
    }
}

impl EvalCompare_3<usize> for CombineCompareWord64_3 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        CombineCompareWord64_3::eval_compare(this, cmpw, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32Vtable<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineComparesVtable<NUM_LOGIC, f32, N, M>,
}

pub type CombineCompareFloat32_1 = CombineCompareFloat32Vtable<1, 1, 2>;

impl CombineCompareFloat32_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares1F32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_FLOAT32_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        (*cmpw).float32_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*CombineCompares1F32::m(this as *const CombineCompares1F32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0.0f64 as f32).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*CombineCompares1F32::m(this as *const CombineCompares1F32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1.0f64 as f32).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*CombineCompares1F32::m(this as *const CombineCompares1F32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32.0f64 as f32).base
    }
}

pub type CombineCompareFloat32_2 = CombineCompareFloat32Vtable<2, 2, 3>;

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares2F32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_FLOAT32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        (*cmpw).float32_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*CombineCompares2F32::m(this as *const CombineCompares2F32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0.0f64 as f32).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*CombineCompares2F32::m(this as *const CombineCompares2F32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1.0f64 as f32).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*CombineCompares2F32::m(this as *const CombineCompares2F32)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32.0f64 as f32).base
    }
}

impl New for CombineCompareFloat32_1 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        CombineCompareFloat32_1::new(p1, p2, p3, p4, p5, p6)
    }
}

impl New_2 for CombineCompareFloat32_2 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        CombineCompareFloat32_2::new(p1, p2, p3, p4, p5, p6)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32Vtable_2<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare:
        unsafe fn(*const CombineCompareFloat32Vtable<NUM_LOGIC, N, M>, *mut CompareWrapper, f32, f32) -> u32,
    pub zero: unsafe fn(*const CombineCompareFloat32Vtable<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareFloat32Vtable<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareFloat32Vtable<NUM_LOGIC, N, M>) -> OpIndex,
}

pub type CombineCompareFloat32Vtable1 = CombineCompareFloat32Vtable_2<1, 1, 2>;

pub static COMBINE_COMPARE_FLOAT32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32Vtable1>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat32Vtable1 {
            eval_compare: CombineCompareFloat32_1::eval_compare,
            zero: CombineCompareFloat32_1::zero,
            one: CombineCompareFloat32_1::one,
            thirty_two: CombineCompareFloat32_1::thirty_two,
        },
    },));

pub type CombineCompareFloat32Vtable2 = CombineCompareFloat32Vtable_2<2, 2, 3>;

pub static COMBINE_COMPARE_FLOAT32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32Vtable2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat32Vtable2 {
            eval_compare: CombineCompareFloat32_2::eval_compare,
            zero: CombineCompareFloat32_2::zero,
            one: CombineCompareFloat32_2::one,
            thirty_two: CombineCompareFloat32_2::thirty_two,
        },
    },));

impl EvalCompare<f32> for CombineCompareFloat32_1 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        CombineCompareFloat32_1::eval_compare(this, cmpw, lhs, rhs)
    }
}

impl EvalCompare_2<f32> for CombineCompareFloat32_2 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        CombineCompareFloat32_2::eval_compare(this, cmpw, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64Vtable<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub base: CombineComparesVtable<NUM_LOGIC, f64, N, M>,
}

pub type CombineCompareFloat64_1 = CombineCompareFloat64Vtable<1, 1, 2>;

impl CombineCompareFloat64_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares1F64::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_FLOAT64_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        (*cmpw).float64_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*CombineCompares1F64::m(this as *const CombineCompares1F64)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0.0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*CombineCompares1F64::m(this as *const CombineCompares1F64)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1.0).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*CombineCompares1F64::m(this as *const CombineCompares1F64)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32.0).base
    }
}

pub type CombineCompareFloat64_2 = CombineCompareFloat64Vtable<2, 2, 3>;

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares2F64::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const COMBINE_COMPARE_FLOAT64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        (*cmpw).float64_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*CombineCompares2F64::m(this as *const CombineCompares2F64)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0.0).base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*CombineCompares2F64::m(this as *const CombineCompares2F64)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1.0).base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*CombineCompares2F64::m(this as *const CombineCompares2F64)).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 32.0).base
    }
}

impl New for CombineCompareFloat64_1 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        CombineCompareFloat64_1::new(p1, p2, p3, p4, p5, p6)
    }
}

impl New_2 for CombineCompareFloat64_2 {
    #[inline(always)]
    unsafe fn new(
        p1: *mut RawMachineAssemblerTesterVtable<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        CombineCompareFloat64_2::new(p1, p2, p3, p4, p5, p6)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64Vtable_2<const NUM_LOGIC: u32, const N: usize, const M: usize> {
    pub eval_compare:
        unsafe fn(*const CombineCompareFloat64Vtable<NUM_LOGIC, N, M>, *mut CompareWrapper, f64, f64) -> u32,
    pub zero: unsafe fn(*const CombineCompareFloat64Vtable<NUM_LOGIC, N, M>) -> OpIndex,
    pub one: unsafe fn(*const CombineCompareFloat64Vtable<NUM_LOGIC, N, M>) -> OpIndex,
    pub thirty_two: unsafe fn(*const CombineCompareFloat64Vtable<NUM_LOGIC, N, M>) -> OpIndex,
}

pub type CombineCompareFloat64Vtable1 = CombineCompareFloat64Vtable_2<1, 1, 2>;

pub static COMBINE_COMPARE_FLOAT64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64Vtable1>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat64Vtable1 {
            eval_compare: CombineCompareFloat64_1::eval_compare,
            zero: CombineCompareFloat64_1::zero,
            one: CombineCompareFloat64_1::one,
            thirty_two: CombineCompareFloat64_1::thirty_two,
        },
    },));

pub type CombineCompareFloat64Vtable2 = CombineCompareFloat64Vtable_2<2, 2, 3>;

pub static COMBINE_COMPARE_FLOAT64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64Vtable2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat64Vtable2 {
            eval_compare: CombineCompareFloat64_2::eval_compare,
            zero: CombineCompareFloat64_2::zero,
            one: CombineCompareFloat64_2::one,
            thirty_two: CombineCompareFloat64_2::thirty_two,
        },
    },));

impl EvalCompare<f64> for CombineCompareFloat64_1 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        CombineCompareFloat64_1::eval_compare(this, cmpw, lhs, rhs)
    }
}

impl EvalCompare_2<f64> for CombineCompareFloat64_2 {
    #[inline(always)]
    unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        CombineCompareFloat64_2::eval_compare(this, cmpw, lhs, rhs)
    }
}

pub unsafe fn combine_compare_logic1<const NUM_CMPS: usize, InputType: Copy, Combiner: Copy>(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, NUM_CMPS>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<InputType>,
) where
    Combiner: New + EvalCompare<InputType>,
    CSignature: VerifyParams_2<InputType, InputType, InputType>,
    GeneratedCode_5<
        u32,
        InputType,
        InputType,
        InputType,
        InputType,
        unsafe fn(InputType, InputType, InputType, InputType) -> u32,
    >: FromAddress_3 + Call_4<InputType, InputType, InputType, InputType, u32>,
{
    let shape = GraphShape::Balanced;
    for cmp0 in rt::values(
        array::<TurboshaftComparison, NUM_CMPS>::begin_const(cmp_opcodes).__i,
        array::<TurboshaftComparison, NUM_CMPS>::end_const(cmp_opcodes).__i,
    ) {
        for cmp1 in rt::values(
            array::<TurboshaftComparison, NUM_CMPS>::begin_const(cmp_opcodes).__i,
            array::<TurboshaftComparison, NUM_CMPS>::end_const(cmp_opcodes).__i,
        ) {
            for logic in rt::values_in(LOGIC_OPCODES.p()) {
                for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                    for branch_pattern in rt::values_in(BRANCH_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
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
                        let mut gen_ =
                            <Combiner as New>::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineComparesVtable::<1, InputType, 1, 2>::build_graph_op_index(
                            &raw mut gen_ as *mut CombineComparesVtable<1, InputType, 1, 2>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<InputType, 4> { __elems: [a, b, b, a] };
                                let expected =
                                    CombineComparesVtable::<1, InputType, 1, 2>::expected_array_ref::<Combiner>(
                                        &raw mut gen_ as *mut CombineComparesVtable<1, InputType, 1, 2>,
                                        &raw mut call_inputs,
                                    );
                                let actual = CallHelper::<u32>::call_5::<InputType, InputType, InputType>(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<6, u32, CombineCompareWord32_1>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT32_CMP_OPCODES.p(), Some(MachineType::Uint32), UINT32_TEST_VECTOR.p());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord32Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    730,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                730,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                730,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic1Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord32Logic1Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareWord32Logic1Test,
                >::new_turboshaft_compare_combine_test_combine_compare_word32_logic1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<3, f32, CombineCompareFloat32_1>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), FLOAT32_CMP_OPCODES.p(), Some(MachineType::Float32), FLOAT32_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float32_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareFloat32Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    735,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                735,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic1Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test,
                >::new_turboshaft_compare_combine_test_combine_compare_float32_logic1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareFloat32Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<5, usize, CombineCompareWord64_1>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT64_CMP_OPCODES.p(), Some(MachineType::Uint64), UINT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord64Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    742,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                742,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                742,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic1Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord64Logic1Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareWord64Logic1Test,
                >::new_turboshaft_compare_combine_test_combine_compare_word64_logic1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic1::<3, f64, CombineCompareFloat64_1>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), FLOAT64_CMP_OPCODES.p(), Some(MachineType::Float64), FLOAT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float64_logic1_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareFloat64Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    747,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                747,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                747,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic1Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test,
                >::new_turboshaft_compare_combine_test_combine_compare_float64_logic1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareFloat64Logic1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

pub unsafe fn combine_compare_logic2<const NUM_CMPS: usize, InputType: Copy, Combiner: Copy>(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, NUM_CMPS>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<InputType>,
) where
    Combiner: New_2 + EvalCompare_2<InputType>,
    CSignature: VerifyParams_2<InputType, InputType, InputType>,
    GeneratedCode_5<
        u32,
        InputType,
        InputType,
        InputType,
        InputType,
        unsafe fn(InputType, InputType, InputType, InputType) -> u32,
    >: FromAddress_3 + Call_4<InputType, InputType, InputType, InputType, u32>,
{
    let shape = GraphShape::Unbalanced;
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, NUM_CMPS>::index_const(cmp_opcodes, 2);
    let cmp1 = *array::<TurboshaftComparison, NUM_CMPS>::index_const(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, NUM_CMPS>::index_const(cmp_opcodes, 0);
    let compare_ops = array::<TurboshaftComparison, 3> { __elems: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr()));
                rt::object!(
                    m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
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
                    <Combiner as New_2>::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array::<OpIndex, 4> {
                    __elems: [
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                    ],
                };
                CombineComparesVtable::<2, InputType, 2, 3>::build_graph_op_index_2(
                    &raw mut gen_ as *mut CombineComparesVtable<2, InputType, 2, 3>,
                    &raw mut inputs,
                );
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = array::<InputType, 4> { __elems: [a, b, b, a] };
                        let expected = CombineComparesVtable::<2, InputType, 2, 3>::expected_array_ref_2::<Combiner>(
                            &raw mut gen_ as *mut CombineComparesVtable<2, InputType, 2, 3>,
                            &raw mut call_inputs,
                        );
                        let actual = CallHelper::<u32>::call_5::<InputType, InputType, InputType>(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<6, u32, CombineCompareWord32_2_2>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT32_CMP_OPCODES.p(), Some(MachineType::Uint32), UINT32_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord32Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    798,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                798,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                798,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic2Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord32Logic2Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareWord32Logic2Test,
                >::new_turboshaft_compare_combine_test_combine_compare_word32_logic2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<3, f32, CombineCompareFloat32_2>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), FLOAT32_CMP_OPCODES.p(), Some(MachineType::Float32), FLOAT32_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float32_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareFloat32Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    803,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                803,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                803,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareFloat32Logic2Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test,
                >::new_turboshaft_compare_combine_test_combine_compare_float32_logic2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareFloat32Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT32_LOGIC2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<5, usize, CombineCompareWord64_2_2>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT64_CMP_OPCODES.p(), Some(MachineType::Uint64), UINT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord64Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    810,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                810,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                810,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic2Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord64Logic2Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareWord64Logic2Test,
                >::new_turboshaft_compare_combine_test_combine_compare_word64_logic2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic2::<3, f64, CombineCompareFloat64_2>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), FLOAT64_CMP_OPCODES.p(), Some(MachineType::Float64), FLOAT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float64_logic2_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareFloat64Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    815,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                815,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                815,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareFloat64Logic2Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test,
                >::new_turboshaft_compare_combine_test_combine_compare_float64_logic2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareFloat64Logic2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT64_LOGIC2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

pub unsafe fn combine_compare_logic3_zero_combine_compare_word32(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<u32>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 3);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                                CombineCompareWord32_3::zero(&raw const gen_),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares3U32::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares3U32,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [a, b, 0, a] };
                                let expected = CombineCompares3U32::expected::<CombineCompareWord32_3>(
                                    &raw mut gen_ as *mut CombineCompares3U32,
                                    &raw mut call_inputs,
                                );
                                let actual =
                                    CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_zero_combine_compare_word64(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<usize>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 3);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                                CombineCompareWord64_3::zero(&raw const gen_),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares3Usize::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares3Usize,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [a, b, 0, a] };
                                let expected = CombineCompares3Usize::expected::<CombineCompareWord64_3>(
                                    &raw mut gen_ as *mut CombineCompares3Usize,
                                    &raw mut call_inputs,
                                );
                                let actual = CallHelper::<u32>::call_5::<usize, usize, usize>(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_zero_combine_compare_word32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT32_CMP_OPCODES.p(), Some(MachineType::Uint32), UINT32_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_zero_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord32Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_zero_combine_compare_word64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT64_CMP_OPCODES.p(), Some(MachineType::Uint64), UINT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_zero_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord64Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    875,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

pub unsafe fn combine_compare_logic3_one_combine_compare_word32(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<u32>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 4);
    let cmp1 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 0);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                CombineCompareWord32_3::one(&raw const gen_),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares3U32::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares3U32,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [1, b, b, a] };
                                let expected = CombineCompares3U32::expected::<CombineCompareWord32_3>(
                                    &raw mut gen_ as *mut CombineCompares3U32,
                                    &raw mut call_inputs,
                                );
                                let actual =
                                    CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_one_combine_compare_word64(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<usize>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 4);
    let cmp1 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 0);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                CombineCompareWord64_3::one(&raw const gen_),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares3Usize::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares3Usize,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [1, b, b, a] };
                                let expected = CombineCompares3Usize::expected::<CombineCompareWord64_3>(
                                    &raw mut gen_ as *mut CombineCompares3Usize,
                                    &raw mut call_inputs,
                                );
                                let actual = CallHelper::<u32>::call_5::<usize, usize, usize>(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_one_combine_compare_word32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT32_CMP_OPCODES.p(), Some(MachineType::Uint32), UINT32_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord32Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    928,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic3OneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_ONE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_one_combine_compare_word64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT64_CMP_OPCODES.p(), Some(MachineType::Uint64), UINT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord64Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    933,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic3OneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_ONE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

pub unsafe fn combine_compare_logic3_thirty_two_combine_compare_word32(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<u32>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 3);
    let cmp2 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 6>::index_const(cmp_opcodes, 4);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone =
                                Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3ThirtyTwo".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                                CombineCompareWord32_3::thirty_two(&raw const gen_),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares3U32::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares3U32,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [a, 32, b, a] };
                                let expected = CombineCompares3U32::expected::<CombineCompareWord32_3>(
                                    &raw mut gen_ as *mut CombineCompares3U32,
                                    &raw mut call_inputs,
                                );
                                let actual =
                                    CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_thirty_two_combine_compare_word64(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<usize>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 3);
    let cmp2 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 5>::index_const(cmp_opcodes, 4);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone =
                                Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3ThirtyTwo".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                                CombineCompareWord64_3::thirty_two(&raw const gen_),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                                RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares3Usize::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares3Usize,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [a, 32, b, a] };
                                let expected = CombineCompares3Usize::expected::<CombineCompareWord64_3>(
                                    &raw mut gen_ as *mut CombineCompares3Usize,
                                    &raw mut call_inputs,
                                );
                                let actual = CallHelper::<u32>::call_5::<usize, usize, usize>(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_thirty_two_combine_compare_word32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT32_CMP_OPCODES.p(), Some(MachineType::Uint32), UINT32_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word32_logic3_thirty_two_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord32Logic3ThirtyTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    986,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                986,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                986,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest>::new_turboshaft_compare_combine_test_combine_compare_word32_logic3_thirty_two_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord32Logic3ThirtyTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD32_LOGIC3_THIRTY_TWO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        combine_compare_logic3_thirty_two_combine_compare_word64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), INT64_CMP_OPCODES.p(), Some(MachineType::Uint64), UINT64_TEST_VECTOR.p());
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_word64_logic3_thirty_two_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareWord64Logic3ThirtyTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    992,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                992,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest>::new_turboshaft_compare_combine_test_combine_compare_word64_logic3_thirty_two_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareWord64Logic3ThirtyTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_WORD64_LOGIC3_THIRTY_TWO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    pub base: WithZoneMixinTestWithIsolate,
}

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
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            rt::object!(
                zone = Zone::construct(
                    Isolate::allocator(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"TestBody".as_ptr()
                )
            );
            rt::object!(m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, MachineType::Uint32(), MachineType::Uint32(), MachineType::Uint32(), MachineType::Uint32()));
            let mut gen_ =
                CombineCompareWord32_4::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
            let mut inputs = array::<OpIndex, 4> {
                __elems: [
                    RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                    RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                    RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                    RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                ],
            };
            CombineCompares4::build_graph::<{ CombineCompares4::NUM_COMPARES }>(&raw mut gen_.base, &raw mut inputs);
            let range = ValueHelper::uint32_vector();
            for a in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::uint32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                    let expected = CombineCompares4::expected_4(&raw mut gen_.base, &raw mut call_inputs);
                    let actual = CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                    check_eq_2!(expected, actual, c"expected == actual");
                }
            }
        }
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1012,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareMaxDepthTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_max_depth_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareMaxDepthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    pub base: WithZoneMixinTestWithIsolate,
}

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
                let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )));
                rt::object!(
                    zone = Zone::construct(
                        Isolate::allocator(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        c"TestBody".as_ptr()
                    )
                );
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            zone,
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint32()
                        )
                );
                let mut gen_ =
                    CombineCompareWord32_4::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array::<OpIndex, 4> {
                    __elems: [
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                    ],
                };
                CombineCompares4::build_graph::<{ CombineCompares4::NUM_COMPARES }>(
                    &raw mut gen_.base,
                    &raw mut inputs,
                );
                let range = ValueHelper::uint32_vector();
                for a in rt::values(range.begin(), range.end()) {
                    let range_2 = ValueHelper::uint32_vector();
                    for b in rt::values(range_2.begin(), range_2.end()) {
                        let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                        let expected = CombineCompares4::expected_4(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                        check_eq_2!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_branches_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareBranchesMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1050,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_branches_max_depth_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareBranchesMaxDepthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_BRANCHES_MAX_DEPTH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    pub base: WithZoneMixinTestWithIsolate,
}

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
                let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )));
                rt::object!(
                    zone = Zone::construct(
                        Isolate::allocator(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        c"TestBody".as_ptr()
                    )
                );
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            zone,
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint32()
                        )
                );
                let mut gen_ =
                    CombineCompareWord32_5::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array::<OpIndex, 4> {
                    __elems: [
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2),
                        RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3),
                    ],
                };
                CombineCompares5::build_graph_5(&raw mut gen_.base, &raw mut inputs);
                let range = ValueHelper::uint32_vector();
                for a in rt::values(range.begin(), range.end()) {
                    let range_2 = ValueHelper::uint32_vector();
                    for b in rt::values(range_2.begin(), range_2.end()) {
                        let mut call_inputs = array::<u32, 4> { __elems: [a, b, b, a] };
                        let expected = CombineCompares5::expected_5(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                        check_eq_2!(expected, actual, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_max_depth_plus_one_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareMaxDepthPlusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1089,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest>::new_turboshaft_compare_combine_test_combine_compare_max_depth_plus_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTestCombineCompareMaxDepthPlusOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_MAX_DEPTH_PLUS_ONE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // cmp cmp cmp cmp cmp cmp
        //  |   |   |   |   |   |
        //  logic   logic   logic
        //    |       |       |
        //     - cmp -        |
        //        |           |
        //         -- logic --
        let run = TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestTestBodyClosure { _empty: 0 };
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, MachineType::Uint32(), MachineType::Uint32(), MachineType::Uint32(), MachineType::Uint32()));
        let cmp1 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int32_less_than(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0)), ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1)));
        let cmp2 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int32_less_than_or_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0)), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1024)));
        let cmp3 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int32_less_than(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2)), ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3)));
        let cmp4 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int32_less_than_or_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2)), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 4096)));
        let cmp5 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::uint32_less_than(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0)), ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3)));
        let cmp6 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::uint32_less_than_or_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1)), ConstOrVWord32::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2)));
        let logic1 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_and(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(cmp1), ConstOrVWord32::from_v(cmp2));
        let logic2 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_or(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(cmp3), ConstOrVWord32::from_v(cmp4));
        let logic3 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_and(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(cmp5), ConstOrVWord32::from_v(cmp6));
        let cmp7 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(logic1), ConstOrVWord32::from_v(logic2));
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_or(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(cmp7), ConstOrVWord32::from_v(logic3)).base);
        for a in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
            for b in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                for c in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                    for d in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                        let result = CallHelper::<u32>::call_5::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, c, d);
                        let expected =
                            TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestTestBodyClosure::call(
                                &raw const run,
                                a,
                                b,
                                c,
                                d,
                            );
                        check_eq_2!(result, expected, c"result == expected");
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_two_logic_inputs_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareTwoLogicInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1132,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest>,
                >(TestFactoryImplVtable::<
                    TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest,
                >::new_turboshaft_compare_combine_test_combine_compare_two_logic_inputs_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestTestBodyClosure {
    pub _empty: u8,
}

impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32, c: u32, d: u32) -> u32 {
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
    }
}

impl TurboshaftCompareCombineTestCombineCompareTwoLogicInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_TWO_LOGIC_INPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let run = TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestTestBodyClosure { _empty: 0 };
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"TestBody".as_ptr()
            )
        );
        rt::object!(m = RawMachineAssemblerTesterVtable::<u32>::construct_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), zone, MachineType::Uint32(), MachineType::Uint32(), MachineType::Float32(), MachineType::Float64()));
        let a = V::<WordWithBits<32>>::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 0));
        let b = V::<WordWithBits<32>>::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 1));
        let c = V::<FloatWithBits<32>>::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 2));
        let d = V::<FloatWithBits<64>>::from_op_index(RawMachineAssemblerTesterVtable::<u32>::parameter(m, 3));
        let fcmp0 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_less_than_or_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVFloat32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0.0f64 as f32)), ConstOrVFloat32::from_v(c));
        let icmp0 = RawMachineAssemblerTesterVtable::<u32>::int32_greater_than_or_equal(m, b, a);
        let and0 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_or(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(fcmp0), ConstOrVWord32::from_v(icmp0));
        let fcmp1 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_less_than(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVFloat32::from_v(c), ConstOrVFloat32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float32_constant_f32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, -1.0f64 as f32)));
        let or0 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_or(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(and0), ConstOrVWord32::from_v(fcmp1));
        let icmp1 = RawMachineAssemblerTesterVtable::<u32>::uint32_greater_than(m, b, a);
        let and1 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_and(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(or0), ConstOrVWord32::from_v(icmp1));
        let fcmp2 = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::float64_constant_f64(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1.0)), ConstOrVFloat64::from_v(d));
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_bitwise_or(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(and1), ConstOrVWord32::from_v(fcmp2)).base);
        for a in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
            for b in rt::values((*UINT32_TEST_VECTOR.p()).begin(), (*UINT32_TEST_VECTOR.p()).end()) {
                for c in rt::values((*FLOAT32_TEST_VECTOR.p()).begin(), (*FLOAT32_TEST_VECTOR.p()).end()) {
                    for d in rt::values((*FLOAT64_TEST_VECTOR.p()).begin(), (*FLOAT64_TEST_VECTOR.p()).end()) {
                        let result = CallHelper::<u32>::call_5::<u32, f32, f64>(m as *mut CallHelper<u32>, a, b, c, d);
                        let expected =
                            TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestTestBodyClosure::call(
                                &raw const run,
                                a,
                                b,
                                c,
                                d,
                            ) as u32;
                        check_eq_2!(result, expected, c"result == expected");
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_compare_combine_test_combine_compare_float_and_int_max_depth_test_test_info() {
    *TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftCompareCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CombineCompareFloatAndIntMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1191,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1191,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1191,
            ),
            UniquePtrTurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>>(TestFactoryImplVtable::<TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest>::new_turboshaft_compare_combine_test_combine_compare_float_and_int_max_depth_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestTestBodyClosure {
    pub _empty: u8,
}

impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32, c: f32, d: f64) -> bool {
        let fcmp0 = 0.0 <= c;
        let icmp0 = b as i32 >= a as i32;
        let and0 = fcmp0 || icmp0;
        let fcmp1 = c < -1.0;
        let or0 = and0 || fcmp1;
        let icmp1 = b > a;
        let and1 = or0 && icmp1;
        let fcmp2 = 1.0 == d;
        and1 || fcmp2
    }
}

impl TurboshaftCompareCombineTestCombineCompareFloatAndIntMaxDepthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_COMPARE_COMBINE_TEST_COMBINE_COMPARE_FLOAT_AND_INT_MAX_DEPTH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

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
