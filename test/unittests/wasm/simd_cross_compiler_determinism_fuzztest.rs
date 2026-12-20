// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::array::array_i32_4;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::vector::Vector_const_i32;
use crate::src::codegen::cpu_features::{AVX, CpuFeatures, FMA3};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::initializer_list::{initializer_list_const_u8, initializer_list_i32};
use crate::src::copies::lib::tuple::{__tuple_leaf_2_i32_0, __tuple_leaf_3_bool_0, __tuple_leaf_5_i32_0};
use crate::src::wasm::value_type::{ValueTypeBase, kWasmI32, kWasmS128, kWasmS128_};
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kExprBlock, kExprBr, kExprBrIf, kExprDrop, kExprEnd, kExprF32x4Abs, kExprF32x4Add,
    kExprF32x4Ceil, kExprF32x4DemoteF64x2Zero, kExprF32x4Eq, kExprF32x4Floor, kExprF32x4Ge, kExprF32x4Gt, kExprF32x4Le,
    kExprF32x4Lt, kExprF32x4Max, kExprF32x4Min, kExprF32x4Mul, kExprF32x4Ne, kExprF32x4NearestInt, kExprF32x4Neg,
    kExprF32x4Pmax, kExprF32x4Pmin, kExprF32x4Qfma, kExprF32x4Qfms, kExprF32x4SConvertI32x4, kExprF32x4Sqrt,
    kExprF32x4Sub, kExprF32x4Trunc, kExprF32x4UConvertI32x4, kExprF64x2Abs, kExprF64x2Add, kExprF64x2Ceil,
    kExprF64x2ConvertLowI32x4S, kExprF64x2ConvertLowI32x4U, kExprF64x2Eq, kExprF64x2Floor, kExprF64x2Ge, kExprF64x2Gt,
    kExprF64x2Le, kExprF64x2Lt, kExprF64x2Max, kExprF64x2Min, kExprF64x2Mul, kExprF64x2Ne, kExprF64x2NearestInt,
    kExprF64x2Neg, kExprF64x2Pmax, kExprF64x2Pmin, kExprF64x2PromoteLowF32x4, kExprF64x2Qfma, kExprF64x2Qfms,
    kExprF64x2Sqrt, kExprF64x2Sub, kExprF64x2Trunc, kExprI16x8Abs, kExprI16x8Add, kExprI16x8AddSatS, kExprI16x8AddSatU,
    kExprI16x8Eq, kExprI16x8ExtAddPairwiseI8x16S, kExprI16x8ExtAddPairwiseI8x16U, kExprI16x8ExtMulHighI8x16S,
    kExprI16x8ExtMulHighI8x16U, kExprI16x8ExtMulLowI8x16S, kExprI16x8ExtMulLowI8x16U, kExprI16x8GeS, kExprI16x8GeU,
    kExprI16x8GtS, kExprI16x8GtU, kExprI16x8LeS, kExprI16x8LeU, kExprI16x8LtS, kExprI16x8LtU, kExprI16x8MaxS,
    kExprI16x8MaxU, kExprI16x8MinS, kExprI16x8MinU, kExprI16x8Mul, kExprI16x8Ne, kExprI16x8Neg, kExprI16x8Q15MulRSatS,
    kExprI16x8RelaxedLaneSelect, kExprI16x8RoundingAverageU, kExprI16x8SConvertI32x4, kExprI16x8SConvertI8x16High,
    kExprI16x8SConvertI8x16Low, kExprI16x8Shl, kExprI16x8ShrS, kExprI16x8ShrU, kExprI16x8Sub, kExprI16x8SubSatS,
    kExprI16x8SubSatU, kExprI16x8UConvertI32x4, kExprI16x8UConvertI8x16High, kExprI16x8UConvertI8x16Low, kExprI32Add,
    kExprI32Const, kExprI32Eq, kExprI32StoreMem, kExprI32Sub, kExprI32x4Abs, kExprI32x4Add, kExprI32x4DotI16x8S,
    kExprI32x4DotI8x16I7x16AddS, kExprI32x4Eq, kExprI32x4ExtAddPairwiseI16x8S, kExprI32x4ExtAddPairwiseI16x8U,
    kExprI32x4ExtMulHighI16x8S, kExprI32x4ExtMulHighI16x8U, kExprI32x4ExtMulLowI16x8S, kExprI32x4ExtMulLowI16x8U,
    kExprI32x4ExtractLane, kExprI32x4GeS, kExprI32x4GeU, kExprI32x4GtS, kExprI32x4GtU, kExprI32x4LeS, kExprI32x4LeU,
    kExprI32x4LtS, kExprI32x4LtU, kExprI32x4MaxS, kExprI32x4MaxU, kExprI32x4MinS, kExprI32x4MinU, kExprI32x4Mul,
    kExprI32x4Ne, kExprI32x4Neg, kExprI32x4RelaxedLaneSelect, kExprI32x4SConvertF32x4, kExprI32x4SConvertI16x8High,
    kExprI32x4SConvertI16x8Low, kExprI32x4Shl, kExprI32x4ShrS, kExprI32x4ShrU, kExprI32x4Splat, kExprI32x4Sub,
    kExprI32x4TruncSatF64x2SZero, kExprI32x4TruncSatF64x2UZero, kExprI32x4UConvertF32x4, kExprI32x4UConvertI16x8High,
    kExprI32x4UConvertI16x8Low, kExprI64x2Abs, kExprI64x2Add, kExprI64x2Eq, kExprI64x2ExtMulHighI32x4S,
    kExprI64x2ExtMulHighI32x4U, kExprI64x2ExtMulLowI32x4S, kExprI64x2ExtMulLowI32x4U, kExprI64x2GeS, kExprI64x2GtS,
    kExprI64x2LeS, kExprI64x2LtS, kExprI64x2Mul, kExprI64x2Ne, kExprI64x2Neg, kExprI64x2RelaxedLaneSelect,
    kExprI64x2SConvertI32x4High, kExprI64x2SConvertI32x4Low, kExprI64x2Shl, kExprI64x2ShrS, kExprI64x2ShrU,
    kExprI64x2Sub, kExprI64x2UConvertI32x4High, kExprI64x2UConvertI32x4Low, kExprI8x16Abs, kExprI8x16Add,
    kExprI8x16AddSatS, kExprI8x16AddSatU, kExprI8x16Eq, kExprI8x16GeS, kExprI8x16GeU, kExprI8x16GtS, kExprI8x16GtU,
    kExprI8x16LeS, kExprI8x16LeU, kExprI8x16LtS, kExprI8x16LtU, kExprI8x16MaxS, kExprI8x16MaxU, kExprI8x16MinS,
    kExprI8x16MinU, kExprI8x16Ne, kExprI8x16Neg, kExprI8x16Popcnt, kExprI8x16RelaxedLaneSelect,
    kExprI8x16RoundingAverageU, kExprI8x16SConvertI16x8, kExprI8x16Shl, kExprI8x16ShrS, kExprI8x16ShrU,
    kExprI8x16Shuffle, kExprI8x16Sub, kExprI8x16SubSatS, kExprI8x16SubSatU, kExprI8x16UConvertI16x8, kExprLocalGet,
    kExprLocalSet, kExprLocalTee, kExprLoop, kExprReturn, kExprS128And, kExprS128AndNot, kExprS128Const,
    kExprS128LoadMem, kExprS128Not, kExprS128Or, kExprS128Select, kExprS128StoreMem, kExprS128Xor, kExprUnreachable,
    kSimdPrefix,
};
use crate::test_::common::wasm::wasm_macro_gen::ExtractPrefixedOpcodeBytes;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::lib::__algorithm::all_of::{
    all_of_const_Simd128_ptr_Lambda, all_of_const_i32_ptr_Lambda,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_tuple_array_i32_4;
use crate::test_::unittests::copies::lib::__vector::vector::vector_FuzzBinopOp;
use crate::test_::unittests::copies::lib::array::{
    array_Simd128_2, array_Simd128_3, array_Simd128_4, array_WasmOpcode_1, array_WasmOpcode_10, array_WasmOpcode_11,
    array_WasmOpcode_117, array_WasmOpcode_12, array_WasmOpcode_2, array_WasmOpcode_3, array_WasmOpcode_4,
    array_WasmOpcode_50, array_WasmOpcode_8, array_u8_19, array_u8_7, to_array_u8_19, to_array_u8_7,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_262148_1a65, FormatSpecTemplate_262148_262148_2858, FormatSpecTemplate_262148_524288,
    FormatSpecTemplate_262148_524288_524288_524288, FormatSpecTemplate_524288_524288_524288_524288,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StrFormat_Simd128_Simd128_Simd128_Simd128, StrFormat_const_i8_ptr_54f0, StrFormat_const_i8_ptr_96bf,
    StrFormat_const_i8_ptr_Simd128, StrFormat_const_i8_ptr_c4fc,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::{Span_29dd, Span_ece5};
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_3816, __tuple_impl_7488, __tuple_leaf_0_WasmOpcode_0, __tuple_leaf_1_WasmOpcode_0,
    __tuple_leaf_1_array_Simd128_3_0, __tuple_leaf_2_WasmOpcode_0, __tuple_leaf_3_WasmOpcode_0,
    __tuple_leaf_4_array_Simd128_2_0, __tuple_leaf_6_u8_0, __tuple_leaf_7_i32_0, __tuple_leaf_8_bool_0,
    tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_array_i32_4,
};
use crate::test_::unittests::copies::src::base::small_vector::{
    SmallVector_u8_220, SmallVector_u8_232, SmallVector_u8_255, SmallVector_u8_402, SmallVector_u8_652,
};
use crate::test_::unittests::copies::src::base::vector::{
    VectorOf_SmallVector_u8_220_ref, VectorOf_SmallVector_u8_232_ref, VectorOf_SmallVector_u8_255_ref,
    VectorOf_SmallVector_u8_402_ref, VectorOf_SmallVector_u8_652_ref, VectorOf_i32_array_ref, Vector_const_Simd128,
    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_30854,
    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_d838a,
    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_dce2a,
};
use crate::test_::unittests::copies::src::utils::ostreams::{
    PrintCollection_Vector_Simd128, PrintCollection_Vector_i32, PrintIteratorRange_Simd128_ptr,
    PrintIteratorRange_i32_ptr,
};
use crate::test_::unittests::copies::test_::common::wasm::wasm_run_utils::CommonWasmRunner_void;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_bool, Arbitrary_i32, ArrayOf_16_InRangeImpl_u8, ArrayOf_2_Domain_Simd128, ArrayOf_3_Domain_Simd128,
    ArrayOf_4_ArbitraryImpl_i32, ArrayOf_4_Domain_Simd128, ConstructorOf_FuzzBinopOp_6c6f, ElementOf_WasmOpcode_1,
    ElementOf_WasmOpcode_10, ElementOf_WasmOpcode_11, ElementOf_WasmOpcode_117, ElementOf_WasmOpcode_12,
    ElementOf_WasmOpcode_2, ElementOf_WasmOpcode_3, ElementOf_WasmOpcode_4, ElementOf_WasmOpcode_50,
    ElementOf_WasmOpcode_8, ElementOf_i32, Filter_94d8, InRange_i32, InRange_u8, Just_FuzzExtMulPairwiseTree,
    Map_Lambda_67b1, Map_Lambda_InRangeImpl_i32, OneOf_a98b, OneOf_c717, ReversibleMap_Lambda_Lambda_c53e,
    VectorOf_Domain_FuzzBinopOp,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_14c1, GoogleTestFixtureAdapter_14c1_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_i32_4_0_8b08, AggregateOfImpl_array_u8_16_0_89f1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_bool, ArbitraryImpl_i32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_d0f4, SequenceContainerOfImpl_a678,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_FuzzBinopOp, Domain_FuzzExtMulPairwiseTree, Domain_Simd128,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_37e8, DomainBase_4325, DomainBase_8d27,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_FuzzExtMulPairwiseTree, ElementOfImpl_WasmOpcode, ElementOfImpl_i32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl_vector_FuzzBinopOp;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{InRangeImpl_i32, InRangeImpl_u8};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_8872, MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_e246, ReversibleMapImpl_Lambda_Lambda_6b8c,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{OneOfImpl_2538, OneOfImpl_9f26};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture_41bd, GetRegistrationWithFixture_6cbb, GetRegistrationWithFixture_bd8c,
    GetRegistrationWithFixture_d680, GetRegistrationWithFixture_eed8, Registration_14c9, Registration_230c,
    Registration_2465, Registration_2ba0, Registration_3564, Registration_45ce, Registration_7916, Registration_8f4b,
    Registration_b262, Registration_c06f, Registration_c0f4, Registration_e44f,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzBinopOp {
    pub local_lhs: u8,
    pub local_rhs: u8,
    pub use_positive_opcode: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzExtMulPairwiseOp {
    pub extmul_opcode: WasmOpcode,
    pub pairwise_opcode: WasmOpcode,
    pub local_lhs: u8,
    pub local_rhs: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzExtMulPairwiseTree {
    pub left_branch: FuzzExtMulPairwiseOp,
    pub right_branch: FuzzExtMulPairwiseOp,
    pub final_binop_opcode: WasmOpcode,
    pub final_rhs_local: u8,
    // Add a side user of the root add by feeding it into another SIMD binop.
    pub use_root_add_again: bool,
    pub root_add_reuse_binop_opcode: WasmOpcode,
    pub suppress_final_binop: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AVXSupport {
    pub previous_avx_: bool,
    pub previous_fma3_: bool,
}

impl rt::Destroy for AVXSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut AVXSupport) { AVXSupport::dtor(this) }
}

impl AVXSupport {
    #[inline]
    pub unsafe fn new(allow: bool) -> Self {
        let this =
            Self { previous_avx_: CpuFeatures::IsSupported(AVX), previous_fma3_: CpuFeatures::IsSupported(FMA3) };
        if !allow {
            CpuFeatures::SetUnsupported(AVX);
            CpuFeatures::SetUnsupported(FMA3);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).previous_avx_ {
            CpuFeatures::SetSupported(AVX);
        }
        if (*this).previous_fma3_ {
            CpuFeatures::SetSupported(FMA3);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest {
    pub base_TestWithNativeContext: TestWithNativeContext,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_vtable {
    pub destroy: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub delete: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub SetUp: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub TearDown: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub TestBody: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub Setup: unsafe fn(*mut SimdCrossCompilerDeterminismTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimdCrossCompilerDeterminismTest_VTABLE: rt::Const<(
    rt::VTableOf<SimdCrossCompilerDeterminismTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimdCrossCompilerDeterminismTest_vtable {
            destroy: SimdCrossCompilerDeterminismTest::dtor,
            delete: |p0| unsafe {
                SimdCrossCompilerDeterminismTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { GoogleTestFixtureAdapter_14c1::SetUp(p0 as *mut GoogleTestFixtureAdapter_14c1) },
            TearDown: |p0| unsafe { GoogleTestFixtureAdapter_14c1::TearDown(p0 as *mut GoogleTestFixtureAdapter_14c1) },
            TestBody: |p0| unsafe { GoogleTestFixtureAdapter_14c1::TestBody(p0 as *mut GoogleTestFixtureAdapter_14c1) },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                SimdCrossCompilerDeterminismTest::dtor((p0 as *mut u8).sub(88) as *mut SimdCrossCompilerDeterminismTest)
            },
            delete: |p0| unsafe {
                SimdCrossCompilerDeterminismTest::dtor((p0 as *mut u8).sub(88) as *mut SimdCrossCompilerDeterminismTest);
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::SetUp((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::TearDown((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
        },
    },
));

static SimdCrossCompilerDeterminismTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_14c1_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_14c1_vtable {
            destroy: GoogleTestFixtureAdapter_14c1::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_14c1::SetUp,
            TearDown: GoogleTestFixtureAdapter_14c1::TearDown,
            TestBody: GoogleTestFixtureAdapter_14c1::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1);
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::SetUp((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::TearDown((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
        },
    },
));
pub static SimdCrossCompilerDeterminismTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const SimdCrossCompilerDeterminismTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const SimdCrossCompilerDeterminismTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const SimdCrossCompilerDeterminismTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const SimdCrossCompilerDeterminismTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, SimdCrossCompilerDeterminismTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor((this as *mut u8).add(88) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_14c1::dtor_base(this as *mut GoogleTestFixtureAdapter_14c1, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(88) as *mut PerFuzzTestFixture) = PerFuzzTestFixture::new();
        Self::ctor_base(this, SimdCrossCompilerDeterminismTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_14c1::ctor_base(this as *mut GoogleTestFixtureAdapter_14c1, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    pub const kMaxPreconsumedLiftoffRegs: i32 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1 {
    pub _empty: u8,
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_1_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_0_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(2) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((2 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(2) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((2 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_3(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(2) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((2 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_3(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(3) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((3 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_0_0 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }

    #[inline]
    pub unsafe fn GetInput_3(memory: *mut Simd128, value: Simd128) -> array_u8_19 {
        to_array_u8_19(&mut [
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *Simd128::bytes(&raw const value).add(0),
            *Simd128::bytes(&raw const value).add(1),
            *Simd128::bytes(&raw const value).add(2),
            *Simd128::bytes(&raw const value).add(3),
            *Simd128::bytes(&raw const value).add(4),
            *Simd128::bytes(&raw const value).add(5),
            *Simd128::bytes(&raw const value).add(6),
            *Simd128::bytes(&raw const value).add(7),
            *Simd128::bytes(&raw const value).add(8),
            *Simd128::bytes(&raw const value).add(9),
            *Simd128::bytes(&raw const value).add(10),
            *Simd128::bytes(&raw const value).add(11),
            *Simd128::bytes(&raw const value).add(12),
            *Simd128::bytes(&raw const value).add(13),
            *Simd128::bytes(&raw const value).add(14),
            *Simd128::bytes(&raw const value).add(15),
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(2) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((2 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_3(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(3) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((3 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1 {
    #[inline]
    pub unsafe fn GetInput_0(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(0) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((0 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_1(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(1) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((1 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_2(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(2) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((2 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }

    #[inline]
    pub unsafe fn GetInput_3(memory: *mut Simd128, value: Simd128) -> array_u8_7 {
        // Write the value to memory and emit code to load it from there.
        *memory.add(3) = value;
        to_array_u8_7(&mut [
            kExprI32Const as u8,
            ((3 * size_of::<Simd128>()) as i32 & ((1 << 7) - 1)) as u8,
            kSimdPrefix as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
            ((ExtractPrefixedOpcodeBytes(kExprS128LoadMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn GetHalvingAddResult_InputLocationsImpl_2_0_0(
        this: *mut Self,
        tier: TestExecutionTier,
        add_opcode: WasmOpcode,
        mut shift_opcode: WasmOpcode,
        mut bitwise_opcode: WasmOpcode,
        mut shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array_Simd128_2,
        mut shift: i32,
        mut operand_choices: u8,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            2,
            address_type::kI32,
        );
        let mut lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let mut rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        rt::large!(bytecode, SmallVector_u8_232);
        SmallVector_u8_232::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_232::insert(
                bytecode,
                SmallVector_u8_232::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_232::insert_array_u8_19(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_0::GetInput_0(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, lhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert_array_u8_19(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_0::GetInput_1(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, rhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Construct a variant of (a & b) + ((a ^ b) >> shift).
        // Bits 0-1 select lhs (0) or rhs (1) for the bitwise and's operands.
        // Bits 2-3 do the same for the shifted bitwise xor's operands.
        // Bit 4 swaps the operands of the add/sub operation.
        let emit_bitwise = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_156 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            bitwise_opcode: &raw mut bitwise_opcode,
        };
        let emit_shift = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_162 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            shifted_bitwise_opcode: &raw mut shifted_bitwise_opcode,
            shift: &raw mut shift,
            shift_opcode: &raw mut shift_opcode,
        };
        if (operand_choices & 16) != 0 {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_162::call(
                &raw const emit_shift,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_156::call(
                &raw const emit_bitwise,
            );
        } else {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_156::call(
                &raw const emit_bitwise,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_162::call(
                &raw const emit_shift,
            );
        }
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        SmallVector_u8_232::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_232_ref(bytecode).to_Vector_const_u8_u8(),
        );
        CommonWasmRunner_void::Call(runner);
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetHalvingAddResult_InputLocationsImpl_2_0_1(
        this: *mut Self,
        tier: TestExecutionTier,
        add_opcode: WasmOpcode,
        mut shift_opcode: WasmOpcode,
        mut bitwise_opcode: WasmOpcode,
        mut shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array_Simd128_2,
        mut shift: i32,
        mut operand_choices: u8,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            2,
            address_type::kI32,
        );
        let mut lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let mut rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        rt::large!(bytecode, SmallVector_u8_232);
        SmallVector_u8_232::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_232::insert(
                bytecode,
                SmallVector_u8_232::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_232::insert_array_u8_19(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_1::GetInput_0(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, lhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert_array_u8_7(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_0_1::GetInput_1(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, rhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Construct a variant of (a & b) + ((a ^ b) >> shift).
        // Bits 0-1 select lhs (0) or rhs (1) for the bitwise and's operands.
        // Bits 2-3 do the same for the shifted bitwise xor's operands.
        // Bit 4 swaps the operands of the add/sub operation.
        let emit_bitwise = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_156 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            bitwise_opcode: &raw mut bitwise_opcode,
        };
        let emit_shift = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_162 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            shifted_bitwise_opcode: &raw mut shifted_bitwise_opcode,
            shift: &raw mut shift,
            shift_opcode: &raw mut shift_opcode,
        };
        if (operand_choices & 16) != 0 {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_162::call(
                &raw const emit_shift,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_156::call(
                &raw const emit_bitwise,
            );
        } else {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_156::call(
                &raw const emit_bitwise,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_162::call(
                &raw const emit_shift,
            );
        }
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        SmallVector_u8_232::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_232_ref(bytecode).to_Vector_const_u8_u8(),
        );
        CommonWasmRunner_void::Call(runner);
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetHalvingAddResult_InputLocationsImpl_2_1_0(
        this: *mut Self,
        tier: TestExecutionTier,
        add_opcode: WasmOpcode,
        mut shift_opcode: WasmOpcode,
        mut bitwise_opcode: WasmOpcode,
        mut shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array_Simd128_2,
        mut shift: i32,
        mut operand_choices: u8,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            2,
            address_type::kI32,
        );
        let mut lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let mut rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        rt::large!(bytecode, SmallVector_u8_232);
        SmallVector_u8_232::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_232::insert(
                bytecode,
                SmallVector_u8_232::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_232::insert_array_u8_7(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_0::GetInput_0(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, lhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert_array_u8_19(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_0::GetInput_1(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, rhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Construct a variant of (a & b) + ((a ^ b) >> shift).
        // Bits 0-1 select lhs (0) or rhs (1) for the bitwise and's operands.
        // Bits 2-3 do the same for the shifted bitwise xor's operands.
        // Bit 4 swaps the operands of the add/sub operation.
        let emit_bitwise = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_156 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            bitwise_opcode: &raw mut bitwise_opcode,
        };
        let emit_shift = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_162 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            shifted_bitwise_opcode: &raw mut shifted_bitwise_opcode,
            shift: &raw mut shift,
            shift_opcode: &raw mut shift_opcode,
        };
        if (operand_choices & 16) != 0 {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_162::call(
                &raw const emit_shift,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_156::call(
                &raw const emit_bitwise,
            );
        } else {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_156::call(
                &raw const emit_bitwise,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_162::call(
                &raw const emit_shift,
            );
        }
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        SmallVector_u8_232::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_232_ref(bytecode).to_Vector_const_u8_u8(),
        );
        CommonWasmRunner_void::Call(runner);
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetHalvingAddResult_InputLocationsImpl_2_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        add_opcode: WasmOpcode,
        mut shift_opcode: WasmOpcode,
        mut bitwise_opcode: WasmOpcode,
        mut shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array_Simd128_2,
        mut shift: i32,
        mut operand_choices: u8,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            2,
            address_type::kI32,
        );
        let mut lhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        let mut rhs = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmS128.to_ValueType());
        rt::large!(bytecode, SmallVector_u8_232);
        SmallVector_u8_232::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_232::insert(
                bytecode,
                SmallVector_u8_232::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_232::insert_array_u8_7(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_1::GetInput_0(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, lhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert_array_u8_7(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_2_1_1::GetInput_1(
                memory,
                *array_Simd128_2::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, rhs] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Construct a variant of (a & b) + ((a ^ b) >> shift).
        // Bits 0-1 select lhs (0) or rhs (1) for the bitwise and's operands.
        // Bits 2-3 do the same for the shifted bitwise xor's operands.
        // Bit 4 swaps the operands of the add/sub operation.
        let emit_bitwise = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_156 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            bitwise_opcode: &raw mut bitwise_opcode,
        };
        let emit_shift = SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_162 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            shifted_bitwise_opcode: &raw mut shifted_bitwise_opcode,
            shift: &raw mut shift,
            shift_opcode: &raw mut shift_opcode,
        };
        if (operand_choices & 16) != 0 {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_162::call(
                &raw const emit_shift,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_156::call(
                &raw const emit_bitwise,
            );
        } else {
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_156::call(
                &raw const emit_bitwise,
            );
            SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_162::call(
                &raw const emit_shift,
            );
        }
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(add_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_232::insert(
            bytecode,
            SmallVector_u8_232::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        SmallVector_u8_232::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_232_ref(bytecode).to_Vector_const_u8_u8(),
        );
        CommonWasmRunner_void::Call(runner);
        *memory.add(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_156 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub bitwise_opcode: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_156 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub bitwise_opcode: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_156 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub bitwise_opcode: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_156 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub bitwise_opcode: *mut WasmOpcode,
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_156 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 1) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 2) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_156 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 1) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 2) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_156 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 1) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 2) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_156 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 1) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 2) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_162 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub shifted_bitwise_opcode: *mut WasmOpcode,
    pub shift: *mut i32,
    pub shift_opcode: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_162 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub shifted_bitwise_opcode: *mut WasmOpcode,
    pub shift: *mut i32,
    pub shift_opcode: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_162 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub shifted_bitwise_opcode: *mut WasmOpcode,
    pub shift: *mut i32,
    pub shift_opcode: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_162 {
    pub bytecode: *mut SmallVector_u8_232,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub shifted_bitwise_opcode: *mut WasmOpcode,
    pub shift: *mut i32,
    pub shift_opcode: *mut WasmOpcode,
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_0_Lambda_162 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 4) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 8) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80)
                        as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((*(*this).shift & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((*(*this).shift >> 28) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 16] as *const u8,
                __size_: 16,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_0_Lambda_162 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 4) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 8) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80)
                        as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((*(*this).shift & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((*(*this).shift >> 28) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 16] as *const u8,
                __size_: 16,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_0_1_Lambda_162 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 4) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 8) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80)
                        as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((*(*this).shift & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((*(*this).shift >> 28) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 16] as *const u8,
                __size_: 16,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetHalvingAddResult_InputLocationsImpl_2_1_1_Lambda_162 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        SmallVector_u8_232::insert(
            (*this).bytecode,
            SmallVector_u8_232::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 4) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kExprLocalGet as u8,
                    if (*(*this).operand_choices & 8) != 0 { *(*this).rhs } else { *(*this).lhs },
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80)
                        as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shifted_bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((*(*this).shift & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((*(*this).shift >> 28) & ((1 << 7) - 1)) as u8,
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).shift_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 16] as *const u8,
                __size_: 16,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn GetTernOpResult_InputLocationsImpl_3_0_0_0(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        mut inputs: array_Simd128_3,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            3,
            address_type::kI32,
        );
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_220);
        SmallVector_u8_220::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_220::insert(
                bytecode,
                SmallVector_u8_220::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // Push the memory index for the final store.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Load the three inputs.
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_0_0::GetInput_0(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_0_0::GetInput_1(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_0_0::GetInput_2(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 2),
            ),
        );
        // Emit the SIMD operation.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_220::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_220_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetTernOpResult_InputLocationsImpl_3_0_1_0(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        mut inputs: array_Simd128_3,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            3,
            address_type::kI32,
        );
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_220);
        SmallVector_u8_220::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_220::insert(
                bytecode,
                SmallVector_u8_220::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // Push the memory index for the final store.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Load the three inputs.
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_0::GetInput_0(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_0::GetInput_1(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_0::GetInput_2(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 2),
            ),
        );
        // Emit the SIMD operation.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_220::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_220_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetTernOpResult_InputLocationsImpl_3_0_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        mut inputs: array_Simd128_3,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            3,
            address_type::kI32,
        );
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_220);
        SmallVector_u8_220::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_220::insert(
                bytecode,
                SmallVector_u8_220::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // Push the memory index for the final store.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Load the three inputs.
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_1::GetInput_0(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_1::GetInput_1(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_0_1_1::GetInput_2(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 2),
            ),
        );
        // Emit the SIMD operation.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_220::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_220_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetTernOpResult_InputLocationsImpl_3_1_1_0(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        mut inputs: array_Simd128_3,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            3,
            address_type::kI32,
        );
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_220);
        SmallVector_u8_220::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_220::insert(
                bytecode,
                SmallVector_u8_220::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // Push the memory index for the final store.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Load the three inputs.
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_0::GetInput_0(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_0::GetInput_1(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_220::insert_array_u8_19(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_0::GetInput_2(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 2),
            ),
        );
        // Emit the SIMD operation.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_220::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_220_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetTernOpResult_InputLocationsImpl_3_1_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        mut inputs: array_Simd128_3,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            3,
            address_type::kI32,
        );
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_220);
        SmallVector_u8_220::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_220::insert(
                bytecode,
                SmallVector_u8_220::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // Push the memory index for the final store.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Load the three inputs.
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_1::GetInput_0(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_1::GetInput_1(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_220::insert_array_u8_7(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_3_1_1_1::GetInput_2(
                memory,
                *array_Simd128_3::op_index(&raw mut inputs, 2),
            ),
        );
        // Emit the SIMD operation.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_220::insert(
            bytecode,
            SmallVector_u8_220::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_220::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_220_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    // Test shuffle patterns.
    #[inline]
    pub unsafe fn GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0(
        this: *mut Self,
        tier: TestExecutionTier,
        mut binop: WasmOpcode,
        mut unop: WasmOpcode,
        mut ternop: WasmOpcode,
        mut inputs: array_Simd128_4,
        mut shuffle0: array_u8_16,
        mut shuffle1: array_u8_16,
        mut shuffle2: array_u8_16,
        mut shuffle3: array_u8_16,
        mut shuffle4: array_u8_16,
        mut shuffle5: array_u8_16,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            8,
            address_type::kI32,
        );
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 6, kWasmS128.to_ValueType());
        let mut locals_idx =
            SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257 {
                locals_start,
            };
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_652);
        SmallVector_u8_652::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_652::insert(
                bytecode,
                SmallVector_u8_652::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // x0 = shuffle(a, b)
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle0),
            array_u8_16::end(&raw mut shuffle0),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalSet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        0,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // y0 = shuffle(c, d)
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle1),
            array_u8_16::end(&raw mut shuffle1),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalSet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        1,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let emit_pass_thru =
            SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_294 {
                bytecode,
                locals_idx: &raw mut locals_idx,
                unop: &raw mut unop,
                binop: &raw mut binop,
                ternop: &raw mut ternop,
            };
        // z0 = shuffle(x0, y0)
        SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_294::call(
            &raw const emit_pass_thru,
            0,
            1,
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        1,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle2),
            array_u8_16::end(&raw mut shuffle2),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalSet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        2,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // x1 = shuffle(b, c)
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle3),
            array_u8_16::end(&raw mut shuffle3),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalSet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        3,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // y1 = shuffle(d, a)
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_652::insert_array_u8_19(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle4),
            array_u8_16::end(&raw mut shuffle4),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalSet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        4,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // z1 = shuffle(x1, y1)
        SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_294::call(
            &raw const emit_pass_thru,
            3,
            4,
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        4,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle5),
            array_u8_16::end(&raw mut shuffle5),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalSet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        5,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Push the memory index for the final store.
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // unop(binop(z0, z1));
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        2,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        &raw const locals_idx,
                        5,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(binop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(unop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_652::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_652_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        mut binop: WasmOpcode,
        mut unop: WasmOpcode,
        mut ternop: WasmOpcode,
        mut inputs: array_Simd128_4,
        mut shuffle0: array_u8_16,
        mut shuffle1: array_u8_16,
        mut shuffle2: array_u8_16,
        mut shuffle3: array_u8_16,
        mut shuffle4: array_u8_16,
        mut shuffle5: array_u8_16,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            8,
            address_type::kI32,
        );
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 6, kWasmS128.to_ValueType());
        let mut locals_idx =
            SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257 {
                locals_start,
            };
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_652);
        SmallVector_u8_652::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_652::insert(
                bytecode,
                SmallVector_u8_652::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        // x0 = shuffle(a, b)
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle0),
            array_u8_16::end(&raw mut shuffle0),
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 0)] as *const [u8; 2] as *const u8, __size_: 2 });
        // y0 = shuffle(c, d)
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle1),
            array_u8_16::end(&raw mut shuffle1),
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 1)] as *const [u8; 2] as *const u8, __size_: 2 });
        let emit_pass_thru =
            SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_294 {
                bytecode,
                locals_idx: &raw mut locals_idx,
                unop: &raw mut unop,
                binop: &raw mut binop,
                ternop: &raw mut ternop,
            };
        // z0 = shuffle(x0, y0)
        SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_294::call(
            &raw const emit_pass_thru,
            0,
            1,
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 1)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle2),
            array_u8_16::end(&raw mut shuffle2),
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 2)] as *const [u8; 2] as *const u8, __size_: 2 });
        // x1 = shuffle(b, c)
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle3),
            array_u8_16::end(&raw mut shuffle3),
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 3)] as *const [u8; 2] as *const u8, __size_: 2 });
        // y1 = shuffle(d, a)
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_652::insert_array_u8_7(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_5_1_1_1_1_1::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle4),
            array_u8_16::end(&raw mut shuffle4),
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        // z1 = shuffle(x1, y1)
        SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_294::call(
            &raw const emit_pass_thru,
            3,
            4,
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI8x16Shuffle) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert___wrap_iter_u8_ptr(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            array_u8_16::begin(&raw mut shuffle5),
            array_u8_16::end(&raw mut shuffle5),
        );
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
        // Push the memory index for the final store.
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // unop(binop(z0, z1));
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 2)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(bytecode, SmallVector_u8_652::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call(&raw const locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(binop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(unop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_652::insert(
            bytecode,
            SmallVector_u8_652::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_652::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_652_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257 {
    pub locals_start: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257 {
    pub locals_start: u8,
}

impl SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

impl SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_294 {
    // Add unary, binary, and ternary s128->s128 operations between shuffle
    // levels. When these are pass-through operations, the shuffle reducer's
    // demanded-byte analysis should be able to continue through them.
    pub bytecode: *mut SmallVector_u8_652,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257,
    pub unop: *mut WasmOpcode,
    pub binop: *mut WasmOpcode,
    pub ternop: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_294 {
    // Add unary, binary, and ternary s128->s128 operations between shuffle
    // levels. When these are pass-through operations, the shuffle reducer's
    // demanded-byte analysis should be able to continue through them.
    pub bytecode: *mut SmallVector_u8_652,
    pub locals_idx: *mut SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257,
    pub unop: *mut WasmOpcode,
    pub binop: *mut WasmOpcode,
    pub ternop: *mut WasmOpcode,
}

impl SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_294 {
    #[inline]
    pub unsafe fn call(this: *const Self, left: u8, right: u8) {
        // Add unary, binary, and ternary s128->s128 operations between shuffle
        // levels. When these are pass-through operations, the shuffle reducer's
        // demanded-byte analysis should be able to continue through them.
        SmallVector_u8_652::insert((*this).bytecode, SmallVector_u8_652::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call((*this).locals_idx, left)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).unop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert((*this).bytecode, SmallVector_u8_652::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call((*this).locals_idx, left)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert((*this).bytecode, SmallVector_u8_652::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call((*this).locals_idx, right)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).binop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert((*this).bytecode, SmallVector_u8_652::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1_Lambda_257::call((*this).locals_idx, right)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).ternop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).ternop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_294 {
    #[inline]
    pub unsafe fn call(this: *const Self, left: u8, right: u8) {
        // Add unary, binary, and ternary s128->s128 operations between shuffle
        // levels. When these are pass-through operations, the shuffle reducer's
        // demanded-byte analysis should be able to continue through them.
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        (*this).locals_idx,
                        left,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).unop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        (*this).locals_idx,
                        left,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        (*this).locals_idx,
                        right,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).binop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_257::call(
                        (*this).locals_idx,
                        right,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_652::insert(
            (*this).bytecode,
            SmallVector_u8_652::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).ternop) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(*(*this).ternop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest {
    // To test unary reduces, form the tree of binary ops on lanes that reduce
    // down to the ReduceOp: (the ReduceOp is never named in the test)
    #[inline]
    pub unsafe fn Get32x4BinopTreeResult_InputLocationsImpl_1_0(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: *const vector_FuzzBinopOp,
    ) -> i32 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            1,
            address_type::kI32,
        );
        // Intermediate and final results, are stored in locals.
        // NB: the indices of our locals are encoded as
        // (locals+0, locals+1, ..., locals+9)
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 10, kWasmI32.to_ValueType());
        let locals_idx =
            SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda { locals_start };
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_255);
        SmallVector_u8_255::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        // Push the memory index for the final store.
        SmallVector_u8_255::insert(
            bytecode,
            SmallVector_u8_255::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        for i in 0..4u8 {
            // Load the one input register.
            SmallVector_u8_255::insert_array_u8_19(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                &SimdCrossCompilerDeterminismTest_InputLocationsImpl_1_0::GetInput_0(memory, input),
            );
            // Extract and store results to locals.
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        i,
                    ] as *const [u8; 4] as *const u8,
                    __size_: 4,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalSet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda::call(
                            &raw const locals_idx,
                            i,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
        }
        let mut last_used_local: u8 = 3;
        for op in rt::each(
            vector_FuzzBinopOp::begin_const(random_binop_ops).__i_,
            vector_FuzzBinopOp::end_const(random_binop_ops).__i_,
        ) {
            last_used_local = last_used_local.wrapping_add(1);
            let result = last_used_local;
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalGet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda::call(
                            &raw const locals_idx,
                            (*op).local_lhs,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalGet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda::call(
                            &raw const locals_idx,
                            (*op).local_rhs,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[if (*op).use_positive_opcode { opcode } else { additional_opcode } as u8]
                        as *const [u8; 1] as *const u8,
                    __size_: 1,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalSet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda::call(
                            &raw const locals_idx,
                            result,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
        }
        // Store the result in memory.
        SmallVector_u8_255::insert(
            bytecode,
            SmallVector_u8_255::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda::call(
                        &raw const locals_idx,
                        last_used_local,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_255::insert(
            bytecode,
            SmallVector_u8_255::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32StoreMem as u8, 0, 0] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_255::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_255_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *(memory as *mut i32).add(0)
    }

    #[inline]
    pub unsafe fn Get32x4BinopTreeResult_InputLocationsImpl_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: *const vector_FuzzBinopOp,
    ) -> i32 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            1,
            address_type::kI32,
        );
        // Intermediate and final results, are stored in locals.
        // NB: the indices of our locals are encoded as
        // (locals+0, locals+1, ..., locals+9)
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 10, kWasmI32.to_ValueType());
        let locals_idx =
            SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda { locals_start };
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::large!(bytecode, SmallVector_u8_255);
        SmallVector_u8_255::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        // Push the memory index for the final store.
        SmallVector_u8_255::insert(
            bytecode,
            SmallVector_u8_255::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        for i in 0..4u8 {
            // Load the one input register.
            SmallVector_u8_255::insert_array_u8_7(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                &SimdCrossCompilerDeterminismTest_InputLocationsImpl_1_1::GetInput_0(memory, input),
            );
            // Extract and store results to locals.
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        i,
                    ] as *const [u8; 4] as *const u8,
                    __size_: 4,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalSet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda::call(
                            &raw const locals_idx,
                            i,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
        }
        let mut last_used_local: u8 = 3;
        for op in rt::each(
            vector_FuzzBinopOp::begin_const(random_binop_ops).__i_,
            vector_FuzzBinopOp::end_const(random_binop_ops).__i_,
        ) {
            last_used_local = last_used_local.wrapping_add(1);
            let result = last_used_local;
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalGet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda::call(
                            &raw const locals_idx,
                            (*op).local_lhs,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalGet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda::call(
                            &raw const locals_idx,
                            (*op).local_rhs,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[if (*op).use_positive_opcode { opcode } else { additional_opcode } as u8]
                        as *const [u8; 1] as *const u8,
                    __size_: 1,
                },
            );
            SmallVector_u8_255::insert(
                bytecode,
                SmallVector_u8_255::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalSet as u8,
                        SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda::call(
                            &raw const locals_idx,
                            result,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size_: 2,
                },
            );
        }
        // Store the result in memory.
        SmallVector_u8_255::insert(
            bytecode,
            SmallVector_u8_255::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda::call(
                        &raw const locals_idx,
                        last_used_local,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_255::insert(
            bytecode,
            SmallVector_u8_255::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32StoreMem as u8, 0, 0] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_255::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_255_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *(memory as *mut i32).add(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda {
    pub locals_start: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda {
    pub locals_start: u8,
}

impl SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

impl SimdCrossCompilerDeterminismTest_Get32x4BinopTreeResult_InputLocationsImpl_1_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0(
        this: *mut Self,
        tier: TestExecutionTier,
        mut inputs: array_Simd128_4,
        mut tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            4,
            address_type::kI32,
        );
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 7, kWasmS128.to_ValueType());
        let mut locals_idx =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467 {
                locals_start,
            };
        let iteration = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmI32.to_ValueType());
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        let kLoopIterations: u8 = 4;
        rt::large!(bytecode, SmallVector_u8_402);
        SmallVector_u8_402::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_402::insert(
                bytecode,
                SmallVector_u8_402::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 0)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 1)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 2)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_0_0::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 3)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::bytes(&Simd128::new()).add(0),
                    *Simd128::bytes(&Simd128::new()).add(1),
                    *Simd128::bytes(&Simd128::new()).add(2),
                    *Simd128::bytes(&Simd128::new()).add(3),
                    *Simd128::bytes(&Simd128::new()).add(4),
                    *Simd128::bytes(&Simd128::new()).add(5),
                    *Simd128::bytes(&Simd128::new()).add(6),
                    *Simd128::bytes(&Simd128::new()).add(7),
                    *Simd128::bytes(&Simd128::new()).add(8),
                    *Simd128::bytes(&Simd128::new()).add(9),
                    *Simd128::bytes(&Simd128::new()).add(10),
                    *Simd128::bytes(&Simd128::new()).add(11),
                    *Simd128::bytes(&Simd128::new()).add(12),
                    *Simd128::bytes(&Simd128::new()).add(13),
                    *Simd128::bytes(&Simd128::new()).add(14),
                    *Simd128::bytes(&Simd128::new()).add(15),
                ] as *const [u8; 19] as *const u8,
                __size_: 19,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, iteration] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Push the memory index for the final store.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprBlock as u8,
                    ValueTypeBase::value_type_code(kWasmS128_.p() as *const ValueTypeBase),
                    kExprLoop as u8,
                    kVoidCode,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        // The extmul opcodes, their inputs, and extadd_pairwise opcode are fuzzed.
        let mut emit_extmul_pairwise =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_515 {
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        let emit_extmul_pairwise_tree =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_528 {
                emit_extmul_pairwise: &raw mut emit_extmul_pairwise,
                tree: &raw mut tree,
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        // For the first pairwise add, never add an extra user so it's always
        // chained with the second, only with an add, for a multiply-accumulate.
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            false,
            0,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            tree.use_root_add_again,
            2,
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    iteration,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    iteration,
                    kExprI32Const as u8,
                    kLoopIterations & ((1i32 << 7) - 1) as u8,
                    kExprI32Eq as u8,
                    kExprBrIf as u8,
                    1u8,
                    kExprDrop as u8,
                    kExprBr as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprUnreachable as u8,
                    kExprEnd as u8,
                ] as *const [u8; 18] as *const u8,
                __size_: 18,
            },
        );
        // Horizontally add the lanes.
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    1,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    2,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    3,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Add as u8, kExprI32Add as u8, kExprI32Add as u8] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_402::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_402_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        mut inputs: array_Simd128_4,
        mut tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            4,
            address_type::kI32,
        );
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 7, kWasmS128.to_ValueType());
        let mut locals_idx =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467 {
                locals_start,
            };
        let iteration = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmI32.to_ValueType());
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        let kLoopIterations: u8 = 4;
        rt::large!(bytecode, SmallVector_u8_402);
        SmallVector_u8_402::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_402::insert(
                bytecode,
                SmallVector_u8_402::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_1_1::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 0)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_1_1::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 1)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_1_1::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 2)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_0_0_1_1::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 3)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::bytes(&Simd128::new()).add(0),
                    *Simd128::bytes(&Simd128::new()).add(1),
                    *Simd128::bytes(&Simd128::new()).add(2),
                    *Simd128::bytes(&Simd128::new()).add(3),
                    *Simd128::bytes(&Simd128::new()).add(4),
                    *Simd128::bytes(&Simd128::new()).add(5),
                    *Simd128::bytes(&Simd128::new()).add(6),
                    *Simd128::bytes(&Simd128::new()).add(7),
                    *Simd128::bytes(&Simd128::new()).add(8),
                    *Simd128::bytes(&Simd128::new()).add(9),
                    *Simd128::bytes(&Simd128::new()).add(10),
                    *Simd128::bytes(&Simd128::new()).add(11),
                    *Simd128::bytes(&Simd128::new()).add(12),
                    *Simd128::bytes(&Simd128::new()).add(13),
                    *Simd128::bytes(&Simd128::new()).add(14),
                    *Simd128::bytes(&Simd128::new()).add(15),
                ] as *const [u8; 19] as *const u8,
                __size_: 19,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, iteration] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Push the memory index for the final store.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprBlock as u8,
                    ValueTypeBase::value_type_code(kWasmS128_.p() as *const ValueTypeBase),
                    kExprLoop as u8,
                    kVoidCode,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        // The extmul opcodes, their inputs, and extadd_pairwise opcode are fuzzed.
        let mut emit_extmul_pairwise =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_515 {
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        let emit_extmul_pairwise_tree =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_528 {
                emit_extmul_pairwise: &raw mut emit_extmul_pairwise,
                tree: &raw mut tree,
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        // For the first pairwise add, never add an extra user so it's always
        // chained with the second, only with an add, for a multiply-accumulate.
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            false,
            0,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            tree.use_root_add_again,
            2,
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    iteration,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    iteration,
                    kExprI32Const as u8,
                    kLoopIterations & ((1i32 << 7) - 1) as u8,
                    kExprI32Eq as u8,
                    kExprBrIf as u8,
                    1u8,
                    kExprDrop as u8,
                    kExprBr as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprUnreachable as u8,
                    kExprEnd as u8,
                ] as *const [u8; 18] as *const u8,
                __size_: 18,
            },
        );
        // Horizontally add the lanes.
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    1,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    2,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    3,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Add as u8, kExprI32Add as u8, kExprI32Add as u8] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_402::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_402_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0(
        this: *mut Self,
        tier: TestExecutionTier,
        mut inputs: array_Simd128_4,
        mut tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            4,
            address_type::kI32,
        );
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 7, kWasmS128.to_ValueType());
        let mut locals_idx =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467 {
                locals_start,
            };
        let iteration = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmI32.to_ValueType());
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        let kLoopIterations: u8 = 4;
        rt::large!(bytecode, SmallVector_u8_402);
        SmallVector_u8_402::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_402::insert(
                bytecode,
                SmallVector_u8_402::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_0_0::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 0)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_0_0::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 1)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_0_0::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 2)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_19(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_0_0::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 3)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::bytes(&Simd128::new()).add(0),
                    *Simd128::bytes(&Simd128::new()).add(1),
                    *Simd128::bytes(&Simd128::new()).add(2),
                    *Simd128::bytes(&Simd128::new()).add(3),
                    *Simd128::bytes(&Simd128::new()).add(4),
                    *Simd128::bytes(&Simd128::new()).add(5),
                    *Simd128::bytes(&Simd128::new()).add(6),
                    *Simd128::bytes(&Simd128::new()).add(7),
                    *Simd128::bytes(&Simd128::new()).add(8),
                    *Simd128::bytes(&Simd128::new()).add(9),
                    *Simd128::bytes(&Simd128::new()).add(10),
                    *Simd128::bytes(&Simd128::new()).add(11),
                    *Simd128::bytes(&Simd128::new()).add(12),
                    *Simd128::bytes(&Simd128::new()).add(13),
                    *Simd128::bytes(&Simd128::new()).add(14),
                    *Simd128::bytes(&Simd128::new()).add(15),
                ] as *const [u8; 19] as *const u8,
                __size_: 19,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, iteration] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Push the memory index for the final store.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprBlock as u8,
                    ValueTypeBase::value_type_code(kWasmS128_.p() as *const ValueTypeBase),
                    kExprLoop as u8,
                    kVoidCode,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        // The extmul opcodes, their inputs, and extadd_pairwise opcode are fuzzed.
        let mut emit_extmul_pairwise =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_515 {
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        let emit_extmul_pairwise_tree =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_528 {
                emit_extmul_pairwise: &raw mut emit_extmul_pairwise,
                tree: &raw mut tree,
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        // For the first pairwise add, never add an extra user so it's always
        // chained with the second, only with an add, for a multiply-accumulate.
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            false,
            0,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            tree.use_root_add_again,
            2,
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    iteration,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    iteration,
                    kExprI32Const as u8,
                    kLoopIterations & ((1i32 << 7) - 1) as u8,
                    kExprI32Eq as u8,
                    kExprBrIf as u8,
                    1u8,
                    kExprDrop as u8,
                    kExprBr as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprUnreachable as u8,
                    kExprEnd as u8,
                ] as *const [u8; 18] as *const u8,
                __size_: 18,
            },
        );
        // Horizontally add the lanes.
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    1,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    2,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    3,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Add as u8, kExprI32Add as u8, kExprI32Add as u8] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_402::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_402_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1(
        this: *mut Self,
        tier: TestExecutionTier,
        mut inputs: array_Simd128_4,
        mut tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128 {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::large!(runner, CommonWasmRunner_void);
        CommonWasmRunner_void::ctor(
            runner,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        let memory = TestingModuleBuilder::AddMemoryElems_Simd128(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            4,
            address_type::kI32,
        );
        let locals_start = WasmRunnerBase::AllocateLocals(runner as *mut WasmRunnerBase, 7, kWasmS128.to_ValueType());
        let mut locals_idx =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467 {
                locals_start,
            };
        let iteration = WasmRunnerBase::AllocateLocal(runner as *mut WasmRunnerBase, kWasmI32.to_ValueType());
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        let kLoopIterations: u8 = 4;
        rt::large!(bytecode, SmallVector_u8_402);
        SmallVector_u8_402::ctor(bytecode);
        let _bytecode = rt::guard(bytecode);
        for _ in 0..preconsumed_liftoff_regs {
            SmallVector_u8_402::insert(
                bytecode,
                SmallVector_u8_402::end(bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        *Simd128::bytes(&Simd128::new()).add(0),
                        *Simd128::bytes(&Simd128::new()).add(1),
                        *Simd128::bytes(&Simd128::new()).add(2),
                        *Simd128::bytes(&Simd128::new()).add(3),
                        *Simd128::bytes(&Simd128::new()).add(4),
                        *Simd128::bytes(&Simd128::new()).add(5),
                        *Simd128::bytes(&Simd128::new()).add(6),
                        *Simd128::bytes(&Simd128::new()).add(7),
                        *Simd128::bytes(&Simd128::new()).add(8),
                        *Simd128::bytes(&Simd128::new()).add(9),
                        *Simd128::bytes(&Simd128::new()).add(10),
                        *Simd128::bytes(&Simd128::new()).add(11),
                        *Simd128::bytes(&Simd128::new()).add(12),
                        *Simd128::bytes(&Simd128::new()).add(13),
                        *Simd128::bytes(&Simd128::new()).add(14),
                        *Simd128::bytes(&Simd128::new()).add(15),
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
        }
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_1_1::GetInput_0(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 0),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 0)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_1_1::GetInput_1(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 1),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 1)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_1_1::GetInput_2(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 2),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 2)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert_array_u8_7(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            &SimdCrossCompilerDeterminismTest_InputLocationsImpl_4_1_1_1_1::GetInput_3(
                memory,
                *array_Simd128_4::op_index(&raw mut inputs, 3),
            ),
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 3)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128Const) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::bytes(&Simd128::new()).add(0),
                    *Simd128::bytes(&Simd128::new()).add(1),
                    *Simd128::bytes(&Simd128::new()).add(2),
                    *Simd128::bytes(&Simd128::new()).add(3),
                    *Simd128::bytes(&Simd128::new()).add(4),
                    *Simd128::bytes(&Simd128::new()).add(5),
                    *Simd128::bytes(&Simd128::new()).add(6),
                    *Simd128::bytes(&Simd128::new()).add(7),
                    *Simd128::bytes(&Simd128::new()).add(8),
                    *Simd128::bytes(&Simd128::new()).add(9),
                    *Simd128::bytes(&Simd128::new()).add(10),
                    *Simd128::bytes(&Simd128::new()).add(11),
                    *Simd128::bytes(&Simd128::new()).add(12),
                    *Simd128::bytes(&Simd128::new()).add(13),
                    *Simd128::bytes(&Simd128::new()).add(14),
                    *Simd128::bytes(&Simd128::new()).add(15),
                ] as *const [u8; 19] as *const u8,
                __size_: 19,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalSet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprLocalSet as u8, iteration] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        // Push the memory index for the final store.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (0i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprBlock as u8,
                    ValueTypeBase::value_type_code(kWasmS128_.p() as *const ValueTypeBase),
                    kExprLoop as u8,
                    kVoidCode,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        // The extmul opcodes, their inputs, and extadd_pairwise opcode are fuzzed.
        let mut emit_extmul_pairwise =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_515 {
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        let emit_extmul_pairwise_tree =
            SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_528 {
                emit_extmul_pairwise: &raw mut emit_extmul_pairwise,
                tree: &raw mut tree,
                bytecode,
                locals_idx: &raw mut locals_idx,
            };
        // For the first pairwise add, never add an extra user so it's always
        // chained with the second, only with an add, for a multiply-accumulate.
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            false,
            0,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_528::call(
            &raw const emit_extmul_pairwise_tree,
            tree.use_root_add_again,
            2,
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 4)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    iteration,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    iteration,
                    kExprI32Const as u8,
                    kLoopIterations & ((1i32 << 7) - 1) as u8,
                    kExprI32Eq as u8,
                    kExprBrIf as u8,
                    1u8,
                    kExprDrop as u8,
                    kExprBr as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprUnreachable as u8,
                    kExprEnd as u8,
                ] as *const [u8; 18] as *const u8,
                __size_: 18,
            },
        );
        // Horizontally add the lanes.
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    1,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    2,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(bytecode, SmallVector_u8_402::end(bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call(&raw const locals_idx, 6)] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4ExtractLane) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    3,
                ] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[kExprI32Add as u8, kExprI32Add as u8, kExprI32Add as u8] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Splat) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Store the result in memory.
        SmallVector_u8_402::insert(
            bytecode,
            SmallVector_u8_402::end(bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprS128StoreMem) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        SmallVector_u8_402::push_back(bytecode, kExprReturn as u8);
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            VectorOf_SmallVector_u8_402_ref(bytecode).to_Vector_const_u8_u8(),
        );
        // Call Wasm.
        CommonWasmRunner_void::Call(runner);
        // Read result from memory.
        *memory.add(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467 {
    pub locals_start: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467 {
    pub locals_start: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467 {
    pub locals_start: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467 {
    pub locals_start: u8,
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467 {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_515 {
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_515 {
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_515 {
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_515 {
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467,
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_515 {
    #[inline]
    pub unsafe fn call(this: *const Self, op: FuzzExtMulPairwiseOp, local_offset: u8) {
        let shifted_local = SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_call_Lambda { local_offset };
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_call_Lambda::call(&raw const shifted_local, op.local_lhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_call_Lambda::call(&raw const shifted_local, op.local_rhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_515 {
    #[inline]
    pub unsafe fn call(this: *const Self, op: FuzzExtMulPairwiseOp, local_offset: u8) {
        let shifted_local = SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_call_Lambda { local_offset };
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_call_Lambda::call(&raw const shifted_local, op.local_lhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_call_Lambda::call(&raw const shifted_local, op.local_rhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_515 {
    #[inline]
    pub unsafe fn call(this: *const Self, op: FuzzExtMulPairwiseOp, local_offset: u8) {
        let shifted_local = SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_call_Lambda { local_offset };
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_call_Lambda::call(&raw const shifted_local, op.local_lhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_call_Lambda::call(&raw const shifted_local, op.local_rhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_515 {
    #[inline]
    pub unsafe fn call(this: *const Self, op: FuzzExtMulPairwiseOp, local_offset: u8) {
        let shifted_local = SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_call_Lambda { local_offset };
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_call_Lambda::call(&raw const shifted_local, op.local_lhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call((*this).locals_idx, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_call_Lambda::call(&raw const shifted_local, op.local_rhs))] as *const [u8; 2] as *const u8, __size_: 2 });
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.extmul_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(op.pairwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_call_Lambda
{
    pub local_offset: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_call_Lambda
{
    pub local_offset: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_call_Lambda
{
    pub local_offset: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_call_Lambda
{
    pub local_offset: u8,
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local: u8) -> u8 {
        ((local as i32).wrapping_add((*this).local_offset as i32) % 4) as u8
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local: u8) -> u8 {
        ((local as i32).wrapping_add((*this).local_offset as i32) % 4) as u8
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local: u8) -> u8 {
        ((local as i32).wrapping_add((*this).local_offset as i32) % 4) as u8
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, local: u8) -> u8 {
        ((local as i32).wrapping_add((*this).local_offset as i32) % 4) as u8
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_528 {
    pub emit_extmul_pairwise:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_515,
    pub tree: *mut FuzzExtMulPairwiseTree,
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_528 {
    pub emit_extmul_pairwise:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_515,
    pub tree: *mut FuzzExtMulPairwiseTree,
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_528 {
    pub emit_extmul_pairwise:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_515,
    pub tree: *mut FuzzExtMulPairwiseTree,
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_528 {
    pub emit_extmul_pairwise:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_515,
    pub tree: *mut FuzzExtMulPairwiseTree,
    pub bytecode: *mut SmallVector_u8_402,
    pub locals_idx:
        *mut SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467,
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_528 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_root_add_again: bool, local_offset: u8) {
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).left_branch,
            local_offset,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).right_branch,
            local_offset,
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        if !(*(*this).tree).suppress_final_binop {
            // Sometimes we insert an extra user of the add, so keep it in a local.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
            }
            SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call((*this).locals_idx, (*(*this).tree).final_rhs_local)] as *const [u8; 2] as *const u8, __size_: 2 });
            SmallVector_u8_402::insert(
                (*this).bytecode,
                SmallVector_u8_402::end((*this).bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 & ((1 << 7) - 1))
                            | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 >> 7) & ((1 << 7) - 1))
                            as u8,
                    ] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            // The extra user of the add.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
                SmallVector_u8_402::insert(
                    (*this).bytecode,
                    SmallVector_u8_402::end((*this).bytecode),
                    initializer_list_const_u8 {
                        __begin_: &[
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32
                                & ((1 << 7) - 1))
                                | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32 >> 7)
                                & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 3] as *const u8,
                        __size_: 3,
                    },
                );
            }
        }
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_528 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_root_add_again: bool, local_offset: u8) {
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).left_branch,
            local_offset,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).right_branch,
            local_offset,
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        if !(*(*this).tree).suppress_final_binop {
            // Sometimes we insert an extra user of the add, so keep it in a local.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
            }
            SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call((*this).locals_idx, (*(*this).tree).final_rhs_local)] as *const [u8; 2] as *const u8, __size_: 2 });
            SmallVector_u8_402::insert(
                (*this).bytecode,
                SmallVector_u8_402::end((*this).bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 & ((1 << 7) - 1))
                            | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 >> 7) & ((1 << 7) - 1))
                            as u8,
                    ] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            // The extra user of the add.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
                SmallVector_u8_402::insert(
                    (*this).bytecode,
                    SmallVector_u8_402::end((*this).bytecode),
                    initializer_list_const_u8 {
                        __begin_: &[
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32
                                & ((1 << 7) - 1))
                                | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32 >> 7)
                                & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 3] as *const u8,
                        __size_: 3,
                    },
                );
            }
        }
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_528 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_root_add_again: bool, local_offset: u8) {
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).left_branch,
            local_offset,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).right_branch,
            local_offset,
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        if !(*(*this).tree).suppress_final_binop {
            // Sometimes we insert an extra user of the add, so keep it in a local.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
            }
            SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call((*this).locals_idx, (*(*this).tree).final_rhs_local)] as *const [u8; 2] as *const u8, __size_: 2 });
            SmallVector_u8_402::insert(
                (*this).bytecode,
                SmallVector_u8_402::end((*this).bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 & ((1 << 7) - 1))
                            | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 >> 7) & ((1 << 7) - 1))
                            as u8,
                    ] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            // The extra user of the add.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
                SmallVector_u8_402::insert(
                    (*this).bytecode,
                    SmallVector_u8_402::end((*this).bytecode),
                    initializer_list_const_u8 {
                        __begin_: &[
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32
                                & ((1 << 7) - 1))
                                | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32 >> 7)
                                & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 3] as *const u8,
                        __size_: 3,
                    },
                );
            }
        }
    }
}

impl SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_528 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_root_add_again: bool, local_offset: u8) {
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).left_branch,
            local_offset,
        );
        SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_515::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).right_branch,
            local_offset,
        );
        SmallVector_u8_402::insert(
            (*this).bytecode,
            SmallVector_u8_402::end((*this).bytecode),
            initializer_list_const_u8 {
                __begin_: &[
                    kSimdPrefix as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((ExtractPrefixedOpcodeBytes(kExprI32x4Add) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        if !(*(*this).tree).suppress_final_binop {
            // Sometimes we insert an extra user of the add, so keep it in a local.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalTee as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
            }
            SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call((*this).locals_idx, (*(*this).tree).final_rhs_local)] as *const [u8; 2] as *const u8, __size_: 2 });
            SmallVector_u8_402::insert(
                (*this).bytecode,
                SmallVector_u8_402::end((*this).bytecode),
                initializer_list_const_u8 {
                    __begin_: &[
                        kSimdPrefix as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 & ((1 << 7) - 1))
                            | 0x80) as u8,
                        ((ExtractPrefixedOpcodeBytes((*(*this).tree).final_binop_opcode) as i32 >> 7) & ((1 << 7) - 1))
                            as u8,
                    ] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            // The extra user of the add.
            if use_root_add_again {
                SmallVector_u8_402::insert((*this).bytecode, SmallVector_u8_402::end((*this).bytecode), initializer_list_const_u8 { __begin_: &[kExprLocalGet as u8, SimdCrossCompilerDeterminismTest_GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0_Lambda_467::call((*this).locals_idx, 5)] as *const [u8; 2] as *const u8, __size_: 2 });
                SmallVector_u8_402::insert(
                    (*this).bytecode,
                    SmallVector_u8_402::end((*this).bytecode),
                    initializer_list_const_u8 {
                        __begin_: &[
                            kSimdPrefix as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32
                                & ((1 << 7) - 1))
                                | 0x80) as u8,
                            ((ExtractPrefixedOpcodeBytes((*(*this).tree).root_add_reuse_binop_opcode) as i32 >> 7)
                                & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 3] as *const u8,
                        __size_: 3,
                    },
                );
            }
        }
    }
}

