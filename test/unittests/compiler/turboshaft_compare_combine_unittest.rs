// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{Vector_const_f32, Vector_const_f64, Vector_const_u32, Vector_const_usize};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V_Float32,
    V_Float64, V_Word32,
};
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::copies::lib::array::{array_f32_4, array_f64_4, array_usize_4};
use crate::src::copies::lib::span::{span_const_f32, span_const_f64, span_const_u32, span_const_usize};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper_u32;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    CompareWrapper, IntBinopWrapper_u32, RawMachineAssemblerTester_u32, TurboshaftBinop, TurboshaftComparison,
    turboshaft_binop, turboshaft_comparison,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_73ae_712_3df3ed9ec3e873ae, __Cr_make_unique_c4b9_712_ec4b9, __Cr_make_unique_cd4a_712_9cd4a,
    __Cr_unique_ptr_0047_d0047, __Cr_unique_ptr_2dfb_a2dfb, make_unique_2768, make_unique_2b6b, make_unique_3593,
    make_unique_4e34, make_unique_573b, make_unique_5e31, make_unique_6b57, make_unique_7160, make_unique_755d,
    make_unique_abc7, make_unique_bce6, make_unique_ca3b, make_unique_d5de, make_unique_d77e, make_unique_eca6,
    make_unique_f8b9, unique_ptr_015e, unique_ptr_044d, unique_ptr_1866, unique_ptr_243c, unique_ptr_7327,
    unique_ptr_7556, unique_ptr_9b35, unique_ptr_9b98, unique_ptr_a55d, unique_ptr_ae02, unique_ptr_ca14,
    unique_ptr_df03, unique_ptr_e071, unique_ptr_e34e, unique_ptr_ea93, unique_ptr_fa5a, unique_ptr_fa86,
};
use crate::test_::unittests::copies::lib::array::{
    array_OpIndex_4, array_TurboshaftBinop_1, array_TurboshaftBinop_2, array_TurboshaftBinop_3,
    array_TurboshaftBinop_4, array_TurboshaftBinop_5, array_TurboshaftComparison_2, array_TurboshaftComparison_3,
    array_TurboshaftComparison_4, array_TurboshaftComparison_5, array_TurboshaftComparison_6, array_V_Word32_1,
    array_V_Word32_2, array_V_Word32_3, array_V_Word32_4, array_V_Word32_5, array_V_Word32_6, array_u32_1, array_u32_2,
    array_u32_3, array_u32_4, array_u32_5, array_u32_6,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_2b4a, Assembler_LoadStoreSimplificationReducer,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithIsolateAndZone, SuiteApiResolver_TestWithIsolateAndZone,
};
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static kLogicOpcodes: rt::Const<[TurboshaftBinop; 2]> =
    rt::Const::new([turboshaft_binop::kWord32BitwiseAnd, turboshaft_binop::kWord32BitwiseOr]);

pub static kInt32CmpOpcodes: rt::Const<array_TurboshaftComparison_6> = rt::Const::new(array_TurboshaftComparison_6 {
    __elems_: [
        turboshaft_comparison::kTaggedEqual,
        turboshaft_comparison::kWord32Equal,
        turboshaft_comparison::kInt32LessThan,
        turboshaft_comparison::kInt32LessThanOrEqual,
        turboshaft_comparison::kUint32LessThan,
        turboshaft_comparison::kUint32LessThanOrEqual,
    ],
});

pub static kInt64CmpOpcodes: rt::Const<array_TurboshaftComparison_5> = rt::Const::new(array_TurboshaftComparison_5 {
    __elems_: [
        turboshaft_comparison::kWord64Equal,
        turboshaft_comparison::kInt64LessThan,
        turboshaft_comparison::kInt64LessThanOrEqual,
        turboshaft_comparison::kUint64LessThan,
        turboshaft_comparison::kUint64LessThanOrEqual,
    ],
});

pub static kFloat32CmpOpcodes: rt::Const<array_TurboshaftComparison_3> = rt::Const::new(array_TurboshaftComparison_3 {
    __elems_: [
        turboshaft_comparison::kFloat32Equal,
        turboshaft_comparison::kFloat32LessThan,
        turboshaft_comparison::kFloat32LessThanOrEqual,
    ],
});

pub static kFloat64CmpOpcodes: rt::Const<array_TurboshaftComparison_3> = rt::Const::new(array_TurboshaftComparison_3 {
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

// These are shorter versions of ValueHelper::uint32_vector() and
// ValueHelper::uint64_vector() (which are used by FOR_UINT32_INPUTS and
// FOR_UINT64_INPUTS).
pub static uint32_test_array: rt::Const<[u32; 13]> = rt::Const::new([
    0, 1, 0xFFFFFFFF, 0x1B09788B, 5, 8, 0x273A798E, 0x56123761, 0xFFFFFFFD, 0x001FFFFF, 0x0007FFFF, 0x7FC00000,
    0x7F876543,
]);

pub static uint32_test_vector: rt::Const<Vector_const_u32> = rt::Const::new(Vector_const_u32 {
    span_: span_const_u32 { __data_: uint32_test_array.p() as *const u32, __size_: 13 },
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

pub static uint64_test_vector: rt::Const<Vector_const_usize> = rt::Const::new(Vector_const_usize {
    span_: span_const_usize { __data_: uint64_test_array.p() as *const usize, __size_: 16 },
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

pub static float32_test_vector: rt::Const<Vector_const_f32> = rt::Const::new(Vector_const_f32 {
    span_: span_const_f32 { __data_: float32_test_array.p() as *const f32, __size_: 16 },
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

pub static float64_test_vector: rt::Const<Vector_const_f64> = rt::Const::new(Vector_const_f64 {
    span_: span_const_f64 { __data_: float64_test_array.p() as *const f64, __size_: 15 },
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_f64_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_1_f64, *mut CompareWrapper, f64, f64) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_1_f64) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_1_f64) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_1_f64) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_f64 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_1,
    pub compare_ops_: array_TurboshaftComparison_2,
}

pub static CombineCompares_1_f64_VTABLE: rt::Const<(rt::VTable<CombineCompares_1_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_1_f64_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_f32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_1_f32, *mut CompareWrapper, f32, f32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_1_f32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_1_f32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_1_f32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_f32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_1,
    pub compare_ops_: array_TurboshaftComparison_2,
}

pub static CombineCompares_1_f32_VTABLE: rt::Const<(rt::VTable<CombineCompares_1_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_1_f32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_u32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_1_u32, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_1_u32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_1_u32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_1_u32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_1,
    pub compare_ops_: array_TurboshaftComparison_2,
}

pub static CombineCompares_1_u32_VTABLE: rt::Const<(rt::VTable<CombineCompares_1_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_1_u32_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_usize_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_1_usize, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_1_usize) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_1_usize) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_1_usize) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_1_usize {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_1,
    pub compare_ops_: array_TurboshaftComparison_2,
}

pub static CombineCompares_1_usize_VTABLE: rt::Const<(rt::VTable<CombineCompares_1_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompares_1_usize_vtable {
            EvalCompare: |p0, p1, p2, p3| rt::pure_virtual(),
            Zero: |p0| rt::pure_virtual(),
            One: |p0| rt::pure_virtual(),
            ThirtyTwo: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_f64_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_2_f64, *mut CompareWrapper, f64, f64) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_2_f64) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_2_f64) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_2_f64) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_f64 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_2,
    pub compare_ops_: array_TurboshaftComparison_3,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_f32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_2_f32, *mut CompareWrapper, f32, f32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_2_f32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_2_f32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_2_f32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_f32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_2,
    pub compare_ops_: array_TurboshaftComparison_3,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_u32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_2_u32, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_2_u32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_2_u32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_2_u32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_2,
    pub compare_ops_: array_TurboshaftComparison_3,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_usize_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_2_usize, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_2_usize) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_2_usize) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_2_usize) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_2_usize {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_2,
    pub compare_ops_: array_TurboshaftComparison_3,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_3_u32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_3_u32, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_3_u32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_3_u32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_3_u32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_3_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_3,
    pub compare_ops_: array_TurboshaftComparison_4,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_3_usize_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_3_usize, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_3_usize) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_3_usize) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_3_usize) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_3_usize {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_3,
    pub compare_ops_: array_TurboshaftComparison_4,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_4_u32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_4_u32, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_4_u32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_4_u32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_4_u32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_4_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_4,
    pub compare_ops_: array_TurboshaftComparison_5,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_5_u32_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompares_5_u32, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompares_5_u32) -> OpIndex,
    pub One: unsafe fn(*const CombineCompares_5_u32) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompares_5_u32) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompares_5_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut RawMachineAssemblerTester_u32,
    pub graph_shape_: GraphShape,
    pub invert_pattern_: InvertPattern,
    pub branch_pattern_: BranchPattern,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
    pub logic_ops_: array_TurboshaftBinop_5,
    pub compare_ops_: array_TurboshaftComparison_6,
}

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

