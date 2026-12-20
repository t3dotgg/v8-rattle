// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0047_d0047, __Cr_unique_ptr_2dfb_a2dfb, make_unique_T_712, unique_ptr_015e, unique_ptr_044d,
    unique_ptr_1866, unique_ptr_243c, unique_ptr_7327, unique_ptr_7556, unique_ptr_9b35, unique_ptr_9b98,
    unique_ptr_a55d, unique_ptr_ae02, unique_ptr_ca14, unique_ptr_df03, unique_ptr_e071, unique_ptr_e34e,
    unique_ptr_ea93, unique_ptr_fa5a, unique_ptr_fa86,
};
use crate::lib::array::{
    __Cr_array_b7f31, array_V_Word32_1, array_V_Word32_2, array_V_Word32_3, array_V_Word32_4, array_V_Word32_5,
    array_V_Word32_6,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_379c, ReducerBase};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, FloatWithBits, OpIndex, V,
    WordWithBits,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    CompareWrapper, IntBinopWrapper, RawMachineAssemblerTester_u32, TurboshaftBinop, TurboshaftComparison,
    turboshaft_binop, turboshaft_comparison,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_LoadStoreSimplificationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static kLogicOpcodes: rt::Const<[TurboshaftBinop; 2]> =
    rt::Const::new([turboshaft_binop::kWord32BitwiseAnd, turboshaft_binop::kWord32BitwiseOr]);

pub static kInt32CmpOpcodes: rt::Const<__Cr_array_b7f31<i32, 6>> = rt::Const::new(__Cr_array_b7f31::<i32, 6> {
    __elems_: [
        turboshaft_comparison::kTaggedEqual,
        turboshaft_comparison::kWord32Equal,
        turboshaft_comparison::kInt32LessThan,
        turboshaft_comparison::kInt32LessThanOrEqual,
        turboshaft_comparison::kUint32LessThan,
        turboshaft_comparison::kUint32LessThanOrEqual,
    ],
});

pub static kInt64CmpOpcodes: rt::Const<__Cr_array_b7f31<i32, 5>> = rt::Const::new(__Cr_array_b7f31::<i32, 5> {
    __elems_: [
        turboshaft_comparison::kWord64Equal,
        turboshaft_comparison::kInt64LessThan,
        turboshaft_comparison::kInt64LessThanOrEqual,
        turboshaft_comparison::kUint64LessThan,
        turboshaft_comparison::kUint64LessThanOrEqual,
    ],
});

pub static kFloat32CmpOpcodes: rt::Const<__Cr_array_b7f31<i32, 3>> = rt::Const::new(__Cr_array_b7f31::<i32, 3> {
    __elems_: [
        turboshaft_comparison::kFloat32Equal,
        turboshaft_comparison::kFloat32LessThan,
        turboshaft_comparison::kFloat32LessThanOrEqual,
    ],
});

pub static kFloat64CmpOpcodes: rt::Const<__Cr_array_b7f31<i32, 3>> = rt::Const::new(__Cr_array_b7f31::<i32, 3> {
    __elems_: [
        turboshaft_comparison::kFloat64Equal,
        turboshaft_comparison::kFloat64LessThan,
        turboshaft_comparison::kFloat64LessThanOrEqual,
    ],
});

pub type GraphShape = u32;
pub const kBalanced: GraphShape = 0;
pub const kUnbalanced: GraphShape = 1;

pub type InvertPattern = u32;
pub const kNoInvert: InvertPattern = 0;
pub const kInvertCompare: InvertPattern = 1;
pub const kInvertLogic: InvertPattern = 2;
pub const kInvertCompareAndLogic: InvertPattern = 3;
pub const kInvertCompareDouble: InvertPattern = 4;
pub const kInvertLogicDouble: InvertPattern = 5;

pub type BranchPattern = u32;
pub const kNone: BranchPattern = 0;
pub const kDirect: BranchPattern = 1;
pub const kEqualZero: BranchPattern = 2;
pub const kNotEqualZero: BranchPattern = 3;

pub static kGraphShapes: rt::Const<[GraphShape; 2]> = rt::Const::new([kBalanced, kUnbalanced]);

pub static kInvertPatterns: rt::Const<[InvertPattern; 6]> = rt::Const::new([
    kNoInvert,
    kInvertCompare,
    kInvertLogic,
    kInvertCompareAndLogic,
    kInvertCompareDouble,
    kInvertLogicDouble,
]);

pub static kBranchPatterns: rt::Const<[BranchPattern; 4]> = rt::Const::new([kNone, kDirect, kEqualZero, kNotEqualZero]);

/// These are shorter versions of ValueHelper::uint32_vector() and
/// ValueHelper::uint64_vector() (which are used by FOR_UINT32_INPUTS and
/// FOR_UINT64_INPUTS).
pub static uint32_test_array: rt::Const<[u32; 13]> = rt::Const::new([
    0, 1, 0xFFFFFFFF, 0x1B09788B, 5, 8, 0x273A798E, 0x56123761, 0xFFFFFFFD, 0x001FFFFF, 0x0007FFFF, 0x7FC00000,
    0x7F876543,
]);

pub static uint32_test_vector: rt::Const<base_Vector_d161b<u32>> = rt::Const::new(base_Vector_d161b::<u32> {
    span_: __Cr_span_af3c9::<u32, *const u32> {
        __data_: uint32_test_array.p() as *const u32,
        __size_: 13,
        _of: std::marker::PhantomData,
    },
});