#[inline]
pub unsafe fn AllResultsEqual_i32(results: Vector_const_i32) -> bool {
    let equals_first = AllResultsEqual_i32_Lambda { first: *results.op_index(0) };
    all_of_const_i32_ptr_Lambda(results.begin().add(1), results.end(), equals_first)
}

#[inline]
pub unsafe fn AllResultsEqual_Simd128(results: Vector_const_Simd128) -> bool {
    let equals_first = AllResultsEqual_Simd128_Lambda { first: *results.op_index(0) };
    all_of_const_Simd128_ptr_Lambda(results.begin().add(1), results.end(), equals_first)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllResultsEqual_Simd128_Lambda {
    pub first: Simd128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllResultsEqual_i32_Lambda {
    pub first: i32,
}

impl AllResultsEqual_i32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, v: i32) -> bool { v == (*this).first }
}

impl AllResultsEqual_Simd128_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, v: Simd128) -> bool { Simd128::op_eq(&raw const v, &raw const (*this).first) }
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn TestTernOp(
        this: *mut Self,
        opcode: WasmOpcode,
        mut inputs: array_Simd128_3,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Remember all values from all configurations.
        let mut results: [Simd128; 6] = [
            Self::GetTernOpResult_InputLocationsImpl_3_0_0_0(
                this,
                test_execution_tier::kLiftoff,
                opcode,
                inputs,
                preconsumed_liftoff_regs,
            ),
            Self::GetTernOpResult_InputLocationsImpl_3_0_0_0(this, test_execution_tier::kTurbofan, opcode, inputs, 0),
            Self::GetTernOpResult_InputLocationsImpl_3_0_1_1(this, test_execution_tier::kTurbofan, opcode, inputs, 0),
            Self::GetTernOpResult_InputLocationsImpl_3_0_1_0(this, test_execution_tier::kTurbofan, opcode, inputs, 0),
            Self::GetTernOpResult_InputLocationsImpl_3_1_1_0(this, test_execution_tier::kTurbofan, opcode, inputs, 0),
            Self::GetTernOpResult_InputLocationsImpl_3_1_1_1(this, test_execution_tier::kTurbofan, opcode, inputs, 0),
        ];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual_Simd128(
                    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_dce2a(&raw mut results)
                        .to_Vector_const_Simd128_Simd128(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    let mut t_6 = rt::room!(FormatSpecTemplate_262148_524288_524288_524288);
                    rt::temp!(t_2, string);
                    let mut t_7 = rt::room!(PrintIteratorRange_Simd128_ptr);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_PrintIteratorRange_Simd128_ptr(
                        Message::testing_op_shl_i8_array_i8_array_ref_132_51bd7(
                            Message::op_shl_string(t_1.live(), {
                                StrFormat_const_i8_ptr_c4fc(
                                    t_2.p(),
                                    {
                                        t_6 = FormatSpecTemplate_262148_524288_524288_524288::new(
                                            c"Operation %s on inputs %v, %v, %v\n".as_ptr(),
                                        );
                                        &raw const t_6
                                    },
                                    WasmOpcodes::OpcodeName(opcode),
                                    array_Simd128_3::op_index(&raw mut inputs, 0),
                                    array_Simd128_3::op_index(&raw mut inputs, 1),
                                    array_Simd128_3::op_index(&raw mut inputs, 2),
                                );
                                t_2.live()
                            }),
                            c"Different results for different configs: ".as_ptr() as *const [i8; 42],
                        ),
                        {
                            t_7 = PrintCollection_Vector_Simd128(
                                base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_dce2a(&raw mut results),
                            );
                            &raw const t_7
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size_: 69,
                        },
                        640,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

#[inline]
pub unsafe fn ArbitrarySimd(ret: *mut Domain_Simd128) {
    *ret = {
        rt::large_temp!(t_3, ArbitraryImpl_i32);
        rt::large_temp!(t_2, AggregateOfImpl_array_i32_4_0_8b08);
        rt::large_temp!(t_1, ReversibleMapImpl_Lambda_Lambda_6b8c);
        ReversibleMap_Lambda_Lambda_c53e(
            t_1.p(),
            ArbitrarySimd_Lambda_651 { _empty: 0 },
            ArbitrarySimd_Lambda_653 { _empty: 0 },
            {
                ArrayOf_4_ArbitraryImpl_i32(t_2.p(), {
                    Arbitrary_i32(t_3.p());
                    t_3.live()
                });
                t_2.live()
            },
        );
        Domain_Simd128::new_5181(t_1.live() as *mut DomainBase_4325)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitrarySimd_Lambda_651 {
    pub _empty: u8,
}

impl ArbitrarySimd_Lambda_651 {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: array_i32_4) -> Simd128 { Simd128::new_array_i32_4(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitrarySimd_Lambda_653 {
    pub _empty: u8,
}

impl ArbitrarySimd_Lambda_653 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: Simd128) -> optional_tuple_array_i32_4 {
        optional_tuple_array_i32_4::new_tuple_array_i32_4_0(tuple_array_i32_4::new_array_i32_4_0(Simd128::to_i32x4(
            &raw const value,
        )))
    }
}

pub static kTernOps: rt::Const<array_WasmOpcode_10> = rt::Const::new(array_WasmOpcode_10 {
    __elems_: [
        kExprS128Select,
        kExprF32x4Qfma,
        kExprF32x4Qfms,
        kExprF64x2Qfma,
        kExprF64x2Qfms,
        kExprI8x16RelaxedLaneSelect,
        kExprI16x8RelaxedLaneSelect,
        kExprI32x4RelaxedLaneSelect,
        kExprI64x2RelaxedLaneSelect,
        kExprI32x4DotI8x16I7x16AddS,
    ],
});

pub static kTernOpSeeds: rt::Const<[tuple_WasmOpcode_7741; 2]> = rt::Const::new([
    tuple_WasmOpcode_7741 {
        __base_: __tuple_impl_3816 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprF32x4Qfms },
            base___tuple_leaf_1_array_Simd128_3_0: __tuple_leaf_1_array_Simd128_3_0 {
                __value_: array_Simd128_3 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [2, 0, 192, 127, 2, 0, 192, 127, 2, 0, 192, 127, 2, 0, 192, 127],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [1, 0, 192, 127, 1, 0, 192, 127, 1, 0, 192, 127, 1, 0, 192, 127],
                            },
                        },
                        Simd128 { val_: array_u8_16 { __elems_: [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0] } },
                    ],
                },
            },
            base___tuple_leaf_2_i32_0: __tuple_leaf_2_i32_0 { __value_: 7 },
            base___tuple_leaf_3_bool_0: __tuple_leaf_3_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_7741 {
        __base_: __tuple_impl_3816 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprF64x2Qfma },
            base___tuple_leaf_1_array_Simd128_3_0: __tuple_leaf_1_array_Simd128_3_0 {
                __value_: array_Simd128_3 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 { __elems_: [1, 0, 0, 0, 0, 0, 248, 127, 1, 0, 0, 0, 0, 0, 248, 127] },
                        },
                        Simd128 {
                            val_: array_u8_16 { __elems_: [2, 0, 0, 0, 0, 0, 248, 127, 2, 0, 0, 0, 0, 0, 248, 127] },
                        },
                        Simd128 { val_: array_u8_16 { __elems_: [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0] } },
                    ],
                },
            },
            base___tuple_leaf_2_i32_0: __tuple_leaf_2_i32_0 { __value_: 7 },
            base___tuple_leaf_3_bool_0: __tuple_leaf_3_bool_0 { __value_: true },
        },
    },
]);