impl CombineCompares_1_f64 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_1_f32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_1_u32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_1_usize {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_2_f64 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_2_f32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_2_u32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_2_usize {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_3_u32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_3_usize {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_4_u32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_5_u32 {
    pub const NumInputs: u32 = 4;
}

impl CombineCompares_1_f64 {
    pub const NumCompares: u32 = 1 + 1;
}

impl CombineCompares_1_f32 {
    pub const NumCompares: u32 = 1 + 1;
}

impl CombineCompares_1_u32 {
    pub const NumCompares: u32 = 1 + 1;
}

impl CombineCompares_1_usize {
    pub const NumCompares: u32 = 1 + 1;
}

impl CombineCompares_2_f64 {
    pub const NumCompares: u32 = 2 + 1;
}

impl CombineCompares_2_f32 {
    pub const NumCompares: u32 = 2 + 1;
}

impl CombineCompares_2_u32 {
    pub const NumCompares: u32 = 2 + 1;
}

impl CombineCompares_2_usize {
    pub const NumCompares: u32 = 2 + 1;
}

impl CombineCompares_3_u32 {
    pub const NumCompares: u32 = 3 + 1;
}

impl CombineCompares_3_usize {
    pub const NumCompares: u32 = 3 + 1;
}

impl CombineCompares_4_u32 {
    pub const NumCompares: u32 = 4 + 1;
}

impl CombineCompares_5_u32 {
    pub const NumCompares: u32 = 5 + 1;
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_1,
        compare_ops: array_TurboshaftComparison_2,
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
        }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_1,
        compare_ops: array_TurboshaftComparison_2,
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
        }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_1,
        compare_ops: array_TurboshaftComparison_2,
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
        }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_1,
        compare_ops: array_TurboshaftComparison_2,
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
        }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_2,
        compare_ops: array_TurboshaftComparison_3,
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
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_2,
        compare_ops: array_TurboshaftComparison_3,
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
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_2,
        compare_ops: array_TurboshaftComparison_3,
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
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_2,
        compare_ops: array_TurboshaftComparison_3,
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
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_3,
        compare_ops: array_TurboshaftComparison_4,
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
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_3,
        compare_ops: array_TurboshaftComparison_4,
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
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_4,
        compare_ops: array_TurboshaftComparison_5,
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
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester_u32,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array_TurboshaftBinop_5,
        compare_ops: array_TurboshaftComparison_6,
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
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn GenerateReturn(this: *mut Self, combine: V_Word32) {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            AssemblerOpInterface_2b4a::Return(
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
            if Self::branch_pattern(this) as i32 == kDirect as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    combine,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            } else {
                let cond = Self::MakeNot(
                    this,
                    AssemblerOpInterface_2b4a::Word32Equal(
                        &raw mut (*Self::m(this))
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(combine),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                            &raw mut (*Self::m(this))
                                .base_Assembler_LoadStoreSimplificationReducer
                                .base_LoadStoreSimplificationReducer_f9ee
                                .base
                                .base
                                .base,
                            0,
                        )),
                    ),
                );
                AssemblerOpInterface_2b4a::Branch(
                    &raw mut (*Self::m(this))
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    cond,
                    Self::blocka(this),
                    Self::blockb(this),
                    branch_hint::kNone,
                );
            }
            Assembler_LoadStoreSimplificationReducer::Bind(
                &raw mut (*Self::m(this)).base_Assembler_LoadStoreSimplificationReducer,
                Self::blocka(this),
                SourceLocation::CurrentIfDebug(),
            );
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Return(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn MakeBinop(this: *mut Self, op: TurboshaftBinop, lhs: V_Word32, rhs: V_Word32) -> V_Word32 {
        match op {
            turboshaft_binop::kWord32BitwiseAnd => AssemblerOpInterface_2b4a::Word32BitwiseAnd(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            turboshaft_binop::kWord32BitwiseOr => AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(lhs),
                ConstOrV_Word32_u32::new_Word32(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn MakeCompare(this: *mut Self, op: TurboshaftComparison, lhs: OpIndex, rhs: OpIndex) -> V_Word32 {
        match op {
            turboshaft_comparison::kTaggedEqual => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord32Equal => AssemblerOpInterface_2b4a::Word32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThan => AssemblerOpInterface_2b4a::Int32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt32LessThanOrEqual => AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThan => AssemblerOpInterface_2b4a::Uint32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint32LessThanOrEqual => AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_OpIndex(lhs),
                ConstOrV_Word32_u32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kWord64Equal => AssemblerOpInterface_2b4a::Word64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThan => AssemblerOpInterface_2b4a::Int64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kInt64LessThanOrEqual => AssemblerOpInterface_2b4a::Int64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThan => AssemblerOpInterface_2b4a::Uint64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kUint64LessThanOrEqual => AssemblerOpInterface_2b4a::Uint64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_OpIndex(lhs),
                ConstOrV_Word64_usize::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32Equal => AssemblerOpInterface_2b4a::Float32Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThan => AssemblerOpInterface_2b4a::Float32LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat32LessThanOrEqual => AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float32_f32::new_OpIndex(lhs),
                ConstOrV_Float32_f32::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64Equal => AssemblerOpInterface_2b4a::Float64Equal(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThan => AssemblerOpInterface_2b4a::Float64LessThan(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            turboshaft_comparison::kFloat64LessThanOrEqual => AssemblerOpInterface_2b4a::Float64LessThanOrEqual(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Float64_f64::new_OpIndex(lhs),
                ConstOrV_Float64_f64::new_OpIndex(rhs),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn MakeNot(this: *mut Self, node: V_Word32) -> V_Word32 {
        AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*Self::m(this))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(node),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*Self::m(this))
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )),
        )
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn MakeNotCompare(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn MakeNotLogic(this: *mut Self, node: V_Word32) -> V_Word32 {
        let inverted = Self::MakeNot(this, node);
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 {
            Self::MakeNot(this, inverted)
        } else {
            inverted
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn ShouldInvertLogic(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn ShouldInvertCompare(this: *const Self) -> bool {
        Self::invert_pattern(this) as i32 == kInvertCompare as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareAndLogic as i32
            || Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_2::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_2::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_2::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_2::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_3::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_3::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_3::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_3::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_4::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_V_Word32_2 { __elems_: [first_combine, V_Word32::new()] };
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_4::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_V_Word32_2 { __elems_: [first_combine, V_Word32::new()] };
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_5::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_V_Word32_2 { __elems_: [first_combine, V_Word32::new()] };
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn BuildGraph(this: *mut Self, inputs: *mut array_OpIndex_4) {
        let mut compares = array_V_Word32_6::new();
        for i in 0..Self::NumCompares {
            let a = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let b = *array_OpIndex_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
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
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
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
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic =
                array_V_Word32_3 { __elems_: [first_combine, V_Word32::new(), V_Word32::new()] };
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
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                combine = Self::MakeBinop(this, Self::LogicOpcode(this, logic_idx), logic_node, combine);
            }
            Self::GenerateReturn(this, combine);
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn ExpectedReturn(this: *const Self, combine: u32) -> u32 {
        if Self::branch_pattern(this) as i32 == kNone as i32 {
            combine
        } else if Self::branch_pattern(this) as i32 == kDirect as i32 {
            (if combine == 0 { 0i32 } else { 1i32 }) as u32
        } else if Self::branch_pattern(this) as i32 == kEqualZero as i32 {
            (if combine == 0 { 1i32 } else { 0i32 }) as u32
        } else {
            (if combine != 0 { 1i32 } else { 0i32 }) as u32
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn InvertCompare(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertCompareDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn InvertLogic(this: *const Self, v: u32) -> u32 {
        if Self::invert_pattern(this) as i32 == kInvertLogicDouble as i32 { v } else { (v == 0) as u32 }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_f64_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_2);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_f64_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_f64_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareFloat64_1::EvalCompare(
                this as *const CombineCompareFloat64_1,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let mut first_combine: u32 = logicw.eval(
            *array_u32_2::op_index(&raw mut compare_results, 0),
            *array_u32_2::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_f32_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_2);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_f32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_f32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareFloat32_1::EvalCompare(
                this as *const CombineCompareFloat32_1,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let mut first_combine: u32 = logicw.eval(
            *array_u32_2::op_index(&raw mut compare_results, 0),
            *array_u32_2::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_u32_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_2);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_1::EvalCompare(
                this as *const CombineCompareWord32_1,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let mut first_combine: u32 = logicw.eval(
            *array_u32_2::op_index(&raw mut compare_results, 0),
            *array_u32_2::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_usize_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_2);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_usize_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_usize_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord64_1::EvalCompare(
                this as *const CombineCompareWord64_1,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_2::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let mut first_combine: u32 = logicw.eval(
            *array_u32_2::op_index(&raw mut compare_results, 0),
            *array_u32_2::op_index(&raw mut compare_results, 1),
        );
        if Self::ShouldInvertLogic(this) {
            first_combine = Self::InvertLogic(this, first_combine);
        }
        Self::ExpectedReturn(this, first_combine)
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_f64_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_3);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_f64_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_f64_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareFloat64_2::EvalCompare(
                this as *const CombineCompareFloat64_2,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 = logicw.eval(
            *array_u32_3::op_index(&raw mut compare_results, 0),
            *array_u32_3::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_3::at(&raw mut compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_1 { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_1::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_1::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_f32_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_3);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_f32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_f32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareFloat32_2::EvalCompare(
                this as *const CombineCompareFloat32_2,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 = logicw.eval(
            *array_u32_3::op_index(&raw mut compare_results, 0),
            *array_u32_3::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_3::at(&raw mut compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_1 { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_1::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_1::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_u32_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_3);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_2::EvalCompare(
                this as *const CombineCompareWord32_2,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 = logicw.eval(
            *array_u32_3::op_index(&raw mut compare_results, 0),
            *array_u32_3::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_3::at(&raw mut compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_1 { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_1::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_1::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_usize_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_3);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_usize_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_usize_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord64_2::EvalCompare(
                this as *const CombineCompareWord64_2,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_3::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 = logicw.eval(
            *array_u32_3::op_index(&raw mut compare_results, 0),
            *array_u32_3::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..2u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_3::at(&raw mut compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_1 { __elems_: [first_combine] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_1::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_3::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_1::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_u32_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_4);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_3::EvalCompare(
                this as *const CombineCompareWord32_3,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_4::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_4::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 = logicw.eval(
            *array_u32_4::op_index(&raw mut compare_results, 0),
            *array_u32_4::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_4::at(&raw mut compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_2 { __elems_: [first_combine, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_2::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_4::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_4::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_2::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_usize_4) -> u32 {
        let mut compare_results = rt::room!(array_u32_4);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_usize_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_usize_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord64_3::EvalCompare(
                this as *const CombineCompareWord64_3,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_4::op_index(&raw mut compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_4::op_index(&raw mut compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 = logicw.eval(
            *array_u32_4::op_index(&raw mut compare_results, 0),
            *array_u32_4::op_index(&raw mut compare_results, 1),
        );
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..3u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_4::at(&raw mut compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_2 { __elems_: [first_combine, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_2::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_4::at(&raw mut compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_4::at(&raw mut compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_2::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_u32_4) -> u32 {
        rt::large!(compare_results, array_u32_5);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_4::EvalCompare(
                this as *const CombineCompareWord32_4,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_5::op_index(compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_5::op_index(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 =
            logicw.eval(*array_u32_5::op_index(compare_results, 0), *array_u32_5::op_index(compare_results, 1));
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..4u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_5::at(compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_2 { __elems_: [first_combine, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_2::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_5::at(compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_5::at(compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_2::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn Expected(this: *mut Self, inputs: *mut array_u32_4) -> u32 {
        rt::large!(compare_results, array_u32_6);
        for i in 0..Self::NumCompares {
            let cmp_lhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i) % Self::NumInputs) as usize);
            let cmp_rhs = *array_u32_4::at(inputs, (2u32.wrapping_mul(i).wrapping_add(1) % Self::NumInputs) as usize);
            let mut cmpw = CompareWrapper::new(Self::CompareOpcode(this, i));
            let cmp_res: u32 = CombineCompareWord32_5::EvalCompare(
                this as *const CombineCompareWord32_5,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::ShouldInvertCompare(this) && i % 1 != 0 {
                *array_u32_6::op_index(compare_results, i as usize) = Self::InvertCompare(this, cmp_res);
            } else {
                *array_u32_6::op_index(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, 0));
        let first_combine: u32 =
            logicw.eval(*array_u32_6::op_index(compare_results, 0), *array_u32_6::op_index(compare_results, 1));
        if Self::graph_shape(this) as i32 == kUnbalanced as i32 {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::ShouldInvertLogic(this) && i % 1 != 0 {
                    combine = Self::InvertLogic(this, combine);
                }
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                combine = logicw.eval(*array_u32_6::at(compare_results, i.wrapping_add(1) as usize), combine);
            }
            Self::ExpectedReturn(this, combine)
        } else {
            let NumFirstLayerLogic: u32 = Self::NumCompares / 2;
            let mut first_layer_logic = array_u32_3 { __elems_: [first_combine, 0, 0] };
            for i in 1..NumFirstLayerLogic {
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, i));
                *array_u32_3::op_index(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array_u32_6::at(compare_results, 2u32.wrapping_mul(i) as usize),
                    *array_u32_6::at(compare_results, 2u32.wrapping_mul(i).wrapping_add(1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::ShouldInvertLogic(this) {
                combine = Self::InvertLogic(this, combine);
            }
            for i in 1..NumFirstLayerLogic {
                let mut logic_res = *array_u32_3::at(&raw mut first_layer_logic, i as usize);
                if Self::ShouldInvertLogic(this) && i % 2 == 0 {
                    logic_res = Self::InvertLogic(this, logic_res);
                }
                let logic_idx: u32 = NumFirstLayerLogic.wrapping_add(i).wrapping_sub(1);
                logicw = IntBinopWrapper_u32::new(Self::LogicOpcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::ExpectedReturn(this, combine)
        }
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn m(this: *const Self) -> *mut RawMachineAssemblerTester_u32 { (*this).m_ }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn graph_shape(this: *const Self) -> GraphShape { (*this).graph_shape_ }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn invert_pattern(this: *const Self) -> InvertPattern { (*this).invert_pattern_ }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn branch_pattern(this: *const Self) -> BranchPattern { (*this).branch_pattern_ }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_1::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_1::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_1::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_1::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_2::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_2::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_2::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_2::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_3::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_3::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_4::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn LogicOpcode(this: *const Self, i: u32) -> TurboshaftBinop {
        *array_TurboshaftBinop_5::at(&raw const (*this).logic_ops_, i as usize)
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_2::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_2::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_2::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_2::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_3::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_3::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_3::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_3::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_4::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_4::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_5::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn CompareOpcode(this: *const Self, i: u32) -> TurboshaftComparison {
        *array_TurboshaftComparison_6::at(&raw const (*this).compare_ops_, i as usize)
    }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl CombineCompares_1_f64 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_1_f32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_1_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_1_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_2_f64 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_2_f32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_2_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_2_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_3_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_3_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_4_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl CombineCompares_5_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_1_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord32_1, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord32_1) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord32_1) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord32_1) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_1 {
    pub base: CombineCompares_1_u32,
}

pub static CombineCompareWord32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32_1_vtable {
            EvalCompare: CombineCompareWord32_1::EvalCompare,
            Zero: CombineCompareWord32_1::Zero,
            One: CombineCompareWord32_1::One,
            ThirtyTwo: CombineCompareWord32_1::ThirtyTwo,
        },
    },));

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_1,
        p6: array_TurboshaftComparison_2,
    ) -> Self {
        let mut this = Self { base: CombineCompares_1_u32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_2_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord32_2, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord32_2) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord32_2) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord32_2) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_2 {
    pub base: CombineCompares_2_u32,
}

pub static CombineCompareWord32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32_2_vtable {
            EvalCompare: CombineCompareWord32_2::EvalCompare,
            Zero: CombineCompareWord32_2::Zero,
            One: CombineCompareWord32_2::One,
            ThirtyTwo: CombineCompareWord32_2::ThirtyTwo,
        },
    },));

impl CombineCompareWord32_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_2,
        p6: array_TurboshaftComparison_3,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_u32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_3_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord32_3, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord32_3) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord32_3) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord32_3) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_3 {
    pub base: CombineCompares_3_u32,
}

pub static CombineCompareWord32_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32_3_vtable {
            EvalCompare: CombineCompareWord32_3::EvalCompare,
            Zero: CombineCompareWord32_3::Zero,
            One: CombineCompareWord32_3::One,
            ThirtyTwo: CombineCompareWord32_3::ThirtyTwo,
        },
    },));

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_3,
        p6: array_TurboshaftComparison_4,
    ) -> Self {
        let mut this = Self { base: CombineCompares_3_u32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_4_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord32_4, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord32_4) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord32_4) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord32_4) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_4 {
    pub base: CombineCompares_4_u32,
}

pub static CombineCompareWord32_4_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32_4_vtable {
            EvalCompare: CombineCompareWord32_4::EvalCompare,
            Zero: CombineCompareWord32_4::Zero,
            One: CombineCompareWord32_4::One,
            ThirtyTwo: CombineCompareWord32_4::ThirtyTwo,
        },
    },));

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_4,
        p6: array_TurboshaftComparison_5,
    ) -> Self {
        let mut this = Self { base: CombineCompares_4_u32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_4_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_5_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord32_5, *mut CompareWrapper, u32, u32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord32_5) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord32_5) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord32_5) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord32_5 {
    pub base: CombineCompares_5_u32,
}

pub static CombineCompareWord32_5_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32_5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32_5_vtable {
            EvalCompare: CombineCompareWord32_5::EvalCompare,
            Zero: CombineCompareWord32_5::Zero,
            One: CombineCompareWord32_5::One,
            ThirtyTwo: CombineCompareWord32_5::ThirtyTwo,
        },
    },));

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_5,
        p6: array_TurboshaftComparison_6,
    ) -> Self {
        let mut this = Self { base: CombineCompares_5_u32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord32_5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }
}

impl CombineCompareWord32_2 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }
}

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }
}

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }
}

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).Int32Compare(lhs as i32, rhs as i32) as u32
    }
}

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
            &raw mut (*CombineCompares_1_u32::m(this as *const CombineCompares_1_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }
}

impl CombineCompareWord32_2 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
            &raw mut (*CombineCompares_1_u32::m(this as *const CombineCompares_1_u32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }
}

impl CombineCompareWord32_2 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
}

impl CombineCompareWord32_1 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
            &raw mut (*CombineCompares_1_u32::m(this as *const CombineCompares_1_u32))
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

impl CombineCompareWord32_2 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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

impl CombineCompareWord32_3 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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

impl CombineCompareWord32_4 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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

impl CombineCompareWord32_5 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word32Constant(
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
pub struct CombineCompareWord64_1_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord64_1, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord64_1) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord64_1) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord64_1) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_1 {
    pub base: CombineCompares_1_usize,
}

pub static CombineCompareWord64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64_1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64_1_vtable {
            EvalCompare: CombineCompareWord64_1::EvalCompare,
            Zero: CombineCompareWord64_1::Zero,
            One: CombineCompareWord64_1::One,
            ThirtyTwo: CombineCompareWord64_1::ThirtyTwo,
        },
    },));

impl CombineCompareWord64_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_1,
        p6: array_TurboshaftComparison_2,
    ) -> Self {
        let mut this = Self { base: CombineCompares_1_usize::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord64_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_2_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord64_2, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord64_2) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord64_2) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord64_2) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_2 {
    pub base: CombineCompares_2_usize,
}

pub static CombineCompareWord64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64_2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64_2_vtable {
            EvalCompare: CombineCompareWord64_2::EvalCompare,
            Zero: CombineCompareWord64_2::Zero,
            One: CombineCompareWord64_2::One,
            ThirtyTwo: CombineCompareWord64_2::ThirtyTwo,
        },
    },));

impl CombineCompareWord64_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_2,
        p6: array_TurboshaftComparison_3,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_usize::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_3_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareWord64_3, *mut CompareWrapper, usize, usize) -> u32,
    pub Zero: unsafe fn(*const CombineCompareWord64_3) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareWord64_3) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareWord64_3) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareWord64_3 {
    pub base: CombineCompares_3_usize,
}

pub static CombineCompareWord64_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64_3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64_3_vtable {
            EvalCompare: CombineCompareWord64_3::EvalCompare,
            Zero: CombineCompareWord64_3::Zero,
            One: CombineCompareWord64_3::One,
            ThirtyTwo: CombineCompareWord64_3::ThirtyTwo,
        },
    },));

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_3,
        p6: array_TurboshaftComparison_4,
    ) -> Self {
        let mut this = Self { base: CombineCompares_3_usize::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareWord64_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CombineCompareWord64_1 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).Int64Compare(lhs as isize, rhs as isize) as u32
    }
}