pub static uint64_test_array: rt::Const<[usize; 16]> = rt::Const::new([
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

pub static uint64_test_vector: rt::Const<base_Vector_d161b<usize>> = rt::Const::new(base_Vector_d161b::<usize> {
    span_: __Cr_span_af3c9::<usize, *const usize> {
        __data_: uint64_test_array.p() as *const usize,
        __size_: 16,
        _of: std::marker::PhantomData,
    },
});

pub static float32_test_array: rt::Const<[f32; 16]> = rt::Const::new([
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

pub static float32_test_vector: rt::Const<base_Vector_d161b<f32>> = rt::Const::new(base_Vector_d161b::<f32> {
    span_: __Cr_span_af3c9::<f32, *const f32> {
        __data_: float32_test_array.p() as *const f32,
        __size_: 16,
        _of: std::marker::PhantomData,
    },
});

pub static float64_test_array: rt::Const<[f64; 15]> = rt::Const::new([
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

pub static float64_test_vector: rt::Const<base_Vector_d161b<f64>> = rt::Const::new(base_Vector_d161b::<f64> {
    span_: __Cr_span_af3c9::<f64, *const f64> {
        __data_: float64_test_array.p() as *const f64,
        __size_: 15,
        _of: std::marker::PhantomData,
    },
});

// Given kGraphShapes and kInvertPatterns, defined above, the graphs produced by
// the test framework, with four compares, are illustrated below. In the cases
// where we insert a branch, this takes the final logic node as the input.

// kBalanced - kNoInvert
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           ---------> logic <--------
//

// kBalanced - kInvertCompare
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

// kBalanced - kInvertCompareDouble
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

// kBalanced - kInvertLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           ---------> logic <--------

// kBalanced - kInvertLogicDouble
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

// kBalanced - kInvertCompareAndLogic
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

// kUnbalanced - kNoInvert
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

// kUnbalanced - kInvertCompare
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

// kUnbalanced - kInvertCompareDouble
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

// kUnbalanced - kInvertLogic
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

// kUnbalanced - kInvertLogicDouble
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

// kUnbalanced - kInvertCompareAndLogic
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
pub struct CombineCompares_vtable<const NumLogic: u32, CompareType, const N: usize = 1, const M: usize = 2> {
    pub EvalCompare: unsafe fn(
        *const CombineCompares<NumLogic, CompareType, N, M>,
        *mut CompareWrapper,
        CompareType,
        CompareType,
    ) -> u32,
    pub Zero: unsafe fn(*const CombineCompares<NumLogic, CompareType, N, M>) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares<NumLogic, CompareType, N, M>) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares<NumLogic, CompareType, N, M>) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares<const NumLogic: u32, CompareType, const N: usize = 1, const M: usize = 2> {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: __Cr_array_b7f31<TurboshaftBinop, N>,
    pub compare_ops_: __Cr_array_b7f31<TurboshaftComparison, M>,
    pub _of: std::marker::PhantomData<CompareType>,
}

pub static CombineCompares_1_f64_VTABLE: rt::Const<(rt::VTable<CombineCompares_vtable<1, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_vtable::<1, f64, 1, 2> {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub static CombineCompares_1_f32_VTABLE: rt::Const<(rt::VTable<CombineCompares_vtable<1, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_vtable::<1, f32, 1, 2> {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub static CombineCompares_1_u32_VTABLE: rt::Const<(rt::VTable<CombineCompares_vtable<1, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_vtable::<1, u32, 1, 2> {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub static CombineCompares_1_usize_VTABLE: rt::Const<(rt::VTable<CombineCompares_vtable<1, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_vtable::<1, usize, 1, 2> {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_2_f64_vtable = CombineCompares_vtable<2, f64, 2, 3>;

pub type CombineCompares_2_f64 = CombineCompares<2, f64, 2, 3>;

pub static CombineCompares_2_f64_VTABLE: rt::Const<(rt::VTable<CombineCompares_2_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_2_f64_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_2_f32_vtable = CombineCompares_vtable<2, f32, 2, 3>;

pub type CombineCompares_2_f32 = CombineCompares<2, f32, 2, 3>;

pub static CombineCompares_2_f32_VTABLE: rt::Const<(rt::VTable<CombineCompares_2_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_2_f32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_2_u32_vtable = CombineCompares_vtable<2, u32, 2, 3>;

pub type CombineCompares_2_u32 = CombineCompares<2, u32, 2, 3>;

pub static CombineCompares_2_u32_VTABLE: rt::Const<(rt::VTable<CombineCompares_2_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_2_u32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_2_usize_vtable = CombineCompares_vtable<2, usize, 2, 3>;

pub type CombineCompares_2_usize = CombineCompares<2, usize, 2, 3>;

pub static CombineCompares_2_usize_VTABLE: rt::Const<(rt::VTable<CombineCompares_2_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_2_usize_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_3_u32_vtable = CombineCompares_vtable<3, u32, 3, 4>;

pub type CombineCompares_3_u32 = CombineCompares<3, u32, 3, 4>;

pub static CombineCompares_3_u32_VTABLE: rt::Const<(rt::VTable<CombineCompares_3_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_3_u32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_3_usize_vtable = CombineCompares_vtable<3, usize, 3, 4>;

pub type CombineCompares_3_usize = CombineCompares<3, usize, 3, 4>;

pub static CombineCompares_3_usize_VTABLE: rt::Const<(rt::VTable<CombineCompares_3_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_3_usize_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_4_u32_vtable = CombineCompares_vtable<4, u32, 4, 5>;

pub type CombineCompares_4_u32 = CombineCompares<4, u32, 4, 5>;

pub static CombineCompares_4_u32_VTABLE: rt::Const<(rt::VTable<CombineCompares_4_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_4_u32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub type CombineCompares_5_u32_vtable = CombineCompares_vtable<5, u32, 5, 6>;

pub type CombineCompares_5_u32 = CombineCompares<5, u32, 5, 6>;

pub static CombineCompares_5_u32_VTABLE: rt::Const<(rt::VTable<CombineCompares_5_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_5_u32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

pub const NumInputs: u32 = 4;

pub const turboshaft_compare_combine_unittest_NumCompares_3ca17: u32 = 1 + 1;

pub const turboshaft_compare_combine_unittest_NumCompares_d79b7: u32 = 2 + 1;

pub const turboshaft_compare_combine_unittest_NumCompares_d0e20: u32 = 3 + 1;

impl CombineCompares_4_u32 {
    pub const turboshaft_compare_combine_unittest_NumCompares_f6550: u32 = 4 + 1;

    // a       b    c       d    a        b       NumInputs = 4
    // |       |    |       |    |        |
    // |       |    |       |    |        |
    // -> cmp <-    -> cmp <-    -> cmp <-        NumCompares = 3
    //     |            |            |
    //     --> logic <--             |            ---------
    //           |                   |            NumLogic = 2
    //           ------> logic <-----             ---------

    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_4(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 4>,
        compare_ops: __Cr_array_b7f31<i32, 5>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_4_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_2b4fa(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<OpIndex, 4>,
    ) {
        let mut compares = array_V_Word32_5::__Cr_new_3d269();
        for i in 0..Self::turboshaft_compare_combine_unittest_NumCompares_f6550 {
            let a = *__Cr_array_b7f31::<OpIndex, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let b = *__Cr_array_b7f31::<OpIndex, 4>::at(
                inputs,
                (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize,
            );
            let cmp = Self::MakeCompare(this, Self::CompareOpcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_V_Word32_5::op_index(&raw mut compares, i as usize) = Self::MakeNotCompare(this, cmp);
            } else {
                *array_V_Word32_5::op_index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::MakeBinop(
            this,
            Self::LogicOpcode(this, 0),
            *array_V_Word32_5::op_index(&raw mut compares, 0),
            *array_V_Word32_5::op_index(&raw mut compares, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..4u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::MakeNotLogic(this, combine);
                }
                combine = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_5::at(&raw mut compares, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::GenerateReturn(this, combine);
        } else {
            let NumFirstLayerLogic = Self::turboshaft_compare_combine_unittest_NumCompares_f6550 / 2;
            let mut first_layer_logic = array_V_Word32_2 { __elems_: [first_combine, V::<WordWithBits<32>>::new()] };
            for i in 1..NumFirstLayerLogic {
                *array_V_Word32_2::op_index(&raw mut first_layer_logic, i as usize) = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_5::at(&raw mut compares, 2u32.wrapping_mul(i) as usize),
                    *array_V_Word32_5::at(&raw mut compares, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::MakeNotLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_node = *array_V_Word32_2::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_node = Self::MakeNotLogic(this, logic_node);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_c319e(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<u32, 4>,
    ) -> u32 {
        rt::local!(compare_results, __Cr_array_b7f31<u32, 5>);
        for i in 0..Self::turboshaft_compare_combine_unittest_NumCompares_f6550 {
            let cmp_lhs = *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_4::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_1a2f3(this as *const CombineCompareWord32_4, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 5>::op_index(compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 5>::op_index(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 5>::op_index(compare_results, 0),
            *__Cr_array_b7f31::<u32, 5>::op_index(compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..4u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine =
                    logicw.eval(*__Cr_array_b7f31::<u32, 5>::at(compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = Self::turboshaft_compare_combine_unittest_NumCompares_f6550 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 2> { __elems_: [first_combine, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 5>::at(compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 5>::at(compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 2>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_5_u32 {
    pub const turboshaft_compare_combine_unittest_NumCompares_eedff: u32 = 5 + 1;

    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_5(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 5>,
        compare_ops: __Cr_array_b7f31<i32, 6>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_5_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_7f081(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<OpIndex, 4>,
    ) {
        let mut compares = array_V_Word32_6::__Cr_new_3d269();
        for i in 0..Self::turboshaft_compare_combine_unittest_NumCompares_eedff {
            let a = *__Cr_array_b7f31::<OpIndex, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let b = *__Cr_array_b7f31::<OpIndex, 4>::at(
                inputs,
                (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize,
            );
            let cmp = Self::MakeCompare(this, Self::CompareOpcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_V_Word32_6::op_index(&raw mut compares, i as usize) = Self::MakeNotCompare(this, cmp);
            } else {
                *array_V_Word32_6::op_index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::MakeBinop(
            this,
            Self::LogicOpcode(this, 0),
            *array_V_Word32_6::op_index(&raw mut compares, 0),
            *array_V_Word32_6::op_index(&raw mut compares, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::MakeNotLogic(this, combine);
                }
                combine = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_6::at(&raw mut compares, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::GenerateReturn(this, combine);
        } else {
            let NumFirstLayerLogic = Self::turboshaft_compare_combine_unittest_NumCompares_eedff / 2;
            let mut first_layer_logic = array_V_Word32_3 {
                __elems_: [first_combine, V::<WordWithBits<32>>::new(), V::<WordWithBits<32>>::new()],
            };
            for i in 1..NumFirstLayerLogic {
                *array_V_Word32_3::op_index(&raw mut first_layer_logic, i as usize) = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_6::at(&raw mut compares, 2u32.wrapping_mul(i) as usize),
                    *array_V_Word32_6::at(&raw mut compares, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::MakeNotLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_node = *array_V_Word32_3::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_node = Self::MakeNotLogic(this, logic_node);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_58b5c(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<u32, 4>,
    ) -> u32 {
        rt::local!(compare_results, __Cr_array_b7f31<u32, 6>);
        for i in 0..Self::turboshaft_compare_combine_unittest_NumCompares_eedff {
            let cmp_lhs = *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_5::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_d6d5e(this as *const CombineCompareWord32_5, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 6>::op_index(compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 6>::op_index(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 6>::op_index(compare_results, 0),
            *__Cr_array_b7f31::<u32, 6>::op_index(compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine =
                    logicw.eval(*__Cr_array_b7f31::<u32, 6>::at(compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = Self::turboshaft_compare_combine_unittest_NumCompares_eedff / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 3> { __elems_: [first_combine, 0, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 6>::at(compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 6>::at(compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 3>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares<1, f64> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_622ef(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<TurboshaftBinop, 1>,
        compare_ops: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_1_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_f64_4_ref_730a8(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<f64, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 2>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_3ca17 {
            let cmp_lhs = *__Cr_array_b7f31::<f64, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<f64, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = <CombineCompareFloat64<1>>::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f64_f64_const_b7e4f(this as *const CombineCompareFloat64<1>, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let mut first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares<1, f32> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_f081d(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<TurboshaftBinop, 1>,
        compare_ops: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_1_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_f32_4_ref_5d275(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<f32, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 2>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_3ca17 {
            let cmp_lhs = *__Cr_array_b7f31::<f32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<f32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = <CombineCompareFloat32<1>>::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f32_f32_const_8f658(this as *const CombineCompareFloat32<1>, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let mut first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares<1, u32> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_62496(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<TurboshaftBinop, 1>,
        compare_ops: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_1_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_95e69(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<u32, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 2>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_3ca17 {
            let cmp_lhs = *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_1::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_7dea4(this as *const CombineCompareWord32_1, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let mut first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares<1, usize> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_d8c2d(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<TurboshaftBinop, 1>,
        compare_ops: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_1_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_633ac(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<usize, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 2>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_3ca17 {
            let cmp_lhs = *__Cr_array_b7f31::<usize, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<usize, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = <CombineCompareWord64<1>>::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_91f57(this as *const CombineCompareWord64<1>, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let mut first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_a0b5f(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 2>,
        compare_ops: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_2_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_f64_4_ref_cb3de(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<f64, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 3>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d79b7 {
            let cmp_lhs = *__Cr_array_b7f31::<f64, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<f64, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareFloat64_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f64_f64_const_11a47(this as *const CombineCompareFloat64_2, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d79b7 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 1> { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 1>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 3>::at(
                        &raw mut compare_results,
                        2u32.wrapping_mul(i).wrapping_add(1) as usize,
                    ),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 1>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_bcded(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 2>,
        compare_ops: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_2_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_f32_4_ref_d3e57(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<f32, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 3>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d79b7 {
            let cmp_lhs = *__Cr_array_b7f31::<f32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<f32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareFloat32_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f32_f32_const_93665(this as *const CombineCompareFloat32_2, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d79b7 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 1> { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 1>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 3>::at(
                        &raw mut compare_results,
                        2u32.wrapping_mul(i).wrapping_add(1) as usize,
                    ),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 1>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_6bc22(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 2>,
        compare_ops: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_2_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_24f07(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<u32, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 3>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d79b7 {
            let cmp_lhs = *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_00236(this as *const CombineCompareWord32_2, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d79b7 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 1> { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 1>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 3>::at(
                        &raw mut compare_results,
                        2u32.wrapping_mul(i).wrapping_add(1) as usize,
                    ),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 1>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_3f0e1(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 2>,
        compare_ops: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_2_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_f1743(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<usize, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 3>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d79b7 {
            let cmp_lhs = *__Cr_array_b7f31::<usize, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<usize, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord64_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_17241(this as *const CombineCompareWord64_2, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 3>::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d79b7 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 1> { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 1>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 3>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 3>::at(
                        &raw mut compare_results,
                        2u32.wrapping_mul(i).wrapping_add(1) as usize,
                    ),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 1>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_40961(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 3>,
        compare_ops: __Cr_array_b7f31<i32, 4>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_3_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_cc36c(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<u32, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 4>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d0e20 {
            let cmp_lhs = *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<u32, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_3::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_0bcc3(this as *const CombineCompareWord32_3, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(
                    *__Cr_array_b7f31::<u32, 4>::at(&raw mut compare_results, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d0e20 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 2> { __elems_: [first_combine, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 4>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 4>::at(
                        &raw mut compare_results,
                        2u32.wrapping_mul(i).wrapping_add(1) as usize,
                    ),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 2>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_7fc32(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: __Cr_array_b7f31<i32, 3>,
        compare_ops: __Cr_array_b7f31<i32, 4>,
    ) -> Self {
        Self {
            vptr: &raw const CombineCompares_3_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            graph_shape_: shape,
            invert_pattern_: invert_pattern,
            branch_pattern_: branch_pattern,
            blocka_: std::ptr::null_mut::<Block>(),
            blockb_: std::ptr::null_mut::<Block>(),
            logic_ops_: logic_ops,
            compare_ops_: compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_46e76(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<usize, 4>,
    ) -> u32 {
        let mut compare_results = rt::room!(__Cr_array_b7f31<u32, 4>);
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d0e20 {
            let cmp_lhs = *__Cr_array_b7f31::<usize, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let cmp_rhs =
                *__Cr_array_b7f31::<usize, 4>::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord64_3::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_fba75(this as *const CombineCompareWord64_3, &raw mut cmpw, cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, i as usize) =
                    Self::InvertCompare(this, cmp_res);
            } else {
                *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, 0));
        let first_combine = logicw.eval(
            *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, 0),
            *__Cr_array_b7f31::<u32, 4>::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(
                    *__Cr_array_b7f31::<u32, 4>::at(&raw mut compare_results, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d0e20 / 2;
            let mut first_layer_logic = __Cr_array_b7f31::<u32, 2> { __elems_: [first_combine, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, i));
                *__Cr_array_b7f31::<u32, 2>::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *__Cr_array_b7f31::<u32, 4>::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *__Cr_array_b7f31::<u32, 4>::at(
                        &raw mut compare_results,
                        2u32.wrapping_mul(i).wrapping_add(1) as usize,
                    ),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *__Cr_array_b7f31::<u32, 2>::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper::<u32>::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl<const NumLogic: u32, CompareType: Copy, const N: usize, const M: usize>
    CombineCompares<NumLogic, CompareType, N, M>
{
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V<WordWithBits<32>>) {
        if Self::branch_pattern(this) == kNone {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                combine.base,
            );
        } else {
            (*this).blocka_ = Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
            );
            (*this).blockb_ = Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
            );
            if Self::branch_pattern(this) == kDirect {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, combine, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
            } else if Self::branch_pattern(this) == kEqualZero {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(combine), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0))), Self::blocka(this), Self::blockb(this), branch_hint::kNone);
            } else {
                let cond = Self::MakeNot(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(combine), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    1,
                )
                .base,
            );
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blockb(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    0,
                )
                .base,
            );
        }
    }

    #[inline]
    pub unsafe fn MakeBinop(
        this: *mut Self,
        op: TurboshaftBinop,
        lhs: V<WordWithBits<32>>,
        rhs: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(lhs), ConstOrV_Word32_u32::new_Word32(rhs)),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(lhs), ConstOrV_Word32_u32::new_Word32(rhs)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn MakeCompare(
        this: *mut Self,
        op: TurboshaftComparison,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V<WordWithBits<32>> {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs)),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs)),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs)),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs)),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs)),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(lhs), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(rhs)),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b016b(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(lhs), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(rhs)),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(lhs), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(rhs)),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_645dd(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(lhs), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(rhs)),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_fee56(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(lhs), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(rhs)),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_612dd(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(lhs), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(rhs)),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_7a2a1(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs)),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs)),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_1cac5(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(lhs), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(rhs)),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_07867(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs)),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs)),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_dddb0(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(lhs), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(rhs)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(node), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0)))
    }

    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) == kInvertCompareDouble { Self::MakeNot(this, inverted) } else { inverted }
    }

    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) == kInvertLogicDouble { Self::MakeNot(this, inverted) } else { inverted }
    }

    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) == kInvertLogic
            || Self::invert_pattern(this) == kInvertCompareAndLogic
            || Self::invert_pattern(this) == kInvertLogicDouble
    }

    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) == kInvertCompare
            || Self::invert_pattern(this) == kInvertCompareAndLogic
            || Self::invert_pattern(this) == kInvertCompareDouble
    }

    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) == kNone {
            combine
        } else if Self::branch_pattern(this) == kDirect {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) == kEqualZero {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }

    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) == kInvertCompareDouble { v } else { (v == 0) as u32 }
    }

    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) == kInvertLogicDouble { v } else { (v == 0) as u32 }
    }

    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }

    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }

    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }

    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }

    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *__Cr_array_b7f31::<TurboshaftBinop, N>::at_const(&raw const (*this).logic_ops_, i as usize)
    }

    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *__Cr_array_b7f31::<TurboshaftComparison, M>::at_const(&raw const (*this).compare_ops_, i as usize)
    }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl<CompareType: Copy> CombineCompares<1, CompareType> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_6bc73(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<OpIndex, 4>,
    ) {
        let mut compares = array_V_Word32_2::__Cr_new_82b2b();
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_3ca17 {
            let a = *__Cr_array_b7f31::<OpIndex, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let b = *__Cr_array_b7f31::<OpIndex, 4>::at(
                inputs,
                (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize,
            );
            let cmp = Self::MakeCompare(this, Self::CompareOpcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_V_Word32_2::op_index(&raw mut compares, i as usize) = Self::MakeNotCompare(this, cmp);
            } else {
                *array_V_Word32_2::op_index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::MakeBinop(
            this,
            Self::LogicOpcode(this, 0),
            *array_V_Word32_2::op_index(&raw mut compares, 0),
            *array_V_Word32_2::op_index(&raw mut compares, 1),
        );
        if Self::ShouldInvertLogic(this) {
            Self::GenerateReturn(this, Self::MakeNotLogic(this, first_combine));
            return;
        }
        Self::GenerateReturn(this, first_combine);
    }
}

impl<CompareType: Copy> CombineCompares<2, CompareType, 2, 3> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_e5b89(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<OpIndex, 4>,
    ) {
        let mut compares = array_V_Word32_3::__Cr_new_82b2b();
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d79b7 {
            let a = *__Cr_array_b7f31::<OpIndex, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let b = *__Cr_array_b7f31::<OpIndex, 4>::at(
                inputs,
                (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize,
            );
            let cmp = Self::MakeCompare(this, Self::CompareOpcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_V_Word32_3::op_index(&raw mut compares, i as usize) = Self::MakeNotCompare(this, cmp);
            } else {
                *array_V_Word32_3::op_index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::MakeBinop(
            this,
            Self::LogicOpcode(this, 0),
            *array_V_Word32_3::op_index(&raw mut compares, 0),
            *array_V_Word32_3::op_index(&raw mut compares, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::MakeNotLogic(this, combine);
                }
                combine = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_3::at(&raw mut compares, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::GenerateReturn(this, combine);
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d79b7 / 2;
            let mut first_layer_logic = array_V_Word32_1 { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                *array_V_Word32_1::op_index(&raw mut first_layer_logic, i as usize) = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_3::at(&raw mut compares, 2u32.wrapping_mul(i) as usize),
                    *array_V_Word32_3::at(&raw mut compares, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::MakeNotLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_node = *array_V_Word32_1::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_node = Self::MakeNotLogic(this, logic_node);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl<CompareType: Copy> CombineCompares<3, CompareType, 3, 4> {
    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(
        this: *mut Self,
        inputs: *mut __Cr_array_b7f31<OpIndex, 4>,
    ) {
        let mut compares = array_V_Word32_4::__Cr_new_82b2b();
        for i in 0..turboshaft_compare_combine_unittest_NumCompares_d0e20 {
            let a = *__Cr_array_b7f31::<OpIndex, 4>::at(inputs, (2u32.wrapping_mul(i) % NumInputs) as usize);
            let b = *__Cr_array_b7f31::<OpIndex, 4>::at(
                inputs,
                (2u32.wrapping_mul(i).wrapping_add(1) % NumInputs) as usize,
            );
            let cmp = Self::MakeCompare(this, Self::CompareOpcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_V_Word32_4::op_index(&raw mut compares, i as usize) = Self::MakeNotCompare(this, cmp);
            } else {
                *array_V_Word32_4::op_index(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::MakeBinop(
            this,
            Self::LogicOpcode(this, 0),
            *array_V_Word32_4::op_index(&raw mut compares, 0),
            *array_V_Word32_4::op_index(&raw mut compares, 1),
        );
        if Self::graph_shape(this) == kUnbalanced {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::MakeNotLogic(this, combine);
                }
                combine = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_4::at(&raw mut compares, i.wrapping_add(1) as usize),
                    combine,
                );
            }
            Self::GenerateReturn(this, combine);
        } else {
            let NumFirstLayerLogic = turboshaft_compare_combine_unittest_NumCompares_d0e20 / 2;
            let mut first_layer_logic = array_V_Word32_2 { __elems_: [first_combine, V::<WordWithBits<32>>::new()] };
            for i in 1..NumFirstLayerLogic {
                *array_V_Word32_2::op_index(&raw mut first_layer_logic, i as usize) = Self::MakeBinop(
                    this,
                    Self::LogicOpcode(this, i),
                    *array_V_Word32_4::at(&raw mut compares, 2u32.wrapping_mul(i) as usize),
                    *array_V_Word32_4::at(&raw mut compares, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::MakeNotLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_node = *array_V_Word32_2::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_node = Self::MakeNotLogic(this, logic_node);
                }
                let logic_idx = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_vtable<const NumLogic: u32, const N: usize, const M: usize> {
    pub EvalCompare: unsafe fn(*const CombineCompareWord32<NumLogic, N, M>, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord32<NumLogic, N, M>) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord32<NumLogic, N, M>) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord32<NumLogic, N, M>) -> OpIndex,
}

pub type CombineCompareWord32_1_vtable = CombineCompareWord32_vtable<1, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32<const NumLogic: u32, const N: usize, const M: usize> {
    pub base: CombineCompares<NumLogic, u32, N, M>,
}

pub type CombineCompareWord32_1 = CombineCompareWord32<1, 1, 2>;

pub static CombineCompareWord32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_1_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord32_1_vtable { EvalCompare: CombineCompareWord32_1::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_7dea4, Zero: CombineCompareWord32_1::turboshaft_compare_combine_unittest_Zero_const_1a2e9, One: CombineCompareWord32_1::turboshaft_compare_combine_unittest_One_const_06fb6, ThirtyTwo: CombineCompareWord32_1::turboshaft_compare_combine_unittest_ThirtyTwo_const_07a62 } },
));

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<TurboshaftBinop, 1>,
        p6: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        let mut this = Self { base: <CombineCompares<1, u32>>::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_62496(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_7dea4(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_1a2e9(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*<CombineCompares<1, u32>>::m(this as *const CombineCompares<1, u32>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_06fb6(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*<CombineCompares<1, u32>>::m(this as *const CombineCompares<1, u32>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_07a62(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*<CombineCompares<1, u32>>::m(this as *const CombineCompares<1, u32>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

pub type CombineCompareWord32_2_vtable = CombineCompareWord32_vtable<2, 2, 3>;

pub type CombineCompareWord32_2 = CombineCompareWord32<2, 2, 3>;

pub static CombineCompareWord32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_2_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord32_2_vtable { EvalCompare: CombineCompareWord32_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_00236, Zero: CombineCompareWord32_2::turboshaft_compare_combine_unittest_Zero_const_69e27, One: CombineCompareWord32_2::turboshaft_compare_combine_unittest_One_const_0c3da, ThirtyTwo: CombineCompareWord32_2::turboshaft_compare_combine_unittest_ThirtyTwo_const_52d95 } },
));

impl CombineCompareWord32_2 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_2(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 2>,
        p6: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_u32::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_6bc22(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_00236(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_69e27(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_2_u32::m(this as *const CombineCompares_2_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_0c3da(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_2_u32::m(this as *const CombineCompares_2_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_52d95(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_2_u32::m(this as *const CombineCompares_2_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

pub type CombineCompareWord32_3_vtable = CombineCompareWord32_vtable<3, 3, 4>;

pub type CombineCompareWord32_3 = CombineCompareWord32<3, 3, 4>;

pub static CombineCompareWord32_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_3_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord32_3_vtable { EvalCompare: CombineCompareWord32_3::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_0bcc3, Zero: CombineCompareWord32_3::turboshaft_compare_combine_unittest_Zero_const_d11e8, One: CombineCompareWord32_3::turboshaft_compare_combine_unittest_One_const_b460a, ThirtyTwo: CombineCompareWord32_3::turboshaft_compare_combine_unittest_ThirtyTwo_const_3c977 } },
));

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_3(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 3>,
        p6: __Cr_array_b7f31<i32, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_3_u32::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_40961(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_0bcc3(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_d11e8(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_3_u32::m(this as *const CombineCompares_3_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_b460a(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_3_u32::m(this as *const CombineCompares_3_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_3c977(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_3_u32::m(this as *const CombineCompares_3_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

pub type CombineCompareWord32_4_vtable = CombineCompareWord32_vtable<4, 4, 5>;

pub type CombineCompareWord32_4 = CombineCompareWord32<4, 4, 5>;

pub static CombineCompareWord32_4_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_4_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord32_4_vtable { EvalCompare: CombineCompareWord32_4::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_1a2f3, Zero: CombineCompareWord32_4::turboshaft_compare_combine_unittest_Zero_const_1dd8f, One: CombineCompareWord32_4::turboshaft_compare_combine_unittest_One_const_7b69c, ThirtyTwo: CombineCompareWord32_4::turboshaft_compare_combine_unittest_ThirtyTwo_const_f4192 } },
));

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_4(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 4>,
        p6: __Cr_array_b7f31<i32, 5>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_4_u32::new_array_TurboshaftBinop_4(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_4_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_1a2f3(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_1dd8f(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_4_u32::m(this as *const CombineCompares_4_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_7b69c(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_4_u32::m(this as *const CombineCompares_4_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_f4192(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_4_u32::m(this as *const CombineCompares_4_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

pub type CombineCompareWord32_5_vtable = CombineCompareWord32_vtable<5, 5, 6>;

pub type CombineCompareWord32_5 = CombineCompareWord32<5, 5, 6>;

pub static CombineCompareWord32_5_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_5_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord32_5_vtable { EvalCompare: CombineCompareWord32_5::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_d6d5e, Zero: CombineCompareWord32_5::turboshaft_compare_combine_unittest_Zero_const_7646c, One: CombineCompareWord32_5::turboshaft_compare_combine_unittest_One_const_a3248, ThirtyTwo: CombineCompareWord32_5::turboshaft_compare_combine_unittest_ThirtyTwo_const_a48ba } },
));

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_5(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 5>,
        p6: __Cr_array_b7f31<i32, 6>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_5_u32::new_array_TurboshaftBinop_5(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_u32_u32_const_d6d5e(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_7646c(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_5_u32::m(this as *const CombineCompares_5_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_a3248(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_5_u32::m(this as *const CombineCompares_5_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_a48ba(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
            &raw mut (*CombineCompares_5_u32::m(this as *const CombineCompares_5_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_vtable<const NumLogic: u32, const N: usize = 1, const M: usize = 2> {
    pub EvalCompare: unsafe fn(*const CombineCompareWord64<NumLogic, N, M>, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord64<NumLogic, N, M>) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord64<NumLogic, N, M>) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord64<NumLogic, N, M>) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64<const NumLogic: u32, const N: usize = 1, const M: usize = 2> {
    pub base: CombineCompares<NumLogic, usize, N, M>,
}

pub static CombineCompareWord64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64_vtable<1>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord64_vtable::<1, 1, 2> { EvalCompare: <CombineCompareWord64<1>>::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_91f57, Zero: <CombineCompareWord64<1>>::turboshaft_compare_combine_unittest_Zero_const_5ff21, One: <CombineCompareWord64<1>>::turboshaft_compare_combine_unittest_One_const_40dce, ThirtyTwo: <CombineCompareWord64<1>>::turboshaft_compare_combine_unittest_ThirtyTwo_const_1ccf3 } },
));

impl CombineCompareWord64<1> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<TurboshaftBinop, 1>,
        p6: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        let mut this = Self { base: <CombineCompares<1, usize>>::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_d8c2d(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord64_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_91f57(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: usize,
        rhs: usize,
    ) -> u32 {
        (*cmpw).Int64Compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_5ff21(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*<CombineCompares<1, usize>>::m(this as *const CombineCompares<1, usize>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_40dce(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*<CombineCompares<1, usize>>::m(this as *const CombineCompares<1, usize>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_1ccf3(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*<CombineCompares<1, usize>>::m(this as *const CombineCompares<1, usize>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

pub type CombineCompareWord64_2_vtable = CombineCompareWord64_vtable<2, 2, 3>;

pub type CombineCompareWord64_2 = CombineCompareWord64<2, 2, 3>;

pub static CombineCompareWord64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64_2_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord64_2_vtable { EvalCompare: CombineCompareWord64_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_17241, Zero: CombineCompareWord64_2::turboshaft_compare_combine_unittest_Zero_const_ddfe1, One: CombineCompareWord64_2::turboshaft_compare_combine_unittest_One_const_ba8a7, ThirtyTwo: CombineCompareWord64_2::turboshaft_compare_combine_unittest_ThirtyTwo_const_1408d } },
));

impl CombineCompareWord64_2 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_2(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 2>,
        p6: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_usize::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_3f0e1(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_17241(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: usize,
        rhs: usize,
    ) -> u32 {
        (*cmpw).Int64Compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_ddfe1(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*CombineCompares_2_usize::m(this as *const CombineCompares_2_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_ba8a7(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*CombineCompares_2_usize::m(this as *const CombineCompares_2_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_1408d(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*CombineCompares_2_usize::m(this as *const CombineCompares_2_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

pub type CombineCompareWord64_3_vtable = CombineCompareWord64_vtable<3, 3, 4>;

pub type CombineCompareWord64_3 = CombineCompareWord64<3, 3, 4>;

pub static CombineCompareWord64_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64_3_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareWord64_3_vtable { EvalCompare: CombineCompareWord64_3::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_fba75, Zero: CombineCompareWord64_3::turboshaft_compare_combine_unittest_Zero_const_670bf, One: CombineCompareWord64_3::turboshaft_compare_combine_unittest_One_const_19d39, ThirtyTwo: CombineCompareWord64_3::turboshaft_compare_combine_unittest_ThirtyTwo_const_62f76 } },
));

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_3(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 3>,
        p6: __Cr_array_b7f31<i32, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_3_usize::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_7fc32(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord64_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_usize_usize_const_fba75(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: usize,
        rhs: usize,
    ) -> u32 {
        (*cmpw).Int64Compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_670bf(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*CombineCompares_3_usize::m(this as *const CombineCompares_3_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_19d39(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*CombineCompares_3_usize::m(this as *const CombineCompares_3_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_62f76(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
            &raw mut (*CombineCompares_3_usize::m(this as *const CombineCompares_3_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32,
        )
        .base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32_vtable<const NumLogic: u32, const N: usize = 1, const M: usize = 2> {
    pub EvalCompare: unsafe fn(*const CombineCompareFloat32<NumLogic, N, M>, *mut CompareWrapper, f32, f32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareFloat32<NumLogic, N, M>) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareFloat32<NumLogic, N, M>) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareFloat32<NumLogic, N, M>) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32<const NumLogic: u32, const N: usize = 1, const M: usize = 2> {
    pub base: CombineCompares<NumLogic, f32, N, M>,
}

pub static CombineCompareFloat32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32_vtable<1>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareFloat32_vtable::<1, 1, 2> { EvalCompare: <CombineCompareFloat32<1>>::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f32_f32_const_8f658, Zero: <CombineCompareFloat32<1>>::turboshaft_compare_combine_unittest_Zero_const_f0864, One: <CombineCompareFloat32<1>>::turboshaft_compare_combine_unittest_One_const_f7ea0, ThirtyTwo: <CombineCompareFloat32<1>>::turboshaft_compare_combine_unittest_ThirtyTwo_const_0785d } },
));

impl CombineCompareFloat32<1> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<TurboshaftBinop, 1>,
        p6: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        let mut this = Self { base: <CombineCompares<1, f32>>::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_f081d(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat32_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f32_f32_const_8f658(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: f32,
        rhs: f32,
    ) -> u32 {
        (*cmpw).Float32Compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_f0864(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(
            &raw mut (*<CombineCompares<1, f32>>::m(this as *const CombineCompares<1, f32>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_f7ea0(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(
            &raw mut (*<CombineCompares<1, f32>>::m(this as *const CombineCompares<1, f32>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_0785d(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(
            &raw mut (*<CombineCompares<1, f32>>::m(this as *const CombineCompares<1, f32>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32.0f64 as f32,
        )
        .base
    }
}

pub type CombineCompareFloat32_2_vtable = CombineCompareFloat32_vtable<2, 2, 3>;

pub type CombineCompareFloat32_2 = CombineCompareFloat32<2, 2, 3>;

pub static CombineCompareFloat32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32_2_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareFloat32_2_vtable { EvalCompare: CombineCompareFloat32_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f32_f32_const_93665, Zero: CombineCompareFloat32_2::turboshaft_compare_combine_unittest_Zero_const_f20d6, One: CombineCompareFloat32_2::turboshaft_compare_combine_unittest_One_const_c0469, ThirtyTwo: CombineCompareFloat32_2::turboshaft_compare_combine_unittest_ThirtyTwo_const_191e6 } },
));

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_2(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 2>,
        p6: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_f32::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_bcded(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f32_f32_const_93665(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: f32,
        rhs: f32,
    ) -> u32 {
        (*cmpw).Float32Compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_f20d6(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(
            &raw mut (*CombineCompares_2_f32::m(this as *const CombineCompares_2_f32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_c0469(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(
            &raw mut (*CombineCompares_2_f32::m(this as *const CombineCompares_2_f32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_191e6(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(
            &raw mut (*CombineCompares_2_f32::m(this as *const CombineCompares_2_f32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32.0f64 as f32,
        )
        .base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64_vtable<const NumLogic: u32, const N: usize = 1, const M: usize = 2> {
    pub EvalCompare: unsafe fn(*const CombineCompareFloat64<NumLogic, N, M>, *mut CompareWrapper, f64, f64) -> u32,
    pub Zero: unsafe fn(*const CombineCompareFloat64<NumLogic, N, M>) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareFloat64<NumLogic, N, M>) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareFloat64<NumLogic, N, M>) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64<const NumLogic: u32, const N: usize = 1, const M: usize = 2> {
    pub base: CombineCompares<NumLogic, f64, N, M>,
}

pub static CombineCompareFloat64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64_vtable<1>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareFloat64_vtable::<1, 1, 2> { EvalCompare: <CombineCompareFloat64<1>>::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f64_f64_const_b7e4f, Zero: <CombineCompareFloat64<1>>::turboshaft_compare_combine_unittest_Zero_const_84f9c, One: <CombineCompareFloat64<1>>::turboshaft_compare_combine_unittest_One_const_2ebc2, ThirtyTwo: <CombineCompareFloat64<1>>::turboshaft_compare_combine_unittest_ThirtyTwo_const_12a42 } },
));

impl CombineCompareFloat64<1> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<TurboshaftBinop, 1>,
        p6: __Cr_array_b7f31<i32, 2>,
    ) -> Self {
        let mut this = Self { base: <CombineCompares<1, f64>>::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_622ef(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat64_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f64_f64_const_b7e4f(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: f64,
        rhs: f64,
    ) -> u32 {
        (*cmpw).Float64Compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_84f9c(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(
            &raw mut (*<CombineCompares<1, f64>>::m(this as *const CombineCompares<1, f64>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_2ebc2(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(
            &raw mut (*<CombineCompares<1, f64>>::m(this as *const CombineCompares<1, f64>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_12a42(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(
            &raw mut (*<CombineCompares<1, f64>>::m(this as *const CombineCompares<1, f64>))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32.0,
        )
        .base
    }
}

pub type CombineCompareFloat64_2_vtable = CombineCompareFloat64_vtable<2, 2, 3>;

pub type CombineCompareFloat64_2 = CombineCompareFloat64<2, 2, 3>;

pub static CombineCompareFloat64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64_2_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: CombineCompareFloat64_2_vtable { EvalCompare: CombineCompareFloat64_2::turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f64_f64_const_11a47, Zero: CombineCompareFloat64_2::turboshaft_compare_combine_unittest_Zero_const_608ec, One: CombineCompareFloat64_2::turboshaft_compare_combine_unittest_One_const_bf3b7, ThirtyTwo: CombineCompareFloat64_2::turboshaft_compare_combine_unittest_ThirtyTwo_const_b7817 } },
));

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn new_array_TurboshaftBinop_2(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: __Cr_array_b7f31<i32, 2>,
        p6: __Cr_array_b7f31<i32, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_f64::turboshaft_compare_combine_unittest_new_RawMachineAssemblerTester_u32_ref_GraphShape_In_a0b5f(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_EvalCompare_CompareWrapper_ref_f64_f64_const_11a47(
        this: *const Self,
        cmpw: *mut CompareWrapper,
        lhs: f64,
        rhs: f64,
    ) -> u32 {
        (*cmpw).Float64Compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_Zero_const_608ec(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(
            &raw mut (*CombineCompares_2_f64::m(this as *const CombineCompares_2_f64))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_One_const_bf3b7(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(
            &raw mut (*CombineCompares_2_f64::m(this as *const CombineCompares_2_f64))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_compare_combine_unittest_ThirtyTwo_const_b7817(this: *const Self) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(
            &raw mut (*CombineCompares_2_f64::m(this as *const CombineCompares_2_f64))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            32.0,
        )
        .base
    }
}

pub unsafe fn CombineCompareLogic1_CombineCompareFloat32_1_f32_3(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 3>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<f32>,
) {
    let shape = kBalanced;
    for cmp0 in rt::values(
        __Cr_array_b7f31::<i32, 3>::begin_const(cmp_opcodes).__i_,
        __Cr_array_b7f31::<i32, 3>::end_const(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            __Cr_array_b7f31::<i32, 3>::begin_const(cmp_opcodes).__i_,
            __Cr_array_b7f31::<i32, 3>::end_const(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<TurboshaftBinop, 1> { __elems_: [logic] };
                        let compare_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [cmp0, cmp1] };
                        let mut gen_ = <CombineCompareFloat32<1>>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        <CombineCompares<1, f32>>::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_6bc73(&raw mut gen_ as *mut CombineCompares<1, f32>, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<f32, 4> { __elems_: [a, b, b, a] };
                                let expected = <CombineCompares<1, f32>>::turboshaft_compare_combine_unittest_Expected_array_f32_4_ref_5d275(&raw mut gen_ as *mut CombineCompares<1, f32>, &raw mut call_inputs);
                                let actual =
                                    CallHelper::<u32>::Call_f32_f32_f32_f32(m as *mut CallHelper<u32>, a, b, b, a);
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic1_CombineCompareFloat64_1_f64_3(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 3>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<f64>,
) {
    let shape = kBalanced;
    for cmp0 in rt::values(
        __Cr_array_b7f31::<i32, 3>::begin_const(cmp_opcodes).__i_,
        __Cr_array_b7f31::<i32, 3>::end_const(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            __Cr_array_b7f31::<i32, 3>::begin_const(cmp_opcodes).__i_,
            __Cr_array_b7f31::<i32, 3>::end_const(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<TurboshaftBinop, 1> { __elems_: [logic] };
                        let compare_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [cmp0, cmp1] };
                        let mut gen_ = <CombineCompareFloat64<1>>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        <CombineCompares<1, f64>>::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_6bc73(&raw mut gen_ as *mut CombineCompares<1, f64>, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<f64, 4> { __elems_: [a, b, b, a] };
                                let expected = <CombineCompares<1, f64>>::turboshaft_compare_combine_unittest_Expected_array_f64_4_ref_730a8(&raw mut gen_ as *mut CombineCompares<1, f64>, &raw mut call_inputs);
                                let actual =
                                    CallHelper::<u32>::Call_f64_f64_f64_f64(m as *mut CallHelper<u32>, a, b, b, a);
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic1_CombineCompareWord32_1_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<u32>,
) {
    let shape = kBalanced;
    for cmp0 in rt::values(
        __Cr_array_b7f31::<i32, 6>::begin_const(cmp_opcodes).__i_,
        __Cr_array_b7f31::<i32, 6>::end_const(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            __Cr_array_b7f31::<i32, 6>::begin_const(cmp_opcodes).__i_,
            __Cr_array_b7f31::<i32, 6>::end_const(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<TurboshaftBinop, 1> { __elems_: [logic] };
                        let compare_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [cmp0, cmp1] };
                        let mut gen_ = CombineCompareWord32_1::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        <CombineCompares<1, u32>>::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_6bc73(&raw mut gen_ as *mut CombineCompares<1, u32>, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, b, b, a] };
                                let expected = <CombineCompares<1, u32>>::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_95e69(&raw mut gen_ as *mut CombineCompares<1, u32>, &raw mut call_inputs);
                                let actual =
                                    CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic1_CombineCompareWord64_1_usize_5(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<usize>,
) {
    let shape = kBalanced;
    for cmp0 in rt::values(
        __Cr_array_b7f31::<i32, 5>::begin_const(cmp_opcodes).__i_,
        __Cr_array_b7f31::<i32, 5>::end_const(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            __Cr_array_b7f31::<i32, 5>::begin_const(cmp_opcodes).__i_,
            __Cr_array_b7f31::<i32, 5>::end_const(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<TurboshaftBinop, 1> { __elems_: [logic] };
                        let compare_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [cmp0, cmp1] };
                        let mut gen_ = <CombineCompareWord64<1>>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        <CombineCompares<1, usize>>::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_6bc73(&raw mut gen_ as *mut CombineCompares<1, usize>, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<usize, 4> { __elems_: [a, b, b, a] };
                                let expected = <CombineCompares<1, usize>>::turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_633ac(&raw mut gen_ as *mut CombineCompares<1, usize>, &raw mut call_inputs);
                                let actual = CallHelper::<u32>::Call_usize_usize_usize_usize(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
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
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic1_CombineCompareWord32_1_u32_6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_015e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                730,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                730,
            ),
            unique_ptr_015e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test,
                >::internal_new_9f63f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic1_CombineCompareFloat32_1_f32_3(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kFloat32CmpOpcodes.p(),
            Some(MachineType::Float32),
            float32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat32Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                735,
            ),
            unique_ptr_ea93::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test,
                >::internal_new_e609d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic1_CombineCompareWord64_1_usize_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7327);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                742,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                742,
            ),
            unique_ptr_7327::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test,
                >::internal_new_a9279());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic1_CombineCompareFloat64_1_f64_3(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kFloat64CmpOpcodes.p(),
            Some(MachineType::Float64),
            float64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae02);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat64Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                747,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                747,
            ),
            unique_ptr_ae02::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test,
                >::internal_new_0ccbc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareFloat32_2_f32_3(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 3>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<f32>,
) {
    let shape = kUnbalanced;
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 3>::op_index_const(cmp_opcodes, 2);
    let cmp1 = *__Cr_array_b7f31::<i32, 3>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 3>::op_index_const(cmp_opcodes, 0);
    let compare_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(zone);
                rt::local!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [logic0, logic1] };
                let mut gen_ = CombineCompareFloat32_2::new_array_TurboshaftBinop_2(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_f32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_e5b89(
                    &raw mut gen_ as *mut CombineCompares_2_f32,
                    &raw mut inputs,
                );
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = __Cr_array_b7f31::<f32, 4> { __elems_: [a, b, b, a] };
                        let expected =
                            CombineCompares_2_f32::turboshaft_compare_combine_unittest_Expected_array_f32_4_ref_d3e57(
                                &raw mut gen_ as *mut CombineCompares_2_f32,
                                &raw mut call_inputs,
                            );
                        let actual = CallHelper::<u32>::Call_f32_f32_f32_f32(m as *mut CallHelper<u32>, a, b, b, a);
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareFloat64_2_f64_3(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 3>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<f64>,
) {
    let shape = kUnbalanced;
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 3>::op_index_const(cmp_opcodes, 2);
    let cmp1 = *__Cr_array_b7f31::<i32, 3>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 3>::op_index_const(cmp_opcodes, 0);
    let compare_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(zone);
                rt::local!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [logic0, logic1] };
                let mut gen_ = CombineCompareFloat64_2::new_array_TurboshaftBinop_2(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_f64::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_e5b89(
                    &raw mut gen_ as *mut CombineCompares_2_f64,
                    &raw mut inputs,
                );
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = __Cr_array_b7f31::<f64, 4> { __elems_: [a, b, b, a] };
                        let expected =
                            CombineCompares_2_f64::turboshaft_compare_combine_unittest_Expected_array_f64_4_ref_cb3de(
                                &raw mut gen_ as *mut CombineCompares_2_f64,
                                &raw mut call_inputs,
                            );
                        let actual = CallHelper::<u32>::Call_f64_f64_f64_f64(m as *mut CallHelper<u32>, a, b, b, a);
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareWord32_2_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<u32>,
) {
    let shape = kUnbalanced;
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 2);
    let cmp1 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 0);
    let compare_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(zone);
                rt::local!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [logic0, logic1] };
                let mut gen_ = CombineCompareWord32_2::new_array_TurboshaftBinop_2(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_e5b89(
                    &raw mut gen_ as *mut CombineCompares_2_u32,
                    &raw mut inputs,
                );
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, b, b, a] };
                        let expected =
                            CombineCompares_2_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_24f07(
                                &raw mut gen_ as *mut CombineCompares_2_u32,
                                &raw mut call_inputs,
                            );
                        let actual = CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareWord64_2_usize_5(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<usize>,
) {
    let shape = kUnbalanced;
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 2);
    let cmp1 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 0);
    let compare_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(zone);
                rt::local!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = __Cr_array_b7f31::<i32, 2> { __elems_: [logic0, logic1] };
                let mut gen_ = CombineCompareWord64_2::new_array_TurboshaftBinop_2(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_usize::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_e5b89(
                    &raw mut gen_ as *mut CombineCompares_2_usize,
                    &raw mut inputs,
                );
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = __Cr_array_b7f31::<usize, 4> { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_2_usize::turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_f1743(&raw mut gen_ as *mut CombineCompares_2_usize, &raw mut call_inputs);
                        let actual =
                            CallHelper::<u32>::Call_usize_usize_usize_usize(m as *mut CallHelper<u32>, a, b, b, a);
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic2_CombineCompareWord32_2_u32_6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df03);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                798,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                798,
            ),
            unique_ptr_df03::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test,
                >::internal_new_1d976());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic2_CombineCompareFloat32_2_f32_3(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kFloat32CmpOpcodes.p(),
            Some(MachineType::Float32),
            float32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a55d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat32Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                803,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                803,
            ),
            unique_ptr_a55d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test,
                >::internal_new_3dbe7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic2_CombineCompareWord64_2_usize_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e071);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                810,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                810,
            ),
            unique_ptr_e071::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test,
                >::internal_new_41861());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic2_CombineCompareFloat64_2_f64_3(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kFloat64CmpOpcodes.p(),
            Some(MachineType::Float64),
            float64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1866);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat64Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                815,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                815,
            ),
            unique_ptr_1866::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test,
                >::internal_new_2af0d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn CombineCompareLogic3Zero_CombineCompareWord32_3_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<u32>,
) {
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 0);
    let cmp1 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 2);
    let cmp3 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 3);
    let compare_ops = __Cr_array_b7f31::<i32, 4> { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new_array_TurboshaftBinop_3(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                CombineCompareWord32_3::turboshaft_compare_combine_unittest_Zero_const_d11e8(
                                    &raw const gen_,
                                ),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(
                            &raw mut gen_ as *mut CombineCompares_3_u32,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, b, 0, a] };
                                let expected = CombineCompares_3_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_cc36c(&raw mut gen_ as *mut CombineCompares_3_u32, &raw mut call_inputs);
                                let actual =
                                    CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic3Zero_CombineCompareWord64_3_usize_5(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<usize>,
) {
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 0);
    let cmp1 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 2);
    let cmp3 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 3);
    let compare_ops = __Cr_array_b7f31::<i32, 4> { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new_array_TurboshaftBinop_3(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                CombineCompareWord64_3::turboshaft_compare_combine_unittest_Zero_const_670bf(
                                    &raw const gen_,
                                ),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_usize::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(&raw mut gen_ as *mut CombineCompares_3_usize, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<usize, 4> { __elems_: [a, b, 0, a] };
                                let expected = CombineCompares_3_usize::turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_46e76(&raw mut gen_ as *mut CombineCompares_3_usize, &raw mut call_inputs);
                                let actual = CallHelper::<u32>::Call_usize_usize_usize_usize(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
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
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic3Zero_CombineCompareWord32_3_u32_6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e34e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_e34e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test,
                >::internal_new_03be6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic3Zero_CombineCompareWord64_3_usize_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_243c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            unique_ptr_243c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test,
                >::internal_new_929f7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn CombineCompareLogic3One_CombineCompareWord32_3_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<u32>,
) {
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 4);
    let cmp1 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 2);
    let cmp3 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 0);
    let compare_ops = __Cr_array_b7f31::<i32, 4> { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new_array_TurboshaftBinop_3(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                CombineCompareWord32_3::turboshaft_compare_combine_unittest_One_const_b460a(
                                    &raw const gen_,
                                ),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(
                            &raw mut gen_ as *mut CombineCompares_3_u32,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [1, b, b, a] };
                                let expected = CombineCompares_3_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_cc36c(&raw mut gen_ as *mut CombineCompares_3_u32, &raw mut call_inputs);
                                let actual =
                                    CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic3One_CombineCompareWord64_3_usize_5(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<usize>,
) {
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 4);
    let cmp1 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 1);
    let cmp2 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 2);
    let cmp3 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 0);
    let compare_ops = __Cr_array_b7f31::<i32, 4> { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new_array_TurboshaftBinop_3(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                CombineCompareWord64_3::turboshaft_compare_combine_unittest_One_const_19d39(
                                    &raw const gen_,
                                ),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_usize::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(&raw mut gen_ as *mut CombineCompares_3_usize, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<usize, 4> { __elems_: [1, b, b, a] };
                                let expected = CombineCompares_3_usize::turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_46e76(&raw mut gen_ as *mut CombineCompares_3_usize, &raw mut call_inputs);
                                let actual = CallHelper::<u32>::Call_usize_usize_usize_usize(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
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
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic3One_CombineCompareWord32_3_u32_6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2dfb_a2dfb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            __Cr_unique_ptr_2dfb_a2dfb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test,
                >::internal_new_4163a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic3One_CombineCompareWord64_3_usize_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca14);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            unique_ptr_ca14::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test,
                >::internal_new_60259());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn CombineCompareLogic3ThirtyTwo_CombineCompareWord32_3_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<u32>,
) {
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 0);
    let cmp1 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 3);
    let cmp2 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 2);
    let cmp3 = *__Cr_array_b7f31::<i32, 6>::op_index_const(cmp_opcodes, 4);
    let compare_ops = __Cr_array_b7f31::<i32, 4> { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic3ThirtyTwo".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new_array_TurboshaftBinop_3(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                CombineCompareWord32_3::turboshaft_compare_combine_unittest_ThirtyTwo_const_3c977(
                                    &raw const gen_,
                                ),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(
                            &raw mut gen_ as *mut CombineCompares_3_u32,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, 32, b, a] };
                                let expected = CombineCompares_3_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_cc36c(&raw mut gen_ as *mut CombineCompares_3_u32, &raw mut call_inputs);
                                let actual =
                                    CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic3ThirtyTwo_CombineCompareWord64_3_usize_5(
    isolate: *mut Isolate,
    cmp_opcodes: *const __Cr_array_b7f31<i32, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const base_Vector_d161b<usize>,
) {
    let branch_pattern = kNone;
    let cmp0 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 0);
    let cmp1 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 3);
    let cmp2 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 2);
    let cmp3 = *__Cr_array_b7f31::<i32, 5>::op_index_const(cmp_opcodes, 4);
    let compare_ops = __Cr_array_b7f31::<i32, 4> { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::local!(zone, Zone);
                        Zone::ctor(zone, Isolate::allocator(isolate), c"CombineCompareLogic3ThirtyTwo".as_ptr());
                        let _zone = rt::guard(zone);
                        rt::local!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = __Cr_array_b7f31::<i32, 3> { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new_array_TurboshaftBinop_3(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                CombineCompareWord64_3::turboshaft_compare_combine_unittest_ThirtyTwo_const_62f76(
                                    &raw const gen_,
                                ),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_usize::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_36b61(&raw mut gen_ as *mut CombineCompares_3_usize, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = __Cr_array_b7f31::<usize, 4> { __elems_: [a, 32, b, a] };
                                let expected = CombineCompares_3_usize::turboshaft_compare_combine_unittest_Expected_array_usize_4_ref_46e76(&raw mut gen_ as *mut CombineCompares_3_usize, &raw mut call_inputs);
                                let actual = CallHelper::<u32>::Call_usize_usize_usize_usize(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                                rt::check!(_cmp, V8_Fatal, c"expected == actual");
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
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic3ThirtyTwo_CombineCompareWord32_3_u32_6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa5a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic3ThirtyTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                986,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                986,
            ),
            unique_ptr_fa5a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test,
                >::internal_new_3d776());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        CombineCompareLogic3ThirtyTwo_CombineCompareWord64_3_usize_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7556);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic3ThirtyTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                992,
            ),
            unique_ptr_7556::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test,
                >::internal_new_8243b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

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
pub struct TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let shape = kUnbalanced;
        let branch_pattern = kNone;
        let logic_ops = __Cr_array_b7f31::<i32, 4> {
            __elems_: [
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
            ],
        };
        let compare_ops = __Cr_array_b7f31::<i32, 5> {
            __elems_: [
                turboshaft_comparison::kWord32Equal,
                turboshaft_comparison::kInt32LessThan,
                turboshaft_comparison::kInt32LessThanOrEqual,
                turboshaft_comparison::kUint32LessThan,
                turboshaft_comparison::kUint32LessThanOrEqual,
            ],
        };
        for invert_pattern in rt::values_in(kInvertPatterns.p()) {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            rt::local!(zone, Zone);
            Zone::ctor(
                zone,
                Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                c"TestBody".as_ptr(),
            );
            let _zone = rt::guard(zone);
            rt::local!(m, RawMachineAssemblerTester_u32);
            RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                zone,
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
            );
            let _m = rt::guard(m);
            let mut gen_ = CombineCompareWord32_4::new_array_TurboshaftBinop_4(
                m,
                shape,
                invert_pattern,
                branch_pattern,
                logic_ops,
                compare_ops,
            );
            let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                __elems_: [
                    RawMachineAssemblerTester_u32::Parameter(m, 0),
                    RawMachineAssemblerTester_u32::Parameter(m, 1),
                    RawMachineAssemblerTester_u32::Parameter(m, 2),
                    RawMachineAssemblerTester_u32::Parameter(m, 3),
                ],
            };
            CombineCompares_4_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_2b4fa(
                &raw mut gen_.base,
                &raw mut inputs,
            );
            let range_2 = ValueHelper::uint32_vector();
            for a in rt::values(range_2.begin(), range_2.end()) {
                let range_3 = ValueHelper::uint32_vector();
                for b in rt::values(range_3.begin(), range_3.end()) {
                    let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, b, b, a] };
                    let expected =
                        CombineCompares_4_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_c319e(
                            &raw mut gen_.base,
                            &raw mut call_inputs,
                        );
                    let actual = CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                    let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                    rt::check!(_cmp, V8_Fatal, c"expected == actual");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_VTABLE.0.0.slots as *const rt::Table;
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
}

pub static TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0047_d0047);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            __Cr_unique_ptr_0047_d0047::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test>>(
                    TestFactoryImpl::<TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test>::internal_new_4e736(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let shape = kUnbalanced;
        let logic_ops = __Cr_array_b7f31::<i32, 4> {
            __elems_: [
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
            ],
        };
        let compare_ops = __Cr_array_b7f31::<i32, 5> {
            __elems_: [
                turboshaft_comparison::kWord32Equal,
                turboshaft_comparison::kInt32LessThan,
                turboshaft_comparison::kInt32LessThanOrEqual,
                turboshaft_comparison::kUint32LessThan,
                turboshaft_comparison::kUint32LessThanOrEqual,
            ],
        };
        for branch_pattern in rt::values_in(kBranchPatterns.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
                rt::local!(zone, Zone);
                Zone::ctor(
                    zone,
                    Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    c"TestBody".as_ptr(),
                );
                let _zone = rt::guard(zone);
                rt::local!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    zone,
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                );
                let _m = rt::guard(m);
                let mut gen_ = CombineCompareWord32_4::new_array_TurboshaftBinop_4(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_4_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_2b4fa(
                    &raw mut gen_.base,
                    &raw mut inputs,
                );
                let range_3 = ValueHelper::uint32_vector();
                for a in rt::values(range_3.begin(), range_3.end()) {
                    let range_4 = ValueHelper::uint32_vector();
                    for b in rt::values(range_4.begin(), range_4.end()) {
                        let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, b, b, a] };
                        let expected =
                            CombineCompares_4_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_c319e(
                                &raw mut gen_.base,
                                &raw mut call_inputs,
                            );
                        let actual = CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b98);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareBranchesMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            unique_ptr_9b98::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test,
                >::internal_new_6bb0b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let logic_ops = __Cr_array_b7f31::<i32, 5> {
            __elems_: [
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
            ],
        };
        let compare_ops = __Cr_array_b7f31::<i32, 6> {
            __elems_: [
                turboshaft_comparison::kWord32Equal,
                turboshaft_comparison::kInt32LessThan,
                turboshaft_comparison::kInt32LessThanOrEqual,
                turboshaft_comparison::kUint32LessThan,
                turboshaft_comparison::kUint32LessThanOrEqual,
                turboshaft_comparison::kWord32Equal,
            ],
        };
        let branch_pattern = kNone;
        for shape in rt::values_in(kGraphShapes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
                rt::local!(zone, Zone);
                Zone::ctor(
                    zone,
                    Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                    c"TestBody".as_ptr(),
                );
                let _zone = rt::guard(zone);
                rt::local!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    zone,
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                );
                let _m = rt::guard(m);
                let mut gen_ = CombineCompareWord32_5::new_array_TurboshaftBinop_5(
                    m,
                    shape,
                    invert_pattern,
                    branch_pattern,
                    logic_ops,
                    compare_ops,
                );
                let mut inputs = __Cr_array_b7f31::<OpIndex, 4> {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_5_u32::turboshaft_compare_combine_unittest_BuildGraph_array_OpIndex_4_ref_7f081(
                    &raw mut gen_.base,
                    &raw mut inputs,
                );
                let range_3 = ValueHelper::uint32_vector();
                for a in rt::values(range_3.begin(), range_3.end()) {
                    let range_4 = ValueHelper::uint32_vector();
                    for b in rt::values(range_4.begin(), range_4.end()) {
                        let mut call_inputs = __Cr_array_b7f31::<u32, 4> { __elems_: [a, b, b, a] };
                        let expected =
                            CombineCompares_5_u32::turboshaft_compare_combine_unittest_Expected_array_u32_4_ref_58b5c(
                                &raw mut gen_.base,
                                &raw mut call_inputs,
                            );
                        let actual = CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, b, a);
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa86);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareMaxDepthPlusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            unique_ptr_fa86::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test,
                >::internal_new_c7de9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // cmp cmp cmp cmp cmp cmp
        //  |   |   |   |   |   |
        //  logic   logic   logic
        //    |       |       |
        //     - cmp -        |
        //        |           |
        //         -- logic --
        let run = TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda { _empty: 0 };
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::local!(zone, Zone);
        Zone::ctor(
            zone,
            Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(zone);
        rt::local!(m, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            zone,
            MachineType::Uint32(),
            MachineType::Uint32(),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let cmp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 1)));
        let cmp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 0)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 1024)));
        let cmp3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 2)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 3)));
        let cmp4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 2)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 4096)));
        let cmp5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 0)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 3)));
        let cmp6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 1)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(RawMachineAssemblerTester_u32::Parameter(m, 2)));
        let logic1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cmp1), ConstOrV_Word32_u32::new_Word32(cmp2));
        let logic2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cmp3), ConstOrV_Word32_u32::new_Word32(cmp4));
        let logic3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cmp5), ConstOrV_Word32_u32::new_Word32(cmp6));
        let cmp7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(logic1), ConstOrV_Word32_u32::new_Word32(logic2));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(cmp7), ConstOrV_Word32_u32::new_Word32(logic3)).base);
        for a in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
            for b in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                for c in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                    for d in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                        let result = CallHelper::<u32>::Call_u32_u32_u32_u32(m as *mut CallHelper<u32>, a, b, c, d);
                        let expected =
                            TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda::call(
                                &raw const run,
                                a,
                                b,
                                c,
                                d,
                            );
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(result, expected);
                        rt::check!(_cmp, V8_Fatal, c"result == expected");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_044d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareTwoLogicInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            unique_ptr_044d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test,
                >::internal_new_7e90d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test),
    pub delete: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test),
    pub SetUp: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test),
    pub TearDown: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test),
    pub TestBody: unsafe fn(*mut TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_vtable {
        destroy: TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let run = TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda { _empty: 0 };
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::local!(zone, Zone);
        Zone::ctor(
            zone,
            Isolate::allocator(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(zone);
        rt::local!(m, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            zone,
            MachineType::Uint32(),
            MachineType::Uint32(),
            MachineType::Float32(),
            MachineType::Float64(),
        );
        let _m = rt::guard(m);
        let a = V::<WordWithBits<32>>::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 0));
        let b = V::<WordWithBits<32>>::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 1));
        let c = V::<FloatWithBits<32>>::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 2));
        let d = V::<FloatWithBits<64>>::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 3));
        let fcmp0 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_1cac5(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 0.0f64 as f32)), ConstOrV_Float32_f32::new_Float32(c));
        let icmp0 = RawMachineAssemblerTester_u32::Int32GreaterThanOrEqual(m, b, a);
        let and0 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(fcmp0), ConstOrV_Word32_u32::new_Word32(icmp0));
        let fcmp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::new_Float32(c), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Constant_f32_67852(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, -1.0f64 as f32)));
        let or0 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(and0), ConstOrV_Word32_u32::new_Word32(fcmp1));
        let icmp1 = RawMachineAssemblerTester_u32::Uint32GreaterThan(m, b, a);
        let and1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(or0), ConstOrV_Word32_u32::new_Word32(icmp1));
        let fcmp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_07867(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Constant_f64_45e0d(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, 1.0)), ConstOrV_Float64_f64::new_Float64(d));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*m).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(and1), ConstOrV_Word32_u32::new_Word32(fcmp2)).base);
        for a in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
            for b in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                for c in rt::values((*float32_test_vector.p()).begin(), (*float32_test_vector.p()).end()) {
                    for d in rt::values((*float64_test_vector.p()).begin(), (*float64_test_vector.p()).end()) {
                        let result = CallHelper::<u32>::Call_u32_u32_f32_f64(m as *mut CallHelper<u32>, a, b, c, d);
                        let expected =
                            TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda::call(
                                &raw const run,
                                a,
                                b,
                                c,
                                d,
                            ) as u32;
                        let _cmp = base_CmpEQImpl_T_T_424_88ed3(result, expected);
                        rt::check!(_cmp, V8_Fatal, c"result == expected");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b35);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloatAndIntMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1191,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1191,
            ),
            unique_ptr_9b35::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test>,
                >(TestFactoryImpl::<
                    TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test,
                >::internal_new_b83e1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda {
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