pub static fuzztest_reg___SimdCrossCompilerDeterminismTest___TestTernOp: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SimdCrossCompilerDeterminismTest___TestTernOp() {
    _ = {
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_3, Registration_45ce);
        rt::large_temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::temp!(t_9, Domain_Simd128);
        rt::large_temp!(t_8, AggregateOfImpl_array_Simd128_3_fe02);
        rt::large_temp!(t_10, InRangeImpl_i32);
        rt::large_temp!(t_11, ArbitraryImpl_bool);
        rt::temp!(t_2, Registration_2465);
        rt::temp!(t_1, Registration_230c);
        *RegistrationToken::op_assign_250b(&mut RegistrationToken { _empty: 0 }, {
            Registration_2465::WithSeeds(
                t_1.p(),
                {
                    Registration_45ce::WithDomains_db32(
                        t_2.p(),
                        {
                            GetRegistrationWithFixture_eed8(
                                t_3.p(),
                                {
                                    string::ctor_0(
                                        t_4.p(),
                                        c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_4.live()
                                },
                                {
                                    string::ctor_0(t_5.p(), c"TestTernOp".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_5.live()
                                },
                                {
                                    string::ctor_0(
                                        t_6.p(),
                                        c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_6.live()
                                },
                                711,
                                rt::MemberFn::new(
                                    SimdCrossCompilerDeterminismTest::TestTernOp
                                        as unsafe fn(
                                            *mut SimdCrossCompilerDeterminismTest,
                                            WasmOpcode,
                                            array_Simd128_3,
                                            i32,
                                            bool,
                                        ),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            ElementOf_WasmOpcode_10(t_7.p(), *kTernOps.p());
                            t_7.live()
                        },
                        {
                            ArrayOf_3_Domain_Simd128(t_8.p(), {
                                ArbitrarySimd(t_9.p());
                                t_9.live()
                            });
                            t_8.live()
                        },
                        {
                            InRange_i32(t_10.p(), 0, SimdCrossCompilerDeterminismTest::kMaxPreconsumedLiftoffRegs);
                            t_10.live()
                        },
                        {
                            Arbitrary_bool(t_11.p());
                            t_11.live()
                        },
                    );
                    t_2.live()
                },
                Span_ece5::new_2(kTernOpSeeds.p()),
            );
            t_1.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn TestHalvingAdd(
        this: *mut Self,
        add_opcode: WasmOpcode,
        shift_opcode: WasmOpcode,
        bitwise_opcode: WasmOpcode,
        shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array_Simd128_2,
        shift: i32,
        operand_choices: u8,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        let mut results: [Simd128; 5] = [
            Self::GetHalvingAddResult_InputLocationsImpl_2_0_0(
                this,
                test_execution_tier::kLiftoff,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                preconsumed_liftoff_regs,
            ),
            Self::GetHalvingAddResult_InputLocationsImpl_2_0_0(
                this,
                test_execution_tier::kTurbofan,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
            Self::GetHalvingAddResult_InputLocationsImpl_2_0_1(
                this,
                test_execution_tier::kTurbofan,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
            Self::GetHalvingAddResult_InputLocationsImpl_2_1_0(
                this,
                test_execution_tier::kTurbofan,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
            Self::GetHalvingAddResult_InputLocationsImpl_2_1_1(
                this,
                test_execution_tier::kTurbofan,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
        ];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual_Simd128(
                    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_30854(&raw mut results)
                        .to_Vector_const_Simd128_Simd128(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    let mut t_6 = rt::room!(FormatSpecTemplate_262148_262148_2858);
                    rt::temp!(t_2, string);
                    let mut t_7 = rt::room!(PrintIteratorRange_Simd128_ptr);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_PrintIteratorRange_Simd128_ptr(
                        Message::testing_op_shl_i8_array_i8_array_ref_132_51bd7(
                            Message::op_shl_string(t_1.live(), {
                                StrFormat_const_i8_ptr_96bf(
                                    t_2.p(),
                                    {
                                        t_6 = FormatSpecTemplate_262148_262148_2858::new(c"HalvingAdd with arithmetic %s, shift %s, bitwise %s, shifted bitwise %s, shift %d, operand_choices %d on inputs %v, %v\n".as_ptr());
                                        &raw const t_6
                                    },
                                    WasmOpcodes::OpcodeName(add_opcode),
                                    WasmOpcodes::OpcodeName(shift_opcode),
                                    WasmOpcodes::OpcodeName(bitwise_opcode),
                                    WasmOpcodes::OpcodeName(shifted_bitwise_opcode),
                                    &raw const shift,
                                    &raw const operand_choices,
                                    array_Simd128_2::op_index(&raw mut inputs, 0),
                                    array_Simd128_2::op_index(&raw mut inputs, 1),
                                );
                                t_2.live()
                            }),
                            c"Different results for different configs: ".as_ptr() as *const [i8; 42],
                        ),
                        {
                            t_7 = PrintCollection_Vector_Simd128(
                                base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_30854(&raw mut results),
                            );
                            &raw const t_7
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size_: 69,
                        },
                        758,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

pub static kHalvingAddArithmeticOps: rt::Const<array_WasmOpcode_8> = rt::Const::new(array_WasmOpcode_8 {
    __elems_: [
        kExprI8x16Add,
        kExprI8x16Sub,
        kExprI16x8Add,
        kExprI16x8Sub,
        kExprI32x4Add,
        kExprI32x4Sub,
        kExprI64x2Add,
        kExprI64x2Sub,
    ],
});

pub static kHalvingAddShiftOps: rt::Const<array_WasmOpcode_12> = rt::Const::new(array_WasmOpcode_12 {
    __elems_: [
        kExprI8x16Shl,
        kExprI8x16ShrS,
        kExprI8x16ShrU,
        kExprI16x8Shl,
        kExprI16x8ShrS,
        kExprI16x8ShrU,
        kExprI32x4Shl,
        kExprI32x4ShrS,
        kExprI32x4ShrU,
        kExprI64x2Shl,
        kExprI64x2ShrS,
        kExprI64x2ShrU,
    ],
});

pub static kHalvingAddBitwiseOps: rt::Const<array_WasmOpcode_3> =
    rt::Const::new(array_WasmOpcode_3 { __elems_: [kExprS128And, kExprS128Or, kExprS128Xor] });

pub static kHalvingAddSeeds: rt::Const<[tuple_WasmOpcode_25df; 23]> = rt::Const::new([
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI8x16Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI8x16ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI8x16Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI8x16ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 9 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 9 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: -15 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 6 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 17 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 5 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 33 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 26 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: -31 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 25 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI64x2Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI64x2ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 22 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI64x2Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI64x2ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 65 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 21 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Sub },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Sub },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 26 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI8x16Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI8x16Shl },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8Shl },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4Shl },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI64x2Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI64x2Shl },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128Or },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Or },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI8x16ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 10 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 2 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 14 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI32x4Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI32x4ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 8 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI8x16Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI8x16ShrS },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 0 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
    tuple_WasmOpcode_25df {
        __base_: __tuple_impl_7488 {
            base___tuple_leaf_0_WasmOpcode_0: __tuple_leaf_0_WasmOpcode_0 { __value_: kExprI16x8Add },
            base___tuple_leaf_1_WasmOpcode_0: __tuple_leaf_1_WasmOpcode_0 { __value_: kExprI16x8ShrU },
            base___tuple_leaf_2_WasmOpcode_0: __tuple_leaf_2_WasmOpcode_0 { __value_: kExprS128And },
            base___tuple_leaf_3_WasmOpcode_0: __tuple_leaf_3_WasmOpcode_0 { __value_: kExprS128Xor },
            base___tuple_leaf_4_array_Simd128_2_0: __tuple_leaf_4_array_Simd128_2_0 {
                __value_: array_Simd128_2 {
                    __elems_: [
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val_: array_u8_16 {
                                __elems_: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0 { __value_: 1 },
            base___tuple_leaf_6_u8_0: __tuple_leaf_6_u8_0 { __value_: 31 },
            base___tuple_leaf_7_i32_0: __tuple_leaf_7_i32_0 { __value_: 0 },
            base___tuple_leaf_8_bool_0: __tuple_leaf_8_bool_0 { __value_: true },
        },
    },
]);

pub static fuzztest_reg___SimdCrossCompilerDeterminismTest___TestHalvingAdd: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SimdCrossCompilerDeterminismTest___TestHalvingAdd() {
    _ = {
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_3, Registration_7916);
        rt::large_temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_8, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_9, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_10, ElementOfImpl_WasmOpcode);
        rt::temp!(t_12, Domain_Simd128);
        rt::large_temp!(t_11, AggregateOfImpl_array_Simd128_2_fa4c);
        let mut t_19 = rt::room!([i32; 9]);
        rt::large_temp!(t_14, ElementOfImpl_i32);
        rt::large_temp!(t_15, ArbitraryImpl_i32);
        rt::large_temp!(t_13, OneOfImpl_2538);
        rt::large_temp!(t_16, InRangeImpl_u8);
        rt::large_temp!(t_17, InRangeImpl_i32);
        rt::large_temp!(t_18, ArbitraryImpl_bool);
        rt::temp!(t_2, Registration_b262);
        rt::temp!(t_1, Registration_c06f);
        *RegistrationToken::op_assign_eeed(&mut RegistrationToken { _empty: 0 }, {
            Registration_b262::WithSeeds(
                t_1.p(),
                {
                    Registration_7916::WithDomains_6a81(
                        t_2.p(),
                        {
                            GetRegistrationWithFixture_6cbb(
                                t_3.p(),
                                {
                                    string::ctor_0(
                                        t_4.p(),
                                        c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_4.live()
                                },
                                {
                                    string::ctor_0(t_5.p(), c"TestHalvingAdd".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_5.live()
                                },
                                {
                                    string::ctor_0(
                                        t_6.p(),
                                        c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_6.live()
                                },
                                852,
                                rt::MemberFn::new(
                                    SimdCrossCompilerDeterminismTest::TestHalvingAdd
                                        as unsafe fn(
                                            *mut SimdCrossCompilerDeterminismTest,
                                            WasmOpcode,
                                            WasmOpcode,
                                            WasmOpcode,
                                            WasmOpcode,
                                            array_Simd128_2,
                                            i32,
                                            u8,
                                            i32,
                                            bool,
                                        ),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            ElementOf_WasmOpcode_8(t_7.p(), *kHalvingAddArithmeticOps.p());
                            t_7.live()
                        },
                        {
                            ElementOf_WasmOpcode_12(t_8.p(), *kHalvingAddShiftOps.p());
                            t_8.live()
                        },
                        {
                            ElementOf_WasmOpcode_3(t_9.p(), *kHalvingAddBitwiseOps.p());
                            t_9.live()
                        },
                        {
                            ElementOf_WasmOpcode_3(t_10.p(), *kHalvingAddBitwiseOps.p());
                            t_10.live()
                        },
                        {
                            ArrayOf_2_Domain_Simd128(t_11.p(), {
                                ArbitrarySimd(t_12.p());
                                t_12.live()
                            });
                            t_11.live()
                        },
                        {
                            OneOf_c717(
                                t_13.p(),
                                {
                                    ElementOf_i32(
                                        t_14.p(),
                                        initializer_list_i32 {
                                            __begin_: {
                                                t_19 = [1, 9, 17, 33, 65, -7, -15, -31, -63];
                                                &raw const t_19
                                            } as *const i32,
                                            __size_: 9,
                                        },
                                    );
                                    t_14.live()
                                },
                                {
                                    Arbitrary_i32(t_15.p());
                                    t_15.live()
                                },
                            );
                            t_13.live()
                        },
                        {
                            InRange_u8(t_16.p(), 0, 31);
                            t_16.live()
                        },
                        {
                            InRange_i32(t_17.p(), 0, SimdCrossCompilerDeterminismTest::kMaxPreconsumedLiftoffRegs);
                            t_17.live()
                        },
                        {
                            Arbitrary_bool(t_18.p());
                            t_18.live()
                        },
                    );
                    t_2.live()
                },
                Span_29dd::new_23(kHalvingAddSeeds.p()),
            );
            t_1.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn TestExtMulPairwiseTree(
        this: *mut Self,
        mut inputs: array_Simd128_4,
        tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Remember all values from all configurations.
        let mut results: [Simd128; 5] = [
            Self::GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0(
                this,
                test_execution_tier::kLiftoff,
                inputs,
                tree,
                preconsumed_liftoff_regs,
            ),
            Self::GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_0_0(
                this,
                test_execution_tier::kTurbofan,
                inputs,
                tree,
                0,
            ),
            Self::GetExtMulPairwiseTreeResult_InputLocationsImpl_4_0_0_1_1(
                this,
                test_execution_tier::kTurbofan,
                inputs,
                tree,
                0,
            ),
            Self::GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_0_0(
                this,
                test_execution_tier::kTurbofan,
                inputs,
                tree,
                0,
            ),
            Self::GetExtMulPairwiseTreeResult_InputLocationsImpl_4_1_1_1_1(
                this,
                test_execution_tier::kTurbofan,
                inputs,
                tree,
                0,
            ),
        ];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual_Simd128(
                    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_30854(&raw mut results)
                        .to_Vector_const_Simd128_Simd128(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    let mut t_6 = rt::room!(FormatSpecTemplate_524288_524288_524288_524288);
                    rt::temp!(t_2, string);
                    let mut t_7 = rt::room!(PrintIteratorRange_Simd128_ptr);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_PrintIteratorRange_Simd128_ptr(
                        Message::testing_op_shl_i8_array_i8_array_ref_132_51bd7(
                            Message::op_shl_string(t_1.live(), {
                                StrFormat_Simd128_Simd128_Simd128_Simd128(
                                    t_2.p(),
                                    {
                                        t_6 = FormatSpecTemplate_524288_524288_524288_524288::new(
                                            c"ExtMulPairwiseTree pattern on inputs %v, %v, %v, and %v\n".as_ptr(),
                                        );
                                        &raw const t_6
                                    },
                                    array_Simd128_4::op_index(&raw mut inputs, 0),
                                    array_Simd128_4::op_index(&raw mut inputs, 1),
                                    array_Simd128_4::op_index(&raw mut inputs, 2),
                                    array_Simd128_4::op_index(&raw mut inputs, 3),
                                );
                                t_2.live()
                            }),
                            c"Different results for different configs: ".as_ptr() as *const [i8; 42],
                        ),
                        {
                            t_7 = PrintCollection_Vector_Simd128(
                                base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_30854(&raw mut results),
                            );
                            &raw const t_7
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size_: 69,
                        },
                        904,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

pub static kDotI8x16AddReduceTree: rt::Const<FuzzExtMulPairwiseTree> = rt::Const::new(FuzzExtMulPairwiseTree {
    left_branch: FuzzExtMulPairwiseOp {
        extmul_opcode: kExprI16x8ExtMulLowI8x16S,
        pairwise_opcode: kExprI32x4ExtAddPairwiseI16x8S,
        local_lhs: 0,
        local_rhs: 1,
    },
    right_branch: FuzzExtMulPairwiseOp {
        extmul_opcode: kExprI16x8ExtMulHighI8x16S,
        pairwise_opcode: kExprI32x4ExtAddPairwiseI16x8S,
        local_lhs: 0,
        local_rhs: 1,
    },
    final_binop_opcode: kExprI32x4Add,
    final_rhs_local: 2,
    use_root_add_again: false,
    root_add_reuse_binop_opcode: kExprI32x4Add,
    suppress_final_binop: true,
});

pub static kDotI8x16AddReduceTreeWithSideUser: rt::Const<FuzzExtMulPairwiseTree> =
    rt::Const::new(FuzzExtMulPairwiseTree {
        left_branch: FuzzExtMulPairwiseOp {
            extmul_opcode: kExprI16x8ExtMulLowI8x16S,
            pairwise_opcode: kExprI32x4ExtAddPairwiseI16x8S,
            local_lhs: 0,
            local_rhs: 1,
        },
        right_branch: FuzzExtMulPairwiseOp {
            extmul_opcode: kExprI16x8ExtMulHighI8x16S,
            pairwise_opcode: kExprI32x4ExtAddPairwiseI16x8S,
            local_lhs: 0,
            local_rhs: 1,
        },
        final_binop_opcode: kExprI32x4Add,
        final_rhs_local: 2,
        use_root_add_again: true,
        root_add_reuse_binop_opcode: kExprI32x4Add,
        suppress_final_binop: false,
    });

#[inline]
pub unsafe fn ExtMulPairwiseTree(ret: *mut Domain_FuzzExtMulPairwiseTree) {
    // ExtMul opcodes cover both input widths, signedness variants, and low/high
    // halves. Pairing these independently with the pairwise-add opcodes below
    // lets the fuzzer exercise a broad set of wasm SIMD shapes.
    // Pairwise-add opcodes are generated separately from extmul opcodes because
    // this test is interested in compiler determinism across many SIMD trees, not
    // only the hand-written dot-product-shaped trees below.
    // After the two extmul/pairwise branches are added together, optionally feed
    // that root through another SIMD binop. All selected opcodes have s128 inputs
    // and s128 results, so they fit the same generated bytecode shape.
    // Model a tree as simple scalar choices so fuzztest can mutate and shrink
    // each opcode, input-local index, and optional side user independently.
    rt::large!(random_tree, MapImpl_Lambda_e246);
    {
        rt::large_temp!(t_1, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_2, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_3, InRangeImpl_u8);
        rt::large_temp!(t_4, InRangeImpl_u8);
        rt::large_temp!(t_5, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_6, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_7, InRangeImpl_u8);
        rt::large_temp!(t_8, InRangeImpl_u8);
        rt::large_temp!(t_9, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_10, InRangeImpl_u8);
        rt::large_temp!(t_11, ArbitraryImpl_bool);
        rt::large_temp!(t_12, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_13, ArbitraryImpl_bool);
        Map_Lambda_67b1(
            random_tree,
            ExtMulPairwiseTree_Lambda { _empty: 0 },
            {
                ElementOf_WasmOpcode_8(t_1.p(), *ExtMulPairwiseTree_kExtMulOps.p());
                t_1.live()
            },
            {
                ElementOf_WasmOpcode_4(t_2.p(), *ExtMulPairwiseTree_kExtAddPairwiseOps.p());
                t_2.live()
            },
            {
                InRange_u8(t_3.p(), 0, 3);
                t_3.live()
            },
            {
                InRange_u8(t_4.p(), 0, 3);
                t_4.live()
            },
            {
                ElementOf_WasmOpcode_8(t_5.p(), *ExtMulPairwiseTree_kExtMulOps.p());
                t_5.live()
            },
            {
                ElementOf_WasmOpcode_4(t_6.p(), *ExtMulPairwiseTree_kExtAddPairwiseOps.p());
                t_6.live()
            },
            {
                InRange_u8(t_7.p(), 0, 3);
                t_7.live()
            },
            {
                InRange_u8(t_8.p(), 0, 3);
                t_8.live()
            },
            {
                ElementOf_WasmOpcode_11(t_9.p(), *ExtMulPairwiseTree_kExtMulPairwiseFinalBinOps.p());
                t_9.live()
            },
            {
                InRange_u8(t_10.p(), 0, 3);
                t_10.live()
            },
            {
                Arbitrary_bool(t_11.p());
                t_11.live()
            },
            {
                ElementOf_WasmOpcode_11(t_12.p(), *ExtMulPairwiseTree_kExtMulPairwiseFinalBinOps.p());
                t_12.live()
            },
            {
                Arbitrary_bool(t_13.p());
                t_13.live()
            },
        );
    }
    let _random_tree = rt::guard(random_tree);
    // Always include focused dot-product-shaped trees in addition to the fully
    // random tree so shrinking can land on known interesting patterns.
    *ret = {
        rt::large_temp!(t_15, ElementOfImpl_FuzzExtMulPairwiseTree);
        rt::large_temp!(t_16, ElementOfImpl_FuzzExtMulPairwiseTree);
        rt::large_temp!(t_17, MapImpl_Lambda_e246);
        rt::large_temp!(t_14, OneOfImpl_9f26);
        OneOf_a98b(
            t_14.p(),
            {
                Just_FuzzExtMulPairwiseTree(t_15.p(), *kDotI8x16AddReduceTree.p());
                t_15.live()
            },
            {
                Just_FuzzExtMulPairwiseTree(t_16.p(), *kDotI8x16AddReduceTreeWithSideUser.p());
                t_16.live()
            },
            {
                MapImpl_Lambda_e246::internal_ctor_MapImpl_Lambda_e246_ref_688f3(t_17.p(), random_tree);
                t_17.live()
            },
        );
        Domain_FuzzExtMulPairwiseTree::new_1d47(t_14.live() as *mut DomainBase_37e8)
    };
}

// ExtMul opcodes cover both input widths, signedness variants, and low/high
// halves. Pairing these independently with the pairwise-add opcodes below
// lets the fuzzer exercise a broad set of wasm SIMD shapes.
pub static ExtMulPairwiseTree_kExtMulOps: rt::Const<array_WasmOpcode_8> = rt::Const::new(array_WasmOpcode_8 {
    __elems_: [
        kExprI16x8ExtMulLowI8x16S,
        kExprI16x8ExtMulHighI8x16S,
        kExprI16x8ExtMulLowI8x16U,
        kExprI16x8ExtMulHighI8x16U,
        kExprI32x4ExtMulLowI16x8S,
        kExprI32x4ExtMulHighI16x8S,
        kExprI32x4ExtMulLowI16x8U,
        kExprI32x4ExtMulHighI16x8U,
    ],
});

// Pairwise-add opcodes are generated separately from extmul opcodes because
// this test is interested in compiler determinism across many SIMD trees, not
// only the hand-written dot-product-shaped trees below.
pub static ExtMulPairwiseTree_kExtAddPairwiseOps: rt::Const<array_WasmOpcode_4> = rt::Const::new(array_WasmOpcode_4 {
    __elems_: [
        kExprI16x8ExtAddPairwiseI8x16S,
        kExprI16x8ExtAddPairwiseI8x16U,
        kExprI32x4ExtAddPairwiseI16x8S,
        kExprI32x4ExtAddPairwiseI16x8U,
    ],
});

// After the two extmul/pairwise branches are added together, optionally feed
// that root through another SIMD binop. All selected opcodes have s128 inputs
// and s128 results, so they fit the same generated bytecode shape.
pub static ExtMulPairwiseTree_kExtMulPairwiseFinalBinOps: rt::Const<array_WasmOpcode_11> =
    rt::Const::new(array_WasmOpcode_11 {
        __elems_: [
            kExprS128And,
            kExprS128Or,
            kExprS128Xor,
            kExprI8x16Add,
            kExprI8x16Sub,
            kExprI16x8Add,
            kExprI16x8Sub,
            kExprI32x4Add,
            kExprI32x4Sub,
            kExprI64x2Add,
            kExprI64x2Sub,
        ],
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtMulPairwiseTree_Lambda {
    pub _empty: u8,
}

impl ExtMulPairwiseTree_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left_extmul_opcode: WasmOpcode,
        left_pairwise_opcode: WasmOpcode,
        left_lhs: u8,
        left_rhs: u8,
        right_extmul_opcode: WasmOpcode,
        right_pairwise_opcode: WasmOpcode,
        right_lhs: u8,
        right_rhs: u8,
        final_binop_opcode: WasmOpcode,
        final_rhs_local: u8,
        use_root_add_again: bool,
        root_add_reuse_binop_opcode: WasmOpcode,
        suppress_final_binop: bool,
    ) -> FuzzExtMulPairwiseTree {
        let make_branch = ExtMulPairwiseTree_Lambda_call_Lambda { _empty: 0 };
        FuzzExtMulPairwiseTree {
            left_branch: ExtMulPairwiseTree_Lambda_call_Lambda::call(
                &raw const make_branch,
                left_extmul_opcode,
                left_pairwise_opcode,
                left_lhs,
                left_rhs,
            ),
            right_branch: ExtMulPairwiseTree_Lambda_call_Lambda::call(
                &raw const make_branch,
                right_extmul_opcode,
                right_pairwise_opcode,
                right_lhs,
                right_rhs,
            ),
            final_binop_opcode,
            final_rhs_local,
            use_root_add_again,
            root_add_reuse_binop_opcode,
            suppress_final_binop,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtMulPairwiseTree_Lambda_call_Lambda {
    pub _empty: u8,
}

impl ExtMulPairwiseTree_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        extmul_opcode: WasmOpcode,
        pairwise_opcode: WasmOpcode,
        local_lhs: u8,
        local_rhs: u8,
    ) -> FuzzExtMulPairwiseOp {
        FuzzExtMulPairwiseOp { extmul_opcode, pairwise_opcode, local_lhs, local_rhs }
    }
}

pub static fuzztest_reg___SimdCrossCompilerDeterminismTest___TestExtMulPairwiseTree: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SimdCrossCompilerDeterminismTest___TestExtMulPairwiseTree() {
    _ = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, Registration_e44f);
        rt::temp!(t_7, Domain_Simd128);
        rt::large_temp!(t_6, AggregateOfImpl_array_Simd128_4_f915);
        rt::temp!(t_8, Domain_FuzzExtMulPairwiseTree);
        rt::large_temp!(t_9, InRangeImpl_i32);
        rt::large_temp!(t_10, ArbitraryImpl_bool);
        rt::temp!(t_1, Registration_8f4b);
        *RegistrationToken::op_assign_3475(&mut RegistrationToken { _empty: 0 }, {
            Registration_e44f::WithDomains_623b(
                t_1.p(),
                {
                    GetRegistrationWithFixture_41bd(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        {
                            string::ctor_0(t_4.p(), c"TestExtMulPairwiseTree".as_ptr(), rt::zeroed!(allocator_i8));
                            t_4.live()
                        },
                        {
                            string::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_5.live()
                        },
                        1003,
                        rt::MemberFn::new(
                            SimdCrossCompilerDeterminismTest::TestExtMulPairwiseTree
                                as unsafe fn(
                                    *mut SimdCrossCompilerDeterminismTest,
                                    array_Simd128_4,
                                    FuzzExtMulPairwiseTree,
                                    i32,
                                    bool,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    ArrayOf_4_Domain_Simd128(t_6.p(), {
                        ArbitrarySimd(t_7.p());
                        t_7.live()
                    });
                    t_6.live()
                },
                {
                    ExtMulPairwiseTree(t_8.p());
                    t_8.live()
                },
                {
                    InRange_i32(t_9.p(), 0, SimdCrossCompilerDeterminismTest::kMaxPreconsumedLiftoffRegs);
                    t_9.live()
                },
                {
                    Arbitrary_bool(t_10.p());
                    t_10.live()
                },
            );
            t_1.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn TestShuffleTree(
        this: *mut Self,
        binop: WasmOpcode,
        unop: WasmOpcode,
        ternop: WasmOpcode,
        inputs: array_Simd128_4,
        mut shuffle0: array_u8_16,
        mut shuffle1: array_u8_16,
        mut shuffle2: array_u8_16,
        mut shuffle3: array_u8_16,
        mut shuffle4: array_u8_16,
        mut shuffle5: array_u8_16,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Remember all values from all configurations.
        let mut results: [Simd128; 3] = [
            Self::GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0(
                this,
                test_execution_tier::kLiftoff,
                binop,
                unop,
                ternop,
                inputs,
                shuffle0,
                shuffle1,
                shuffle2,
                shuffle3,
                shuffle4,
                shuffle5,
                preconsumed_liftoff_regs,
            ),
            Self::GetShuffleTreeResult_InputLocationsImpl_4_0_0_0_0(
                this,
                test_execution_tier::kTurbofan,
                binop,
                unop,
                ternop,
                inputs,
                shuffle0,
                shuffle1,
                shuffle2,
                shuffle3,
                shuffle4,
                shuffle5,
                0,
            ),
            Self::GetShuffleTreeResult_InputLocationsImpl_5_1_1_1_1_1(
                this,
                test_execution_tier::kTurbofan,
                binop,
                unop,
                ternop,
                inputs,
                shuffle0,
                shuffle1,
                shuffle2,
                shuffle3,
                shuffle4,
                shuffle5,
                0,
            ),
        ];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual_Simd128(
                    base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_d838a(&raw mut results)
                        .to_Vector_const_Simd128_Simd128(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    let mut t_6 = rt::room!(FormatSpecTemplate_262148_262148_1a65);
                    rt::temp!(t_2, string);
                    let mut t_7 = rt::room!(PrintIteratorRange_Simd128_ptr);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_PrintIteratorRange_Simd128_ptr(
                        Message::testing_op_shl_i8_array_i8_array_ref_132_51bd7(
                            Message::op_shl_string(t_1.live(), {
                                StrFormat_const_i8_ptr_54f0(
                                    t_2.p(),
                                    {
                                        t_6 = FormatSpecTemplate_262148_262148_1a65::new(
                                            c"Operations: %s, %s, %s\nShuffles: %v, %v, %v, %v, %v and %v\n".as_ptr(),
                                        );
                                        &raw const t_6
                                    },
                                    WasmOpcodes::OpcodeName(binop),
                                    WasmOpcodes::OpcodeName(unop),
                                    WasmOpcodes::OpcodeName(ternop),
                                    array_u8_16::data(&raw mut shuffle0) as *const Simd128,
                                    array_u8_16::data(&raw mut shuffle1) as *const Simd128,
                                    array_u8_16::data(&raw mut shuffle2) as *const Simd128,
                                    array_u8_16::data(&raw mut shuffle3) as *const Simd128,
                                    array_u8_16::data(&raw mut shuffle4) as *const Simd128,
                                    array_u8_16::data(&raw mut shuffle5) as *const Simd128,
                                );
                                t_2.live()
                            }),
                            c"Different results for different configs: ".as_ptr() as *const [i8; 42],
                        ),
                        {
                            t_7 = PrintCollection_Vector_Simd128(
                                base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_d838a(&raw mut results),
                            );
                            &raw const t_7
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size_: 69,
                        },
                        1051,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

pub static kBinOps: rt::Const<array_WasmOpcode_117> = rt::Const::new(array_WasmOpcode_117 {
    __elems_: [
        kExprI8x16Eq,
        kExprI8x16Ne,
        kExprI8x16LtS,
        kExprI8x16LtU,
        kExprI8x16GtS,
        kExprI8x16GtU,
        kExprI8x16LeS,
        kExprI8x16LeU,
        kExprI8x16GeS,
        kExprI8x16GeU,
        kExprI16x8Eq,
        kExprI16x8Ne,
        kExprI16x8LtS,
        kExprI16x8LtU,
        kExprI16x8GtS,
        kExprI16x8GtU,
        kExprI16x8LeS,
        kExprI16x8LeU,
        kExprI16x8GeS,
        kExprI16x8GeU,
        kExprI32x4Eq,
        kExprI32x4Ne,
        kExprI32x4LtS,
        kExprI32x4LtU,
        kExprI32x4GtS,
        kExprI32x4GtU,
        kExprI32x4LeS,
        kExprI32x4LeU,
        kExprI32x4GeS,
        kExprI32x4GeU,
        kExprF32x4Eq,
        kExprF32x4Ne,
        kExprF32x4Lt,
        kExprF32x4Gt,
        kExprF32x4Le,
        kExprF32x4Ge,
        kExprF64x2Eq,
        kExprF64x2Ne,
        kExprF64x2Lt,
        kExprF64x2Gt,
        kExprF64x2Le,
        kExprF64x2Ge,
        kExprS128And,
        kExprS128AndNot,
        kExprS128Or,
        kExprS128Xor,
        kExprI8x16Add,
        kExprI8x16AddSatS,
        kExprI8x16AddSatU,
        kExprI8x16Sub,
        kExprI8x16SubSatS,
        kExprI8x16SubSatU,
        kExprI8x16MinS,
        kExprI8x16MinU,
        kExprI8x16MaxS,
        kExprI8x16MaxU,
        kExprI8x16RoundingAverageU,
        kExprI8x16SConvertI16x8,
        kExprI8x16UConvertI16x8,
        kExprI16x8Q15MulRSatS,
        kExprI16x8Add,
        kExprI16x8AddSatS,
        kExprI16x8AddSatU,
        kExprI16x8Sub,
        kExprI16x8SubSatS,
        kExprI16x8SubSatU,
        kExprI16x8Mul,
        kExprI16x8MinS,
        kExprI16x8MinU,
        kExprI16x8MaxS,
        kExprI16x8MaxU,
        kExprI16x8RoundingAverageU,
        kExprI16x8ExtMulLowI8x16S,
        kExprI16x8ExtMulHighI8x16S,
        kExprI16x8ExtMulLowI8x16U,
        kExprI16x8ExtMulHighI8x16U,
        kExprI16x8SConvertI32x4,
        kExprI16x8UConvertI32x4,
        kExprI32x4Add,
        kExprI32x4Sub,
        kExprI32x4Mul,
        kExprI32x4MinS,
        kExprI32x4MinU,
        kExprI32x4MaxS,
        kExprI32x4MaxU,
        kExprI32x4DotI16x8S,
        kExprI32x4ExtMulLowI16x8S,
        kExprI32x4ExtMulHighI16x8S,
        kExprI32x4ExtMulLowI16x8U,
        kExprI32x4ExtMulHighI16x8U,
        kExprI64x2Add,
        kExprI64x2Sub,
        kExprI64x2Mul,
        kExprI64x2Eq,
        kExprI64x2Ne,
        kExprI64x2LtS,
        kExprI64x2GtS,
        kExprI64x2LeS,
        kExprI64x2GeS,
        kExprI64x2ExtMulLowI32x4S,
        kExprI64x2ExtMulHighI32x4S,
        kExprI64x2ExtMulLowI32x4U,
        kExprI64x2ExtMulHighI32x4U,
        kExprF32x4Add,
        kExprF32x4Sub,
        kExprF32x4Mul,
        kExprF32x4Min,
        kExprF32x4Max,
        kExprF32x4Pmin,
        kExprF32x4Pmax,
        kExprF64x2Add,
        kExprF64x2Sub,
        kExprF64x2Mul,
        kExprF64x2Min,
        kExprF64x2Max,
        kExprF64x2Pmin,
        kExprF64x2Pmax,
    ],
});

pub static kUnOps: rt::Const<array_WasmOpcode_50> = rt::Const::new(array_WasmOpcode_50 {
    __elems_: [
        kExprS128Not,
        kExprF32x4DemoteF64x2Zero,
        kExprF64x2PromoteLowF32x4,
        kExprI8x16Abs,
        kExprI8x16Neg,
        kExprI8x16Popcnt,
        kExprF32x4Ceil,
        kExprF32x4Floor,
        kExprF32x4Trunc,
        kExprF32x4NearestInt,
        kExprF64x2Ceil,
        kExprF64x2Floor,
        kExprF64x2Trunc,
        kExprI16x8ExtAddPairwiseI8x16S,
        kExprI16x8ExtAddPairwiseI8x16U,
        kExprI32x4ExtAddPairwiseI16x8S,
        kExprI32x4ExtAddPairwiseI16x8U,
        kExprI16x8Abs,
        kExprI16x8Neg,
        kExprI16x8SConvertI8x16Low,
        kExprI16x8SConvertI8x16High,
        kExprI16x8UConvertI8x16Low,
        kExprI16x8UConvertI8x16High,
        kExprF64x2NearestInt,
        kExprI32x4Abs,
        kExprI32x4Neg,
        kExprI32x4SConvertI16x8Low,
        kExprI32x4SConvertI16x8High,
        kExprI32x4UConvertI16x8Low,
        kExprI32x4UConvertI16x8High,
        kExprI64x2SConvertI32x4Low,
        kExprI64x2SConvertI32x4High,
        kExprI64x2UConvertI32x4Low,
        kExprI64x2UConvertI32x4High,
        kExprI64x2Abs,
        kExprI64x2Neg,
        kExprF32x4Abs,
        kExprF32x4Neg,
        kExprF32x4Sqrt,
        kExprF64x2Abs,
        kExprF64x2Neg,
        kExprF64x2Sqrt,
        kExprI32x4SConvertF32x4,
        kExprI32x4UConvertF32x4,
        kExprF32x4SConvertI32x4,
        kExprF32x4UConvertI32x4,
        kExprI32x4TruncSatF64x2SZero,
        kExprI32x4TruncSatF64x2UZero,
        kExprF64x2ConvertLowI32x4S,
        kExprF64x2ConvertLowI32x4U,
    ],
});

pub static fuzztest_reg___SimdCrossCompilerDeterminismTest___TestShuffleTree: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SimdCrossCompilerDeterminismTest___TestShuffleTree() {
    _ = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, Registration_14c9);
        rt::large_temp!(t_6, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_8, ElementOfImpl_WasmOpcode);
        rt::temp!(t_10, Domain_Simd128);
        rt::large_temp!(t_9, AggregateOfImpl_array_Simd128_4_f915);
        rt::large_temp!(t_12, InRangeImpl_u8);
        rt::large_temp!(t_11, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_14, InRangeImpl_u8);
        rt::large_temp!(t_13, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_16, InRangeImpl_u8);
        rt::large_temp!(t_15, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_18, InRangeImpl_u8);
        rt::large_temp!(t_17, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_20, InRangeImpl_u8);
        rt::large_temp!(t_19, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_22, InRangeImpl_u8);
        rt::large_temp!(t_21, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_23, InRangeImpl_i32);
        rt::large_temp!(t_24, ArbitraryImpl_bool);
        rt::temp!(t_1, Registration_3564);
        *RegistrationToken::op_assign_b79e(&mut RegistrationToken { _empty: 0 }, {
            Registration_14c9::WithDomains_2ace(
                t_1.p(),
                {
                    GetRegistrationWithFixture_d680(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        {
                            string::ctor_0(t_4.p(), c"TestShuffleTree".as_ptr(), rt::zeroed!(allocator_i8));
                            t_4.live()
                        },
                        {
                            string::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_5.live()
                        },
                        1240,
                        rt::MemberFn::new(
                            SimdCrossCompilerDeterminismTest::TestShuffleTree
                                as unsafe fn(
                                    *mut SimdCrossCompilerDeterminismTest,
                                    WasmOpcode,
                                    WasmOpcode,
                                    WasmOpcode,
                                    array_Simd128_4,
                                    array_u8_16,
                                    array_u8_16,
                                    array_u8_16,
                                    array_u8_16,
                                    array_u8_16,
                                    array_u8_16,
                                    i32,
                                    bool,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    ElementOf_WasmOpcode_117(t_6.p(), *kBinOps.p());
                    t_6.live()
                },
                {
                    ElementOf_WasmOpcode_50(t_7.p(), *kUnOps.p());
                    t_7.live()
                },
                {
                    ElementOf_WasmOpcode_10(t_8.p(), *kTernOps.p());
                    t_8.live()
                },
                {
                    ArrayOf_4_Domain_Simd128(t_9.p(), {
                        ArbitrarySimd(t_10.p());
                        t_10.live()
                    });
                    t_9.live()
                },
                {
                    ArrayOf_16_InRangeImpl_u8(t_11.p(), {
                        InRange_u8(t_12.p(), 0, 31);
                        t_12.live()
                    });
                    t_11.live()
                },
                {
                    ArrayOf_16_InRangeImpl_u8(t_13.p(), {
                        InRange_u8(t_14.p(), 0, 31);
                        t_14.live()
                    });
                    t_13.live()
                },
                {
                    ArrayOf_16_InRangeImpl_u8(t_15.p(), {
                        InRange_u8(t_16.p(), 0, 31);
                        t_16.live()
                    });
                    t_15.live()
                },
                {
                    ArrayOf_16_InRangeImpl_u8(t_17.p(), {
                        InRange_u8(t_18.p(), 0, 31);
                        t_18.live()
                    });
                    t_17.live()
                },
                {
                    ArrayOf_16_InRangeImpl_u8(t_19.p(), {
                        InRange_u8(t_20.p(), 0, 31);
                        t_20.live()
                    });
                    t_19.live()
                },
                {
                    ArrayOf_16_InRangeImpl_u8(t_21.p(), {
                        InRange_u8(t_22.p(), 0, 31);
                        t_22.live()
                    });
                    t_21.live()
                },
                {
                    InRange_i32(t_23.p(), 0, SimdCrossCompilerDeterminismTest::kMaxPreconsumedLiftoffRegs);
                    t_23.live()
                },
                {
                    Arbitrary_bool(t_24.p());
                    t_24.live()
                },
            );
            t_1.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn Test32x4BinopTree(
        this: *mut Self,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: *mut vector_FuzzBinopOp,
    ) {
        // Remember all values from all configurations.
        let mut results: [i32; 3] = [
            Self::Get32x4BinopTreeResult_InputLocationsImpl_1_0(
                this,
                test_execution_tier::kLiftoff,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
            Self::Get32x4BinopTreeResult_InputLocationsImpl_1_0(
                this,
                test_execution_tier::kTurbofan,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
            Self::Get32x4BinopTreeResult_InputLocationsImpl_1_1(
                this,
                test_execution_tier::kTurbofan,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
        ];
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual_i32(
                    VectorOf_i32_array_ref(&raw mut results).to_Vector_const_i32_i32(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    let mut t_6 = rt::room!(FormatSpecTemplate_262148_524288);
                    rt::temp!(t_2, string);
                    let mut t_7 = rt::room!(PrintIteratorRange_i32_ptr);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_PrintIteratorRange_i32_ptr(
                        Message::testing_op_shl_i8_array_i8_array_ref_132_51bd7(
                            Message::op_shl_string(t_1.live(), {
                                StrFormat_const_i8_ptr_Simd128(
                                    t_2.p(),
                                    {
                                        t_6 = FormatSpecTemplate_262148_524288::new(
                                            c"Operation %s on input %v\n".as_ptr(),
                                        );
                                        &raw const t_6
                                    },
                                    WasmOpcodes::OpcodeName(opcode),
                                    &raw const input,
                                );
                                t_2.live()
                            }),
                            c"Different results for different configs: ".as_ptr() as *const [i8; 42],
                        ),
                        {
                            t_7 = PrintCollection_Vector_i32(VectorOf_i32_array_ref(&raw mut results));
                            &raw const t_7
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size_: 69,
                        },
                        1291,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<int32_t>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

#[inline]
pub unsafe fn ArbitraryBinopStructure(ret: *mut Domain_FuzzBinopOp) {
    *ret = {
        rt::large_temp!(t_2, InRangeImpl_i32);
        rt::large_temp!(t_3, InRangeImpl_i32);
        rt::large_temp!(t_5, InRangeImpl_i32);
        rt::large_temp!(t_4, MapImpl_Lambda_InRangeImpl_i32);
        rt::large_temp!(t_1, MapImpl_Lambda_8872);
        ConstructorOf_FuzzBinopOp_6c6f(
            t_1.p(),
            {
                InRange_i32(t_2.p(), 0, 6 + 2);
                t_2.live()
            },
            {
                InRange_i32(t_3.p(), 0, 6 + 2);
                t_3.live()
            },
            {
                Map_Lambda_InRangeImpl_i32(t_4.p(), ArbitraryBinopStructure_Lambda { _empty: 0 }, {
                    InRange_i32(t_5.p(), 0, 100);
                    t_5.live()
                });
                t_4.live()
            },
        );
        Domain_FuzzBinopOp::new_bcce(t_1.live() as *mut DomainBase_8d27)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBinopStructure_Lambda {
    pub _empty: u8,
}

impl ArbitraryBinopStructure_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: i32) -> bool { p > 84 }
}

pub static kPositiveScalarBinOps: rt::Const<array_WasmOpcode_1> =
    rt::Const::new(array_WasmOpcode_1 { __elems_: [kExprI32Add] });

pub static kScalarBinOps: rt::Const<array_WasmOpcode_2> =
    rt::Const::new(array_WasmOpcode_2 { __elems_: [kExprI32Add, kExprI32Sub] });

pub static fuzztest_reg___SimdCrossCompilerDeterminismTest___Test32x4BinopTree: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SimdCrossCompilerDeterminismTest___Test32x4BinopTree() {
    _ = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, Registration_c0f4);
        rt::large_temp!(t_6, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::temp!(t_8, Domain_Simd128);
        rt::temp!(t_12, Domain_FuzzBinopOp);
        rt::large_temp!(t_11, SequenceContainerOfImpl_a678);
        rt::large_temp!(t_10, SequenceContainerOfImpl_a678);
        rt::large_temp!(t_9, FilterImpl_vector_FuzzBinopOp);
        rt::temp!(t_1, Registration_2ba0);
        *RegistrationToken::op_assign_a171(&mut RegistrationToken { _empty: 0 }, {
            Registration_c0f4::WithDomains_ac4c(
                t_1.p(),
                {
                    GetRegistrationWithFixture_bd8c(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        {
                            string::ctor_0(t_4.p(), c"Test32x4BinopTree".as_ptr(), rt::zeroed!(allocator_i8));
                            t_4.live()
                        },
                        {
                            string::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_5.live()
                        },
                        1319,
                        rt::MemberFn::new(
                            SimdCrossCompilerDeterminismTest::Test32x4BinopTree
                                as unsafe fn(
                                    *mut SimdCrossCompilerDeterminismTest,
                                    WasmOpcode,
                                    WasmOpcode,
                                    Simd128,
                                    *mut vector_FuzzBinopOp,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    ElementOf_WasmOpcode_1(t_6.p(), *kPositiveScalarBinOps.p());
                    t_6.live()
                },
                {
                    ElementOf_WasmOpcode_2(t_7.p(), *kScalarBinOps.p());
                    t_7.live()
                },
                {
                    ArbitrarySimd(t_8.p());
                    t_8.live()
                },
                {
                    Filter_94d8(t_9.p(), Lambda { _empty: 0 }, {
                        SequenceContainerOfImpl_a678::internal_ctor_SequenceContainerOfImpl_a678_ref_e4717(
                            t_10.p(),
                            ContainerOfImplBase_d0f4::WithMaxSize(
                                ContainerOfImplBase_d0f4::WithMinSize(
                                    {
                                        VectorOf_Domain_FuzzBinopOp(t_11.p(), {
                                            ArbitraryBinopStructure(t_12.p());
                                            t_12.live()
                                        });
                                        t_11.live()
                                    } as *mut ContainerOfImplBase_d0f4,
                                    2,
                                ) as *mut ContainerOfImplBase_d0f4,
                                6,
                            ),
                        );
                        t_10.live()
                    });
                    t_9.live()
                },
            );
            t_1.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda {
    pub _empty: u8,
}

impl Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: *const vector_FuzzBinopOp) -> bool {
        for i in 0..vector_FuzzBinopOp::size(ops) {
            if (*vector_FuzzBinopOp::op_index(ops, i)).local_lhs as usize > i.wrapping_add(3)
                || (*vector_FuzzBinopOp::op_index(ops, i)).local_rhs as usize > i.wrapping_add(3)
            {
                return false;
            }
        }
        true
    }
}