impl CombineCompareWord64_2 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).Int64Compare(lhs as isize, rhs as isize) as u32
    }
}

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).Int64Compare(lhs as isize, rhs as isize) as u32
    }
}

impl CombineCompareWord64_1 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
            &raw mut (*CombineCompares_1_usize::m(this as *const CombineCompares_1_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0,
        )
        .base
    }
}

impl CombineCompareWord64_2 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl CombineCompareWord64_1 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
            &raw mut (*CombineCompares_1_usize::m(this as *const CombineCompares_1_usize))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1,
        )
        .base
    }
}

impl CombineCompareWord64_2 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl CombineCompareWord64_1 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
            &raw mut (*CombineCompares_1_usize::m(this as *const CombineCompares_1_usize))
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

impl CombineCompareWord64_2 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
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

impl CombineCompareWord64_3 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Word64Constant(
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
pub struct CombineCompareFloat32_1_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareFloat32_1, *mut CompareWrapper, f32, f32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareFloat32_1) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareFloat32_1) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareFloat32_1) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32_1 {
    pub base: CombineCompares_1_f32,
}

pub static CombineCompareFloat32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32_1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat32_1_vtable {
            EvalCompare: CombineCompareFloat32_1::EvalCompare,
            Zero: CombineCompareFloat32_1::Zero,
            One: CombineCompareFloat32_1::One,
            ThirtyTwo: CombineCompareFloat32_1::ThirtyTwo,
        },
    },));

impl CombineCompareFloat32_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_1,
        p6: array_TurboshaftComparison_2,
    ) -> Self {
        let mut this = Self { base: CombineCompares_1_f32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat32_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32_2_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareFloat32_2, *mut CompareWrapper, f32, f32) -> u32,
    pub Zero: unsafe fn(*const CombineCompareFloat32_2) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareFloat32_2) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareFloat32_2) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat32_2 {
    pub base: CombineCompares_2_f32,
}

pub static CombineCompareFloat32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32_2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat32_2_vtable {
            EvalCompare: CombineCompareFloat32_2::EvalCompare,
            Zero: CombineCompareFloat32_2::Zero,
            One: CombineCompareFloat32_2::One,
            ThirtyTwo: CombineCompareFloat32_2::ThirtyTwo,
        },
    },));

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_2,
        p6: array_TurboshaftComparison_3,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_f32::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat32_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CombineCompareFloat32_1 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        (*cmpw).Float32Compare(lhs, rhs) as u32
    }
}

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        (*cmpw).Float32Compare(lhs, rhs) as u32
    }
}

impl CombineCompareFloat32_1 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float32Constant(
            &raw mut (*CombineCompares_1_f32::m(this as *const CombineCompares_1_f32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0.0f64 as f32,
        )
        .base
    }
}

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float32Constant(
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
}

impl CombineCompareFloat32_1 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float32Constant(
            &raw mut (*CombineCompares_1_f32::m(this as *const CombineCompares_1_f32))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1.0f64 as f32,
        )
        .base
    }
}

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float32Constant(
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
}

impl CombineCompareFloat32_1 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float32Constant(
            &raw mut (*CombineCompares_1_f32::m(this as *const CombineCompares_1_f32))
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

impl CombineCompareFloat32_2 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float32Constant(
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
pub struct CombineCompareFloat64_1_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareFloat64_1, *mut CompareWrapper, f64, f64) -> u32,
    pub Zero: unsafe fn(*const CombineCompareFloat64_1) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareFloat64_1) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareFloat64_1) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64_1 {
    pub base: CombineCompares_1_f64,
}

pub static CombineCompareFloat64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64_1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat64_1_vtable {
            EvalCompare: CombineCompareFloat64_1::EvalCompare,
            Zero: CombineCompareFloat64_1::Zero,
            One: CombineCompareFloat64_1::One,
            ThirtyTwo: CombineCompareFloat64_1::ThirtyTwo,
        },
    },));

impl CombineCompareFloat64_1 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_1,
        p6: array_TurboshaftComparison_2,
    ) -> Self {
        let mut this = Self { base: CombineCompares_1_f64::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat64_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64_2_vtable {
    pub EvalCompare: unsafe fn(*const CombineCompareFloat64_2, *mut CompareWrapper, f64, f64) -> u32,
    pub Zero: unsafe fn(*const CombineCompareFloat64_2) -> OpIndex,
    pub One: unsafe fn(*const CombineCompareFloat64_2) -> OpIndex,
    pub ThirtyTwo: unsafe fn(*const CombineCompareFloat64_2) -> OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineCompareFloat64_2 {
    pub base: CombineCompares_2_f64,
}

pub static CombineCompareFloat64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64_2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat64_2_vtable {
            EvalCompare: CombineCompareFloat64_2::EvalCompare,
            Zero: CombineCompareFloat64_2::Zero,
            One: CombineCompareFloat64_2::One,
            ThirtyTwo: CombineCompareFloat64_2::ThirtyTwo,
        },
    },));

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester_u32,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array_TurboshaftBinop_2,
        p6: array_TurboshaftComparison_3,
    ) -> Self {
        let mut this = Self { base: CombineCompares_2_f64::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = &raw const CombineCompareFloat64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CombineCompareFloat64_1 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        (*cmpw).Float64Compare(lhs, rhs) as u32
    }
}

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn EvalCompare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        (*cmpw).Float64Compare(lhs, rhs) as u32
    }
}

impl CombineCompareFloat64_1 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float64Constant(
            &raw mut (*CombineCompares_1_f64::m(this as *const CombineCompares_1_f64))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            0.0,
        )
        .base
    }
}

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn Zero(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float64Constant(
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
}

impl CombineCompareFloat64_1 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float64Constant(
            &raw mut (*CombineCompares_1_f64::m(this as *const CombineCompares_1_f64))
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            1.0,
        )
        .base
    }
}

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn One(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float64Constant(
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
}

impl CombineCompareFloat64_1 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float64Constant(
            &raw mut (*CombineCompares_1_f64::m(this as *const CombineCompares_1_f64))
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

impl CombineCompareFloat64_2 {
    #[inline]
    pub unsafe fn ThirtyTwo(this: *const Self) -> OpIndex {
        AssemblerOpInterface_2b4a::Float64Constant(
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
    cmp_opcodes: *const array_TurboshaftComparison_3,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_f32,
) {
    let shape: GraphShape = kBalanced;
    for cmp0 in rt::values(
        array_TurboshaftComparison_3::begin(cmp_opcodes).__i_,
        array_TurboshaftComparison_3::end(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            array_TurboshaftComparison_3::begin(cmp_opcodes).__i_,
            array_TurboshaftComparison_3::end(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_1 { __elems_: [logic] };
                        let compare_ops = array_TurboshaftComparison_2 { __elems_: [cmp0, cmp1] };
                        let mut gen_ = CombineCompareFloat32_1::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_1_f32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_f32_4 { __elems_: [a, b, b, a] };
                                let expected =
                                    CombineCompares_1_f32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual = CallHelper_u32::Call_f32_f32_f32_f32(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    cmp_opcodes: *const array_TurboshaftComparison_3,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_f64,
) {
    let shape: GraphShape = kBalanced;
    for cmp0 in rt::values(
        array_TurboshaftComparison_3::begin(cmp_opcodes).__i_,
        array_TurboshaftComparison_3::end(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            array_TurboshaftComparison_3::begin(cmp_opcodes).__i_,
            array_TurboshaftComparison_3::end(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_1 { __elems_: [logic] };
                        let compare_ops = array_TurboshaftComparison_2 { __elems_: [cmp0, cmp1] };
                        let mut gen_ = CombineCompareFloat64_1::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_1_f64::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_f64_4 { __elems_: [a, b, b, a] };
                                let expected =
                                    CombineCompares_1_f64::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual = CallHelper_u32::Call_f64_f64_f64_f64(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    cmp_opcodes: *const array_TurboshaftComparison_6,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_u32,
) {
    let shape: GraphShape = kBalanced;
    for cmp0 in rt::values(
        array_TurboshaftComparison_6::begin(cmp_opcodes).__i_,
        array_TurboshaftComparison_6::end(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            array_TurboshaftComparison_6::begin(cmp_opcodes).__i_,
            array_TurboshaftComparison_6::end(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_1 { __elems_: [logic] };
                        let compare_ops = array_TurboshaftComparison_2 { __elems_: [cmp0, cmp1] };
                        let mut gen_ = CombineCompareWord32_1::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_1_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_u32_4 { __elems_: [a, b, b, a] };
                                let expected =
                                    CombineCompares_1_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    cmp_opcodes: *const array_TurboshaftComparison_5,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_usize,
) {
    let shape: GraphShape = kBalanced;
    for cmp0 in rt::values(
        array_TurboshaftComparison_5::begin(cmp_opcodes).__i_,
        array_TurboshaftComparison_5::end(cmp_opcodes).__i_,
    ) {
        for cmp1 in rt::values(
            array_TurboshaftComparison_5::begin(cmp_opcodes).__i_,
            array_TurboshaftComparison_5::end(cmp_opcodes).__i_,
        ) {
            for logic in rt::values_in(kLogicOpcodes.p()) {
                for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                    for branch_pattern in rt::values_in(kBranchPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic1".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_1 { __elems_: [logic] };
                        let compare_ops = array_TurboshaftComparison_2 { __elems_: [cmp0, cmp1] };
                        let mut gen_ = CombineCompareWord64_1::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_1_usize::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_usize_4 { __elems_: [a, b, b, a] };
                                let expected =
                                    CombineCompares_1_usize::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual =
                                    CallHelper_u32::Call_usize_usize_usize_usize(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_015e);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    730,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                730,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                730,
            ),
            unique_ptr_015e::release({
                *t_4.p() = make_unique_6b57();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kFloat32CmpOpcodes.p(),
            Some(MachineType::Float32),
            float32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea93);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat32Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    735,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                735,
            ),
            unique_ptr_ea93::release({
                *t_4.p() = make_unique_3593();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat32Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7327);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    742,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                742,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                742,
            ),
            unique_ptr_7327::release({
                *t_4.p() = make_unique_f8b9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kFloat64CmpOpcodes.p(),
            Some(MachineType::Float64),
            float64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae02);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat64Logic1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    747,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                747,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                747,
            ),
            unique_ptr_ae02::release({
                *t_4.p() = make_unique_2768();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat64Logic1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

pub unsafe fn CombineCompareLogic2_CombineCompareFloat32_2_f32_3(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_3,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_f32,
) {
    let shape: GraphShape = kUnbalanced;
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_3::op_index(cmp_opcodes, 2);
    let cmp1 = *array_TurboshaftComparison_3::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_3::op_index(cmp_opcodes, 0);
    let compare_ops = array_TurboshaftComparison_3 { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let mut zone = rt::room!(Zone);
                Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(&raw mut zone);
                rt::large!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    &raw mut zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = array_TurboshaftBinop_2 { __elems_: [logic0, logic1] };
                let mut gen_ =
                    CombineCompareFloat32_2::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array_OpIndex_4 {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_f32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = array_f32_4 { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_2_f32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper_u32::Call_f32_f32_f32_f32(m as *mut CallHelper_u32, a, b, b, a);
                        let _cmp = CmpEQImpl_u32_u32(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareFloat64_2_f64_3(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_3,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_f64,
) {
    let shape: GraphShape = kUnbalanced;
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_3::op_index(cmp_opcodes, 2);
    let cmp1 = *array_TurboshaftComparison_3::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_3::op_index(cmp_opcodes, 0);
    let compare_ops = array_TurboshaftComparison_3 { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let mut zone = rt::room!(Zone);
                Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(&raw mut zone);
                rt::large!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    &raw mut zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = array_TurboshaftBinop_2 { __elems_: [logic0, logic1] };
                let mut gen_ =
                    CombineCompareFloat64_2::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array_OpIndex_4 {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_f64::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = array_f64_4 { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_2_f64::Expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper_u32::Call_f64_f64_f64_f64(m as *mut CallHelper_u32, a, b, b, a);
                        let _cmp = CmpEQImpl_u32_u32(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareWord32_2_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_6,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_u32,
) {
    let shape: GraphShape = kUnbalanced;
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 2);
    let cmp1 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 0);
    let compare_ops = array_TurboshaftComparison_3 { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let mut zone = rt::room!(Zone);
                Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(&raw mut zone);
                rt::large!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    &raw mut zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = array_TurboshaftBinop_2 { __elems_: [logic0, logic1] };
                let mut gen_ =
                    CombineCompareWord32_2::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array_OpIndex_4 {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = array_u32_4 { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_2_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                        let _cmp = CmpEQImpl_u32_u32(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }
}

pub unsafe fn CombineCompareLogic2_CombineCompareWord64_2_usize_5(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_5,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_usize,
) {
    let shape: GraphShape = kUnbalanced;
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 2);
    let cmp1 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 0);
    let compare_ops = array_TurboshaftComparison_3 { __elems_: [cmp0, cmp1, cmp2] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope = rt::scoped(HandleScope::new(isolate));
                let mut zone = rt::room!(Zone);
                Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic2".as_ptr());
                let _zone = rt::guard(&raw mut zone);
                rt::large!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    isolate,
                    &raw mut zone,
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                    rt::known(input_type)(),
                );
                let _m = rt::guard(m);
                let logic_ops = array_TurboshaftBinop_2 { __elems_: [logic0, logic1] };
                let mut gen_ =
                    CombineCompareWord64_2::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array_OpIndex_4 {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_2_usize::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                    for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                        let mut call_inputs = array_usize_4 { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_2_usize::Expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper_u32::Call_usize_usize_usize_usize(m as *mut CallHelper_u32, a, b, b, a);
                        let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df03);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    798,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                798,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                798,
            ),
            unique_ptr_df03::release({
                *t_4.p() = __Cr_make_unique_73ae_712_3df3ed9ec3e873ae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kFloat32CmpOpcodes.p(),
            Some(MachineType::Float32),
            float32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a55d);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat32Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    803,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                803,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                803,
            ),
            unique_ptr_a55d::release({
                *t_4.p() = __Cr_make_unique_cd4a_712_9cd4a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat32Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e071);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    810,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                810,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                810,
            ),
            unique_ptr_e071::release({
                *t_4.p() = make_unique_abc7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kFloat64CmpOpcodes.p(),
            Some(MachineType::Float64),
            float64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1866);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloat64Logic2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    815,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                815,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                815,
            ),
            unique_ptr_1866::release({
                *t_4.p() = make_unique_5e31();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloat64Logic2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

pub unsafe fn CombineCompareLogic3Zero_CombineCompareWord32_3_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_6,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_u32,
) {
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 0);
    let cmp1 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 2);
    let cmp3 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 3);
    let compare_ops = array_TurboshaftComparison_4 { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_3 { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                CombineCompareWord32_3::Zero(&raw const gen_),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_u32_4 { __elems_: [a, b, 0, a] };
                                let expected =
                                    CombineCompares_3_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    cmp_opcodes: *const array_TurboshaftComparison_5,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_usize,
) {
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 0);
    let cmp1 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 2);
    let cmp3 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 3);
    let compare_ops = array_TurboshaftComparison_4 { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_3 { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                CombineCompareWord64_3::Zero(&raw const gen_),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_usize::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_usize_4 { __elems_: [a, b, 0, a] };
                                let expected =
                                    CombineCompares_3_usize::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual =
                                    CallHelper_u32::Call_usize_usize_usize_usize(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e34e);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_e34e::release({
                *t_4.p() = make_unique_2b6b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_243c);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic3Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    875,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                875,
            ),
            unique_ptr_243c::release({
                *t_4.p() = make_unique_ca3b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

pub unsafe fn CombineCompareLogic3One_CombineCompareWord32_3_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_6,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_u32,
) {
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 4);
    let cmp1 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 2);
    let cmp3 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 0);
    let compare_ops = array_TurboshaftComparison_4 { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_3 { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                CombineCompareWord32_3::One(&raw const gen_),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_u32_4 { __elems_: [1, b, b, a] };
                                let expected =
                                    CombineCompares_3_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    cmp_opcodes: *const array_TurboshaftComparison_5,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_usize,
) {
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 4);
    let cmp1 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 1);
    let cmp2 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 2);
    let cmp3 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 0);
    let compare_ops = array_TurboshaftComparison_4 { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr());
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_3 { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                CombineCompareWord64_3::One(&raw const gen_),
                                RawMachineAssemblerTester_u32::Parameter(m, 1),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_usize::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_usize_4 { __elems_: [1, b, b, a] };
                                let expected =
                                    CombineCompares_3_usize::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual =
                                    CallHelper_u32::Call_usize_usize_usize_usize(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2dfb_a2dfb);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    928,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                928,
            ),
            __Cr_unique_ptr_2dfb_a2dfb::release({
                *t_4.p() = make_unique_7160();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca14);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic3One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    933,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                933,
            ),
            unique_ptr_ca14::release({
                *t_4.p() = make_unique_d77e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

pub unsafe fn CombineCompareLogic3ThirtyTwo_CombineCompareWord32_3_u32_6(
    isolate: *mut Isolate,
    cmp_opcodes: *const array_TurboshaftComparison_6,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_u32,
) {
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 0);
    let cmp1 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 3);
    let cmp2 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 2);
    let cmp3 = *array_TurboshaftComparison_6::op_index(cmp_opcodes, 4);
    let compare_ops = array_TurboshaftComparison_4 { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(
                            &raw mut zone,
                            Isolate::allocator(isolate),
                            c"CombineCompareLogic3ThirtyTwo".as_ptr(),
                        );
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_3 { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                CombineCompareWord32_3::ThirtyTwo(&raw const gen_),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_u32_4 { __elems_: [a, 32, b, a] };
                                let expected =
                                    CombineCompares_3_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    cmp_opcodes: *const array_TurboshaftComparison_5,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const Vector_const_usize,
) {
    let branch_pattern: BranchPattern = kNone;
    let cmp0 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 0);
    let cmp1 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 3);
    let cmp2 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 2);
    let cmp3 = *array_TurboshaftComparison_5::op_index(cmp_opcodes, 4);
    let compare_ops = array_TurboshaftComparison_4 { __elems_: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(kLogicOpcodes.p()) {
        for logic1 in rt::values_in(kLogicOpcodes.p()) {
            for logic2 in rt::values_in(kLogicOpcodes.p()) {
                for shape in rt::values_in(kGraphShapes.p()) {
                    for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        let mut zone = rt::room!(Zone);
                        Zone::ctor(
                            &raw mut zone,
                            Isolate::allocator(isolate),
                            c"CombineCompareLogic3ThirtyTwo".as_ptr(),
                        );
                        let _zone = rt::guard(&raw mut zone);
                        rt::large!(m, RawMachineAssemblerTester_u32);
                        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                            m,
                            isolate,
                            &raw mut zone,
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                            rt::known(input_type)(),
                        );
                        let _m = rt::guard(m);
                        let logic_ops = array_TurboshaftBinop_3 { __elems_: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64_3::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array_OpIndex_4 {
                            __elems_: [
                                RawMachineAssemblerTester_u32::Parameter(m, 0),
                                CombineCompareWord64_3::ThirtyTwo(&raw const gen_),
                                RawMachineAssemblerTester_u32::Parameter(m, 2),
                                RawMachineAssemblerTester_u32::Parameter(m, 3),
                            ],
                        };
                        CombineCompares_3_usize::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array_usize_4 { __elems_: [a, 32, b, a] };
                                let expected =
                                    CombineCompares_3_usize::Expected(&raw mut gen_.base, &raw mut call_inputs);
                                let actual =
                                    CallHelper_u32::Call_usize_usize_usize_usize(m as *mut CallHelper_u32, a, b, b, a);
                                let _cmp = CmpEQImpl_u32_u32(expected, actual);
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
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt32CmpOpcodes.p(),
            Some(MachineType::Uint32),
            uint32_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa5a);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord32Logic3ThirtyTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    986,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                986,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                986,
            ),
            unique_ptr_fa5a::release({
                *t_4.p() = make_unique_573b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord32Logic3ThirtyTwo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test {
    pub base: TestWithIsolateAndZone,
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
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            kInt64CmpOpcodes.p(),
            Some(MachineType::Uint64),
            uint64_test_vector.p(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7556);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareWord64Logic3ThirtyTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    992,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                992,
            ),
            unique_ptr_7556::release({
                *t_4.p() = make_unique_d5de();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareWord64Logic3ThirtyTwo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test {
    pub base: TestWithIsolateAndZone,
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
        let shape: GraphShape = kUnbalanced;
        let branch_pattern: BranchPattern = kNone;
        let logic_ops = array_TurboshaftBinop_4 {
            __elems_: [
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
            ],
        };
        let compare_ops = array_TurboshaftComparison_5 {
            __elems_: [
                turboshaft_comparison::kWord32Equal,
                turboshaft_comparison::kInt32LessThan,
                turboshaft_comparison::kInt32LessThanOrEqual,
                turboshaft_comparison::kUint32LessThan,
                turboshaft_comparison::kUint32LessThanOrEqual,
            ],
        };
        for invert_pattern in rt::values_in(kInvertPatterns.p()) {
            let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
            let mut zone = rt::room!(Zone);
            Zone::ctor(
                &raw mut zone,
                Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                c"TestBody".as_ptr(),
            );
            let _zone = rt::guard(&raw mut zone);
            rt::large!(m, RawMachineAssemblerTester_u32);
            RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                &raw mut zone,
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
                MachineType::Uint32(),
            );
            let _m = rt::guard(m);
            let mut gen_ =
                CombineCompareWord32_4::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
            let mut inputs = array_OpIndex_4 {
                __elems_: [
                    RawMachineAssemblerTester_u32::Parameter(m, 0),
                    RawMachineAssemblerTester_u32::Parameter(m, 1),
                    RawMachineAssemblerTester_u32::Parameter(m, 2),
                    RawMachineAssemblerTester_u32::Parameter(m, 3),
                ],
            };
            CombineCompares_4_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
            let range_2 = ValueHelper::uint32_vector();
            for a in rt::values(range_2.begin(), range_2.end()) {
                let range_3 = ValueHelper::uint32_vector();
                for b in rt::values(range_3.begin(), range_3.end()) {
                    let mut call_inputs = array_u32_4 { __elems_: [a, b, b, a] };
                    let expected = CombineCompares_4_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                    let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                    let _cmp = CmpEQImpl_u32_u32(expected, actual);
                    rt::check!(_cmp, V8_Fatal, c"expected == actual");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0047_d0047);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1012,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1012,
            ),
            __Cr_unique_ptr_0047_d0047::release({
                *t_4.p() = make_unique_bce6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareMaxDepth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test {
    pub base: TestWithIsolateAndZone,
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
        let shape: GraphShape = kUnbalanced;
        let logic_ops = array_TurboshaftBinop_4 {
            __elems_: [
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
            ],
        };
        let compare_ops = array_TurboshaftComparison_5 {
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
                let _scope =
                    rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
                let mut zone = rt::room!(Zone);
                Zone::ctor(
                    &raw mut zone,
                    Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                    c"TestBody".as_ptr(),
                );
                let _zone = rt::guard(&raw mut zone);
                rt::large!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    &raw mut zone,
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                );
                let _m = rt::guard(m);
                let mut gen_ =
                    CombineCompareWord32_4::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array_OpIndex_4 {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_4_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                let range_3 = ValueHelper::uint32_vector();
                for a in rt::values(range_3.begin(), range_3.end()) {
                    let range_4 = ValueHelper::uint32_vector();
                    for b in rt::values(range_4.begin(), range_4.end()) {
                        let mut call_inputs = array_u32_4 { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_4_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                        let _cmp = CmpEQImpl_u32_u32(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b98);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareBranchesMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1050,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1050,
            ),
            unique_ptr_9b98::release({
                *t_4.p() = make_unique_755d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareBranchesMaxDepth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test {
    pub base: TestWithIsolateAndZone,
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
        let logic_ops = array_TurboshaftBinop_5 {
            __elems_: [
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
                turboshaft_binop::kWord32BitwiseOr,
                turboshaft_binop::kWord32BitwiseAnd,
            ],
        };
        let compare_ops = array_TurboshaftComparison_6 {
            __elems_: [
                turboshaft_comparison::kWord32Equal,
                turboshaft_comparison::kInt32LessThan,
                turboshaft_comparison::kInt32LessThanOrEqual,
                turboshaft_comparison::kUint32LessThan,
                turboshaft_comparison::kUint32LessThanOrEqual,
                turboshaft_comparison::kWord32Equal,
            ],
        };
        let branch_pattern: BranchPattern = kNone;
        for shape in rt::values_in(kGraphShapes.p()) {
            for invert_pattern in rt::values_in(kInvertPatterns.p()) {
                let _scope =
                    rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
                let mut zone = rt::room!(Zone);
                Zone::ctor(
                    &raw mut zone,
                    Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                    c"TestBody".as_ptr(),
                );
                let _zone = rt::guard(&raw mut zone);
                rt::large!(m, RawMachineAssemblerTester_u32);
                RawMachineAssemblerTester_u32::ctor_MachineType_8989(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    &raw mut zone,
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                    MachineType::Uint32(),
                );
                let _m = rt::guard(m);
                let mut gen_ =
                    CombineCompareWord32_5::new(m, shape, invert_pattern, branch_pattern, logic_ops, compare_ops);
                let mut inputs = array_OpIndex_4 {
                    __elems_: [
                        RawMachineAssemblerTester_u32::Parameter(m, 0),
                        RawMachineAssemblerTester_u32::Parameter(m, 1),
                        RawMachineAssemblerTester_u32::Parameter(m, 2),
                        RawMachineAssemblerTester_u32::Parameter(m, 3),
                    ],
                };
                CombineCompares_5_u32::BuildGraph(&raw mut gen_.base, &raw mut inputs);
                let range_3 = ValueHelper::uint32_vector();
                for a in rt::values(range_3.begin(), range_3.end()) {
                    let range_4 = ValueHelper::uint32_vector();
                    for b in rt::values(range_4.begin(), range_4.end()) {
                        let mut call_inputs = array_u32_4 { __elems_: [a, b, b, a] };
                        let expected = CombineCompares_5_u32::Expected(&raw mut gen_.base, &raw mut call_inputs);
                        let actual = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, b, a);
                        let _cmp = CmpEQImpl_u32_u32(expected, actual);
                        rt::check!(_cmp, V8_Fatal, c"expected == actual");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa86);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareMaxDepthPlusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1089,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1089,
            ),
            unique_ptr_fa86::release({
                *t_4.p() = make_unique_eca6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareMaxDepthPlusOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test {
    pub base: TestWithIsolateAndZone,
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
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            MachineType::Uint32(),
            MachineType::Uint32(),
            MachineType::Uint32(),
            MachineType::Uint32(),
        );
        let _m = rt::guard(m);
        let cmp1 = AssemblerOpInterface_2b4a::Int32LessThan(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 0)),
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 1)),
        );
        let cmp2 = AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 0)),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1024,
            )),
        );
        let cmp3 = AssemblerOpInterface_2b4a::Int32LessThan(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 2)),
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 3)),
        );
        let cmp4 = AssemblerOpInterface_2b4a::Int32LessThanOrEqual(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 2)),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::Word32Constant(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                4096,
            )),
        );
        let cmp5 = AssemblerOpInterface_2b4a::Uint32LessThan(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 0)),
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 3)),
        );
        let cmp6 = AssemblerOpInterface_2b4a::Uint32LessThanOrEqual(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 1)),
            ConstOrV_Word32_u32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 2)),
        );
        let logic1 = AssemblerOpInterface_2b4a::Word32BitwiseAnd(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(cmp1),
            ConstOrV_Word32_u32::new_Word32(cmp2),
        );
        let logic2 = AssemblerOpInterface_2b4a::Word32BitwiseOr(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(cmp3),
            ConstOrV_Word32_u32::new_Word32(cmp4),
        );
        let logic3 = AssemblerOpInterface_2b4a::Word32BitwiseAnd(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(cmp5),
            ConstOrV_Word32_u32::new_Word32(cmp6),
        );
        let cmp7 = AssemblerOpInterface_2b4a::Word32Equal(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(logic1),
            ConstOrV_Word32_u32::new_Word32(logic2),
        );
        AssemblerOpInterface_2b4a::Return(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(cmp7),
                ConstOrV_Word32_u32::new_Word32(logic3),
            )
            .base,
        );
        for a in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
            for b in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                for c in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                    for d in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                        let result = CallHelper_u32::Call_u32_u32_u32_u32(m as *mut CallHelper_u32, a, b, c, d);
                        let expected =
                            TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda::call(
                                &raw const run,
                                a,
                                b,
                                c,
                                d,
                            );
                        let _cmp = CmpEQImpl_u32_u32(result, expected);
                        rt::check!(_cmp, V8_Fatal, c"result == expected");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_044d);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareTwoLogicInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1132,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1132,
            ),
            unique_ptr_044d::release({
                *t_4.p() = make_unique_4e34();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TurboshaftCompareCombineTest_CombineCompareTwoLogicInputs_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32, c: u32, d: u32) -> u32 {
        let cmp1: bool = (a as i32) < b as i32;
        let cmp2: bool = a as i32 <= 1024;
        let cmp3: bool = (c as i32) < d as i32;
        let cmp4: bool = (c as i32) < 4096;
        let cmp5: bool = a < d;
        let cmp6: bool = b <= c;
        let logic1: bool = cmp1 && cmp2;
        let logic2: bool = cmp3 || cmp4;
        let logic3: bool = cmp5 && cmp6;
        let cmp7: bool = logic1 == logic2;
        (cmp7 || logic3) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test {
    pub base: TestWithIsolateAndZone,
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
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            c"TestBody".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        rt::large!(m, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType_8989(
            m,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            &raw mut zone,
            MachineType::Uint32(),
            MachineType::Uint32(),
            MachineType::Float32(),
            MachineType::Float64(),
        );
        let _m = rt::guard(m);
        let a = V_Word32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 0));
        let b = V_Word32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 1));
        let c = V_Float32::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 2));
        let d = V_Float64::new_OpIndex(RawMachineAssemblerTester_u32::Parameter(m, 3));
        let fcmp0 = AssemblerOpInterface_2b4a::Float32LessThanOrEqual(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::Float32Constant(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0.0f64 as f32,
            )),
            ConstOrV_Float32_f32::new_Float32(c),
        );
        let icmp0 = RawMachineAssemblerTester_u32::Int32GreaterThanOrEqual(m, b, a);
        let and0 = AssemblerOpInterface_2b4a::Word32BitwiseOr(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(fcmp0),
            ConstOrV_Word32_u32::new_Word32(icmp0),
        );
        let fcmp1 = AssemblerOpInterface_2b4a::Float32LessThan(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Float32_f32::new_Float32(c),
            ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::Float32Constant(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                -1.0f64 as f32,
            )),
        );
        let or0 = AssemblerOpInterface_2b4a::Word32BitwiseOr(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(and0),
            ConstOrV_Word32_u32::new_Word32(fcmp1),
        );
        let icmp1 = RawMachineAssemblerTester_u32::Uint32GreaterThan(m, b, a);
        let and1 = AssemblerOpInterface_2b4a::Word32BitwiseAnd(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(or0),
            ConstOrV_Word32_u32::new_Word32(icmp1),
        );
        let fcmp2 = AssemblerOpInterface_2b4a::Float64Equal(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::Float64Constant(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1.0,
            )),
            ConstOrV_Float64_f64::new_Float64(d),
        );
        AssemblerOpInterface_2b4a::Return(
            &raw mut (*m)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface_2b4a::Word32BitwiseOr(
                &raw mut (*m)
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(and1),
                ConstOrV_Word32_u32::new_Word32(fcmp2),
            )
            .base,
        );
        for a in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
            for b in rt::values((*uint32_test_vector.p()).begin(), (*uint32_test_vector.p()).end()) {
                for c in rt::values((*float32_test_vector.p()).begin(), (*float32_test_vector.p()).end()) {
                    for d in rt::values((*float64_test_vector.p()).begin(), (*float64_test_vector.p()).end()) {
                        let result = CallHelper_u32::Call_u32_u32_f32_f64(m as *mut CallHelper_u32, a, b, c, d);
                        let expected =
                            TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda::call(
                                &raw const run,
                                a,
                                b,
                                c,
                                d,
                            ) as u32;
                        let _cmp = CmpEQImpl_u32_u32(result, expected);
                        rt::check!(_cmp, V8_Fatal, c"result == expected");
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_test_info_() {
    *TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b35);
        string::ctor_0(t_1.p(), c"TurboshaftCompareCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineCompareFloatAndIntMaxDepth".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1191,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1191,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-compare-combine-unittest.cc".as_ptr(),
                1191,
            ),
            unique_ptr_9b35::release({
                *t_4.p() = __Cr_make_unique_c4b9_712_ec4b9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl TurboshaftCompareCombineTest_CombineCompareFloatAndIntMaxDepth_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32, c: f32, d: f64) -> bool {
        let fcmp0: bool = 0.0 <= c;
        let icmp0: bool = b as i32 >= a as i32;
        let and0: bool = fcmp0 || icmp0;
        let fcmp1: bool = c < -1.0;
        let or0: bool = and0 || fcmp1;
        let icmp1: bool = b > a;
        let and1: bool = or0 && icmp1;
        let fcmp2: bool = 1.0 == d;
        and1 || fcmp2
    }
}
