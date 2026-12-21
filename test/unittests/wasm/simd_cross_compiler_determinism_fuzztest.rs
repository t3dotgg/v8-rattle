// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc

use std::ptr;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate2, FormatSpecTemplate4, FormatSpecTemplate_2,
};
use crate::lib::absl::strings::str_format::{format_conversion_char_set, str_format, str_format_with_4_args};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::all_of;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalI32Array, optional_2};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleArray, TupleImplSimd128ArraySimd128, TupleImplWasmOpcodeU8Simd128, TupleInRangeImpl, TupleSimd128ArraySimd128,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, __tuple_leaf, tuple, tuple_1_2, tuple_4,
};
use crate::lib::variant::{CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType, variant};
use crate::lib::vector::vector;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::ostreams::{PrintIteratorRange, print_collection};
use crate::src::wasm::value_type::{WASM_I32, WASM_S128, WASM_S128_STATIC};
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_DROP, EXPR_END, EXPR_F32X4_ABS, EXPR_F32X4_ADD, EXPR_F32X4_CEIL,
    EXPR_F32X4_DEMOTE_F64X2_ZERO, EXPR_F32X4_EQ, EXPR_F32X4_FLOOR, EXPR_F32X4_GE, EXPR_F32X4_GT, EXPR_F32X4_LE,
    EXPR_F32X4_LT, EXPR_F32X4_MAX, EXPR_F32X4_MIN, EXPR_F32X4_MUL, EXPR_F32X4_NE, EXPR_F32X4_NEAREST_INT,
    EXPR_F32X4_NEG, EXPR_F32X4_PMAX, EXPR_F32X4_PMIN, EXPR_F32X4_QFMA, EXPR_F32X4_QFMS, EXPR_F32X4_SQRT,
    EXPR_F32X4_SUB, EXPR_F32X4_S_CONVERT_I32X4, EXPR_F32X4_TRUNC, EXPR_F32X4_U_CONVERT_I32X4, EXPR_F64X2_ABS,
    EXPR_F64X2_ADD, EXPR_F64X2_CEIL, EXPR_F64X2_CONVERT_LOW_I32X4_S, EXPR_F64X2_CONVERT_LOW_I32X4_U, EXPR_F64X2_EQ,
    EXPR_F64X2_FLOOR, EXPR_F64X2_GE, EXPR_F64X2_GT, EXPR_F64X2_LE, EXPR_F64X2_LT, EXPR_F64X2_MAX, EXPR_F64X2_MIN,
    EXPR_F64X2_MUL, EXPR_F64X2_NE, EXPR_F64X2_NEAREST_INT, EXPR_F64X2_NEG, EXPR_F64X2_PMAX, EXPR_F64X2_PMIN,
    EXPR_F64X2_PROMOTE_LOW_F32X4, EXPR_F64X2_QFMA, EXPR_F64X2_QFMS, EXPR_F64X2_SQRT, EXPR_F64X2_SUB, EXPR_F64X2_TRUNC,
    EXPR_I16X8_ABS, EXPR_I16X8_ADD, EXPR_I16X8_ADD_SAT_S, EXPR_I16X8_ADD_SAT_U, EXPR_I16X8_EQ,
    EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U, EXPR_I16X8_EXT_MUL_HIGH_I8X16_S,
    EXPR_I16X8_EXT_MUL_HIGH_I8X16_U, EXPR_I16X8_EXT_MUL_LOW_I8X16_S, EXPR_I16X8_EXT_MUL_LOW_I8X16_U, EXPR_I16X8_GE_S,
    EXPR_I16X8_GE_U, EXPR_I16X8_GT_S, EXPR_I16X8_GT_U, EXPR_I16X8_LE_S, EXPR_I16X8_LE_U, EXPR_I16X8_LT_S,
    EXPR_I16X8_LT_U, EXPR_I16X8_MAX_S, EXPR_I16X8_MAX_U, EXPR_I16X8_MIN_S, EXPR_I16X8_MIN_U, EXPR_I16X8_MUL,
    EXPR_I16X8_NE, EXPR_I16X8_NEG, EXPR_I16X8_Q15_MUL_R_SAT_S, EXPR_I16X8_RELAXED_LANE_SELECT,
    EXPR_I16X8_ROUNDING_AVERAGE_U, EXPR_I16X8_SHL, EXPR_I16X8_SHR_S, EXPR_I16X8_SHR_U, EXPR_I16X8_SUB,
    EXPR_I16X8_SUB_SAT_S, EXPR_I16X8_SUB_SAT_U, EXPR_I16X8_S_CONVERT_I32X4, EXPR_I16X8_S_CONVERT_I8X16_HIGH,
    EXPR_I16X8_S_CONVERT_I8X16_LOW, EXPR_I16X8_U_CONVERT_I32X4, EXPR_I16X8_U_CONVERT_I8X16_HIGH,
    EXPR_I16X8_U_CONVERT_I8X16_LOW, EXPR_I32X4_ABS, EXPR_I32X4_ADD, EXPR_I32X4_DOT_I16X8_S,
    EXPR_I32X4_DOT_I8X16_I7X16_ADD_S, EXPR_I32X4_EQ, EXPR_I32X4_EXTRACT_LANE, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
    EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U, EXPR_I32X4_EXT_MUL_HIGH_I16X8_S, EXPR_I32X4_EXT_MUL_HIGH_I16X8_U,
    EXPR_I32X4_EXT_MUL_LOW_I16X8_S, EXPR_I32X4_EXT_MUL_LOW_I16X8_U, EXPR_I32X4_GE_S, EXPR_I32X4_GE_U, EXPR_I32X4_GT_S,
    EXPR_I32X4_GT_U, EXPR_I32X4_LE_S, EXPR_I32X4_LE_U, EXPR_I32X4_LT_S, EXPR_I32X4_LT_U, EXPR_I32X4_MAX_S,
    EXPR_I32X4_MAX_U, EXPR_I32X4_MIN_S, EXPR_I32X4_MIN_U, EXPR_I32X4_MUL, EXPR_I32X4_NE, EXPR_I32X4_NEG,
    EXPR_I32X4_RELAXED_LANE_SELECT, EXPR_I32X4_SHL, EXPR_I32X4_SHR_S, EXPR_I32X4_SHR_U, EXPR_I32X4_SPLAT,
    EXPR_I32X4_SUB, EXPR_I32X4_S_CONVERT_F32X4, EXPR_I32X4_S_CONVERT_I16X8_HIGH, EXPR_I32X4_S_CONVERT_I16X8_LOW,
    EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO, EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO, EXPR_I32X4_U_CONVERT_F32X4,
    EXPR_I32X4_U_CONVERT_I16X8_HIGH, EXPR_I32X4_U_CONVERT_I16X8_LOW, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_EQ,
    EXPR_I32_STORE_MEM, EXPR_I32_SUB, EXPR_I64X2_ABS, EXPR_I64X2_ADD, EXPR_I64X2_EQ, EXPR_I64X2_EXT_MUL_HIGH_I32X4_S,
    EXPR_I64X2_EXT_MUL_HIGH_I32X4_U, EXPR_I64X2_EXT_MUL_LOW_I32X4_S, EXPR_I64X2_EXT_MUL_LOW_I32X4_U, EXPR_I64X2_GE_S,
    EXPR_I64X2_GT_S, EXPR_I64X2_LE_S, EXPR_I64X2_LT_S, EXPR_I64X2_MUL, EXPR_I64X2_NE, EXPR_I64X2_NEG,
    EXPR_I64X2_RELAXED_LANE_SELECT, EXPR_I64X2_SHL, EXPR_I64X2_SHR_S, EXPR_I64X2_SHR_U, EXPR_I64X2_SUB,
    EXPR_I64X2_S_CONVERT_I32X4_HIGH, EXPR_I64X2_S_CONVERT_I32X4_LOW, EXPR_I64X2_U_CONVERT_I32X4_HIGH,
    EXPR_I64X2_U_CONVERT_I32X4_LOW, EXPR_I8X16_ABS, EXPR_I8X16_ADD, EXPR_I8X16_ADD_SAT_S, EXPR_I8X16_ADD_SAT_U,
    EXPR_I8X16_EQ, EXPR_I8X16_GE_S, EXPR_I8X16_GE_U, EXPR_I8X16_GT_S, EXPR_I8X16_GT_U, EXPR_I8X16_LE_S,
    EXPR_I8X16_LE_U, EXPR_I8X16_LT_S, EXPR_I8X16_LT_U, EXPR_I8X16_MAX_S, EXPR_I8X16_MAX_U, EXPR_I8X16_MIN_S,
    EXPR_I8X16_MIN_U, EXPR_I8X16_NE, EXPR_I8X16_NEG, EXPR_I8X16_POPCNT, EXPR_I8X16_RELAXED_LANE_SELECT,
    EXPR_I8X16_ROUNDING_AVERAGE_U, EXPR_I8X16_SHL, EXPR_I8X16_SHR_S, EXPR_I8X16_SHR_U, EXPR_I8X16_SHUFFLE,
    EXPR_I8X16_SUB, EXPR_I8X16_SUB_SAT_S, EXPR_I8X16_SUB_SAT_U, EXPR_I8X16_S_CONVERT_I16X8, EXPR_I8X16_U_CONVERT_I16X8,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP, EXPR_RETURN, EXPR_S128_AND, EXPR_S128_AND_NOT,
    EXPR_S128_CONST, EXPR_S128_LOAD_MEM, EXPR_S128_NOT, EXPR_S128_OR, EXPR_S128_SELECT, EXPR_S128_STORE_MEM,
    EXPR_S128_XOR, EXPR_UNREACHABLE, SIMD_PREFIX, WasmOpcode, WasmOpcodes,
};
use crate::test_::common::wasm::wasm_macro_gen::extract_prefixed_opcode_bytes;
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner0, TestExecutionTier, test_execution_tier};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate262148;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    str_format_simd128, str_format_str_simd128, str_format_str_str,
};
use crate::test_::unittests::copies::lib::array::{to_array_19, to_array_7};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplU8, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplI32;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, arbitrary_bool, array_of, constructor_of_fuzz_binop_op, element_of, element_of_array, filter, in_range,
    just, map, map_wasm_opcode, one_of_fuzz_ext_mul_pairwise_tree, one_of_i32, reversible_map_arbitrary_simd_closure,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseFuzzBinopOp, SequenceContainerOfImplFuzzBinopOp,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplI32, MapImplI32InRangeImpl, MapImplWasmOpcode, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplExtMulPairwiseTreeClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseFuzzBinopOp, DefaultRegistrationBaseSimd128Array, DefaultRegistrationBaseSimd128Simd128,
    DefaultRegistrationBaseSimd128WasmOpcode, DefaultRegistrationBaseU8Array, Registration,
    RegistrationDefaultRegistrationBase, RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128,
    RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode, RegistrationWithDomainsBase, RegistrationWithSeedsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    /// Add a side user of the root add by feeding it into another SIMD binop.
    pub use_root_add_again: bool,
    pub root_add_reuse_binop_opcode: WasmOpcode,
    pub suppress_final_binop: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AVXSupport {
    pub previous_avx: bool,
    pub previous_fma3: bool,
}

impl AVXSupport {
    #[inline]
    pub unsafe fn new(allow: bool) -> Self {
        let this = Self {
            previous_avx: CpuFeatures::is_supported(CpuFeature::AVX),
            previous_fma3: CpuFeatures::is_supported(CpuFeature::FMA3),
        };
        if !allow {
            CpuFeatures::set_unsupported(CpuFeature::AVX);
            CpuFeatures::set_unsupported(CpuFeature::FMA3);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.previous_avx {
            CpuFeatures::set_supported(CpuFeature::AVX);
        }
        if self.previous_fma3 {
            CpuFeatures::set_supported(CpuFeature::FMA3);
        }
    }
}

impl rt::Destroy for AVXSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut AVXSupport) { AVXSupport::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest {
    pub base_fixture: TestWithNativeContext,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(SimdCrossCompilerDeterminismTest, base_fixture: TestWithNativeContext);

impl SimdCrossCompilerDeterminismTest {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SimdCrossCompilerDeterminismTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().destroy_base(vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputLocationsImpl<const N: usize> {
    pub _empty: u8,
}

impl<const N: usize> InputLocationsImpl<N> {
    #[inline]
    pub unsafe fn get_input_2(memory: Ptr<Simd128>, value: Simd128) -> array<u8, 19> {
        to_array_19(Ptr::to(&mut [
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *value.bytes().add(0),
            *value.bytes().add(1),
            *value.bytes().add(2),
            *value.bytes().add(3),
            *value.bytes().add(4),
            *value.bytes().add(5),
            *value.bytes().add(6),
            *value.bytes().add(7),
            *value.bytes().add(8),
            *value.bytes().add(9),
            *value.bytes().add(10),
            *value.bytes().add(11),
            *value.bytes().add(12),
            *value.bytes().add(13),
            *value.bytes().add(14),
            *value.bytes().add(15),
        ]))
    }

    #[inline]
    pub unsafe fn get_input<const M: usize>(memory: Ptr<Simd128>, value: Simd128) -> array<u8, 7> {
        // Write the value to memory and emit code to load it from there.
        *memory.add(M).m() = value;
        to_array_7(Ptr::to(&mut [
            EXPR_I32_CONST as u8,
            (M * size_of::<Simd128>()) as u8 & (1u8 << 7).wrapping_sub(1),
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ]))
    }
}

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
    }

    pub unsafe fn test_tern_op_plain(p0: *mut Self, p1: WasmOpcode, p2: array<Simd128, 3>, p3: i32, p4: bool) {
        (*p0).test_tern_op(p1, p2, p3, p4)
    }

    pub unsafe fn test_shuffle_tree_plain(
        p0: *mut Self,
        p1: WasmOpcode,
        p2: WasmOpcode,
        p3: WasmOpcode,
        p4: array<Simd128, 4>,
        p5: array<u8, 16>,
        p6: array<u8, 16>,
        p7: array<u8, 16>,
        p8: array<u8, 16>,
        p9: array<u8, 16>,
        p10: array<u8, 16>,
        p11: i32,
        p12: bool,
    ) {
        (*p0).test_shuffle_tree(p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12)
    }

    pub unsafe fn test32x4_binop_tree_plain(
        p0: *mut Self,
        p1: WasmOpcode,
        p2: WasmOpcode,
        p3: Simd128,
        p4: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    ) {
        (*p0).test32x4_binop_tree(p1, p2, p3, Ptr::new(p4))
    }

    pub unsafe fn test_ext_mul_pairwise_tree_plain(
        p0: *mut Self,
        p1: array<Simd128, 4>,
        p2: FuzzExtMulPairwiseTree,
        p3: i32,
        p4: bool,
    ) {
        (*p0).test_ext_mul_pairwise_tree(p1, p2, p3, p4)
    }

    pub unsafe fn test_halving_add_plain(
        p0: *mut Self,
        p1: WasmOpcode,
        p2: WasmOpcode,
        p3: WasmOpcode,
        p4: WasmOpcode,
        p5: array<Simd128, 2>,
        p6: i32,
        p7: u8,
        p8: i32,
        p9: bool,
    ) {
        (*p0).test_halving_add(p1, p2, p3, p4, p5, p6, p7, p8, p9)
    }

    pub const MAX_PRECONSUMED_LIFTOFF_REGS: i32 = 8;

    #[inline]
    pub unsafe fn get_halving_add_result<const N: usize, const M: usize, const K: usize>(
        &self,
        tier: TestExecutionTier,
        add_opcode: WasmOpcode,
        shift_opcode: WasmOpcode,
        bitwise_opcode: WasmOpcode,
        shifted_bitwise_opcode: WasmOpcode,
        inputs: array<Simd128, 2>,
        shift: i32,
        operand_choices: u8,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<2>: GetInput<N, 0, 0> + GetInput<M, 1, K>,
    {
        rt::object!(runner = CommonWasmRunner0::<()>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        let memory = runner.builder().add_memory_elems::<Simd128>(2, AddressType::I32);
        let lhs = runner.allocate_local(WASM_S128.to_value_type());
        let rhs = runner.allocate_local(WASM_S128.to_value_type());
        rt::object!(SmallVector<u8, 232>, bytecode = <SmallVector<u8, 232>>::construct());
        // DCHECK_LE(preconsumed_liftoff_regs, MAX_PRECONSUMED_LIFTOFF_REGS);
        // DCHECK_IMPLIES(tier != TestExecutionTier::LIFTOFF, preconsumed_liftoff_regs == 0);
        for _ in 0..preconsumed_liftoff_regs {
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::new().bytes().add(0),
                    *Simd128::new().bytes().add(1),
                    *Simd128::new().bytes().add(2),
                    *Simd128::new().bytes().add(3),
                    *Simd128::new().bytes().add(4),
                    *Simd128::new().bytes().add(5),
                    *Simd128::new().bytes().add(6),
                    *Simd128::new().bytes().add(7),
                    *Simd128::new().bytes().add(8),
                    *Simd128::new().bytes().add(9),
                    *Simd128::new().bytes().add(10),
                    *Simd128::new().bytes().add(11),
                    *Simd128::new().bytes().add(12),
                    *Simd128::new().bytes().add(13),
                    *Simd128::new().bytes().add(14),
                    *Simd128::new().bytes().add(15),
                ]),
            );
        }
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<2> as GetInput<N, 0, 0>>::get_input(memory, *inputs.index_mut(0))),
        );
        bytecode.insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, lhs]));
        bytecode.insert_as::<_, Ptr<array<u8, M>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<2> as GetInput<M, 1, K>>::get_input(memory, *inputs.index_mut(1))),
        );
        bytecode.insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, rhs]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
        );
        // Construct a variant of (a & b) + ((a ^ b) >> shift).
        // Bits 0-1 select lhs (0) or rhs (1) for the bitwise and's operands.
        // Bits 2-3 do the same for the shifted bitwise xor's operands.
        // Bit 4 swaps the operands of the add/sub operation.
        let emit_bitwise = move || {
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    EXPR_LOCAL_GET as u8,
                    if (operand_choices & 1) != 0 { rhs } else { lhs },
                    EXPR_LOCAL_GET as u8,
                    if (operand_choices & 2) != 0 { rhs } else { lhs },
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(bitwise_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
        };
        let emit_shift = move || {
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    EXPR_LOCAL_GET as u8,
                    if (operand_choices & 4) != 0 { rhs } else { lhs },
                    EXPR_LOCAL_GET as u8,
                    if (operand_choices & 8) != 0 { rhs } else { lhs },
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(shifted_bitwise_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(shifted_bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                    (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((shift >> 28) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(shift_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(shift_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
        };
        if (operand_choices & 16) != 0 {
            emit_shift();
            emit_bitwise();
        } else {
            emit_bitwise();
            emit_shift();
        }
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(add_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(add_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0,
                0,
            ]),
        );
        bytecode.push_back(EXPR_RETURN as u8);
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 232>>(bytecode).to_vector());
        runner.call();
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn get_tern_op_result<const N: usize, const M: usize, const K: usize, const L: usize, const N2: usize>(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        inputs: array<Simd128, 3>,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<3>: GetInput<N, 0, 0> + GetInput<M, 1, K> + GetInput<L, 2, N2>,
    {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(runner = CommonWasmRunner0::<()>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        let memory = runner.builder().add_memory_elems::<Simd128>(3, AddressType::I32);
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 220>, bytecode = <SmallVector<u8, 220>>::construct());
        // Preconsume some registers.
        // DCHECK_LE(preconsumed_liftoff_regs, MAX_PRECONSUMED_LIFTOFF_REGS);
        // DCHECK_IMPLIES(tier != TestExecutionTier::LIFTOFF, preconsumed_liftoff_regs == 0);
        for _ in 0..preconsumed_liftoff_regs {
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::new().bytes().add(0),
                    *Simd128::new().bytes().add(1),
                    *Simd128::new().bytes().add(2),
                    *Simd128::new().bytes().add(3),
                    *Simd128::new().bytes().add(4),
                    *Simd128::new().bytes().add(5),
                    *Simd128::new().bytes().add(6),
                    *Simd128::new().bytes().add(7),
                    *Simd128::new().bytes().add(8),
                    *Simd128::new().bytes().add(9),
                    *Simd128::new().bytes().add(10),
                    *Simd128::new().bytes().add(11),
                    *Simd128::new().bytes().add(12),
                    *Simd128::new().bytes().add(13),
                    *Simd128::new().bytes().add(14),
                    *Simd128::new().bytes().add(15),
                ]),
            );
        }
        // Push the memory index for the final store.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
        );
        // Load the three inputs.
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<3> as GetInput<N, 0, 0>>::get_input(memory, *inputs.index_mut(0))),
        );
        bytecode.insert_as::<_, Ptr<array<u8, M>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<3> as GetInput<M, 1, K>>::get_input(memory, *inputs.index_mut(1))),
        );
        bytecode.insert_as::<_, Ptr<array<u8, L>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<3> as GetInput<L, 2, N2>>::get_input(memory, *inputs.index_mut(2))),
        );
        // Emit the SIMD operation.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        // Store the result in memory.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0,
                0,
            ]),
        );
        // Explicitly return (ignoring left-over constants pushed above).
        bytecode.push_back(EXPR_RETURN as u8);
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 220>>(bytecode).to_vector());
        // Call Wasm.
        runner.call();
        // Read result from memory.
        *memory.add(0)
    }

    /// Test shuffle patterns.
    #[inline]
    pub unsafe fn get_shuffle_tree_result<
        const N: usize,
        const M: usize,
        const K: usize,
        const L: usize,
        const N2: usize,
    >(
        &self,
        tier: TestExecutionTier,
        binop: WasmOpcode,
        unop: WasmOpcode,
        ternop: WasmOpcode,
        inputs: array<Simd128, 4>,
        shuffle0: array<u8, 16>,
        shuffle1: array<u8, 16>,
        shuffle2: array<u8, 16>,
        shuffle3: array<u8, 16>,
        shuffle4: array<u8, 16>,
        shuffle5: array<u8, 16>,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<M>: GetInput<N, 0, 0> + GetInput<N, 1, K> + GetInput<N, 2, L> + GetInput<N, 3, N2>,
    {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(runner = CommonWasmRunner0::<()>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        let memory = runner.builder().add_memory_elems::<Simd128>(8, AddressType::I32);
        let locals_start = runner.allocate_locals(6, WASM_S128.to_value_type());
        let locals_idx = move |offset: u8| locals_start.wrapping_add(offset);
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 652>, bytecode = <SmallVector<u8, 652>>::construct());
        // Preconsume some registers.
        // DCHECK_LE(preconsumed_liftoff_regs, MAX_PRECONSUMED_LIFTOFF_REGS);
        // DCHECK_IMPLIES(tier != TestExecutionTier::LIFTOFF, preconsumed_liftoff_regs == 0);
        for _ in 0..preconsumed_liftoff_regs {
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::new().bytes().add(0),
                    *Simd128::new().bytes().add(1),
                    *Simd128::new().bytes().add(2),
                    *Simd128::new().bytes().add(3),
                    *Simd128::new().bytes().add(4),
                    *Simd128::new().bytes().add(5),
                    *Simd128::new().bytes().add(6),
                    *Simd128::new().bytes().add(7),
                    *Simd128::new().bytes().add(8),
                    *Simd128::new().bytes().add(9),
                    *Simd128::new().bytes().add(10),
                    *Simd128::new().bytes().add(11),
                    *Simd128::new().bytes().add(12),
                    *Simd128::new().bytes().add(13),
                    *Simd128::new().bytes().add(14),
                    *Simd128::new().bytes().add(15),
                ]),
            );
        }
        // x0 = shuffle(a, b)
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 0, 0>>::get_input(memory, *inputs.index_mut(0))),
        );
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 1, K>>::get_input(memory, *inputs.index_mut(1))),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_with_end(bytecode.end_mut(), shuffle0.begin_mut(), shuffle0.end_mut());
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(0)]));
        // y0 = shuffle(c, d)
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 2, L>>::get_input(memory, *inputs.index_mut(2))),
        );
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 3, N2>>::get_input(memory, *inputs.index_mut(3))),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_with_end(bytecode.end_mut(), shuffle1.begin_mut(), shuffle1.end_mut());
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(1)]));
        let emit_pass_thru = move |left: u8, right: u8| {
            // Add unary, binary, and ternary s128->s128 operations between shuffle
            // levels. When these are pass-through operations, the shuffle reducer's
            // demanded-byte analysis should be able to continue through them.
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(left)]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(unop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(left)]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(right)]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(binop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(right)]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(ternop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(ternop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
        };
        // z0 = shuffle(x0, y0)
        emit_pass_thru(0, 1);
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(1)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_with_end(bytecode.end_mut(), shuffle2.begin_mut(), shuffle2.end_mut());
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(2)]));
        // x1 = shuffle(b, c)
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 1, K>>::get_input(memory, *inputs.index_mut(1))),
        );
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 2, L>>::get_input(memory, *inputs.index_mut(2))),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_with_end(bytecode.end_mut(), shuffle3.begin_mut(), shuffle3.end_mut());
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(3)]));
        // y1 = shuffle(d, a)
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 3, N2>>::get_input(memory, *inputs.index_mut(3))),
        );
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<M> as GetInput<N, 0, 0>>::get_input(memory, *inputs.index_mut(0))),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_with_end(bytecode.end_mut(), shuffle4.begin_mut(), shuffle4.end_mut());
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(4)]));
        // z1 = shuffle(x1, y1)
        emit_pass_thru(3, 4);
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(4)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_with_end(bytecode.end_mut(), shuffle5.begin_mut(), shuffle5.end_mut());
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(5)]));
        // Push the memory index for the final store.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
        );
        // unop(binop(z0, z1));
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(2)]));
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(5)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(binop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(unop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        // Store the result in memory.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0,
                0,
            ]),
        );
        // Explicitly return (ignoring left-over constants pushed above).
        bytecode.push_back(EXPR_RETURN as u8);
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 652>>(bytecode).to_vector());
        // Call Wasm.
        runner.call();
        // Read result from memory.
        *memory.add(0)
    }

    /// To test unary reduces, form the tree of binary ops on lanes that reduce
    /// down to the ReduceOp: (the ReduceOp is never named in the test)
    #[inline]
    pub unsafe fn get32x4_binop_tree_result<const N: usize>(
        &self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) -> i32
    where
        InputLocationsImpl<1>: GetInput<N, 0, 0>,
    {
        // Explanation of how the random code generation works in this fuzzer:
        // n === number_of_nodes_to_use
        // 1 Simd128 input is given. This is extracted into each of its 4 32x4
        // lanes. let nodes = array of said extracts' results. repeat n times:
        //  Pick any two nodes, perform a binop between them.
        //  There is an (nth root of 0.5) chance this is uses `opcode`,
        //  otherwise it uses a random choice from `additional_opcodes`
        //  The result of this binop is also added to the nodes array.
        // The final binop's result is the return value.
        // Each for each node, the value/connection represented there is stored to a
        // local. 2 <= n <= 6, for a range of shapes. This aims to generate the
        // positive case tree a reasonable amount of the time, and to generate very
        // similar looking trees in terms of input lane selection, reusing
        // intermediate results, and different binops interspersed. These
        // differences are applied with independent probabilities, trying to cover
        // many edge cases.

        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(runner = CommonWasmRunner0::<()>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        let memory = runner.builder().add_memory_elems::<Simd128>(1, AddressType::I32);
        // Intermediate and final results, are stored in locals.
        // NB: the indices of our locals are encoded as
        // (locals+0, locals+1, ..., locals+9)
        let locals_start = runner.allocate_locals(10, WASM_I32.to_value_type());
        let locals_idx = move |offset: u8| locals_start.wrapping_add(offset);
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 255>, bytecode = <SmallVector<u8, 255>>::construct());
        // Push the memory index for the final store.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
        );
        for i in 0..4u8 {
            // Load the one input register.
            bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
                bytecode.end_mut(),
                Ptr::to(&mut <InputLocationsImpl<1> as GetInput<N, 0, 0>>::get_input(memory, input)),
            );
            // Extract and store results to locals.
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    i,
                ]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(i)]),
            );
        }
        let mut last_used_local: u8 = 3;
        for op in rt::each(random_binop_ops.begin().__i, random_binop_ops.end().__i) {
            last_used_local = last_used_local.wrapping_add(1);
            let result = last_used_local;
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(op.local_lhs)]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(op.local_rhs)]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[if op.use_positive_opcode { opcode } else { additional_opcode } as u8]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(result)]),
            );
        }
        // Store the result in memory.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(last_used_local)]),
        );
        bytecode.insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_I32_STORE_MEM as u8, 0, 0]));
        // Explicitly return (ignoring left-over constants pushed above).
        bytecode.push_back(EXPR_RETURN as u8);
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 255>>(bytecode).to_vector());
        // Call Wasm.
        runner.call();
        // Read result from memory.
        *memory.cast::<i32>().add(0)
    }

    #[inline]
    pub unsafe fn get_ext_mul_pairwise_tree_result<
        const N: usize,
        const M: usize,
        const K: usize,
        const L: usize,
        const N2: usize,
    >(
        &self,
        tier: TestExecutionTier,
        inputs: array<Simd128, 4>,
        tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<4>: GetInput<N, 0, 0> + GetInput<N, 1, M> + GetInput<K, 2, L> + GetInput<K, 3, N2>,
    {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(runner = CommonWasmRunner0::<()>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        let memory = runner.builder().add_memory_elems::<Simd128>(4, AddressType::I32);
        let locals_start = runner.allocate_locals(7, WASM_S128.to_value_type());
        let locals_idx = move |offset: u8| locals_start.wrapping_add(offset);
        let iteration = runner.allocate_local(WASM_I32.to_value_type());
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 402>, bytecode = <SmallVector<u8, 402>>::construct());
        // Preconsume some registers.
        // DCHECK_LE(preconsumed_liftoff_regs, MAX_PRECONSUMED_LIFTOFF_REGS);
        // DCHECK_IMPLIES(tier != TestExecutionTier::LIFTOFF, preconsumed_liftoff_regs == 0);
        for _ in 0..preconsumed_liftoff_regs {
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    *Simd128::new().bytes().add(0),
                    *Simd128::new().bytes().add(1),
                    *Simd128::new().bytes().add(2),
                    *Simd128::new().bytes().add(3),
                    *Simd128::new().bytes().add(4),
                    *Simd128::new().bytes().add(5),
                    *Simd128::new().bytes().add(6),
                    *Simd128::new().bytes().add(7),
                    *Simd128::new().bytes().add(8),
                    *Simd128::new().bytes().add(9),
                    *Simd128::new().bytes().add(10),
                    *Simd128::new().bytes().add(11),
                    *Simd128::new().bytes().add(12),
                    *Simd128::new().bytes().add(13),
                    *Simd128::new().bytes().add(14),
                    *Simd128::new().bytes().add(15),
                ]),
            );
        }
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<4> as GetInput<N, 0, 0>>::get_input(memory, *inputs.index_mut(0))),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(0)]));
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<4> as GetInput<N, 1, M>>::get_input(memory, *inputs.index_mut(1))),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(1)]));
        bytecode.insert_as::<_, Ptr<array<u8, K>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<4> as GetInput<K, 2, L>>::get_input(memory, *inputs.index_mut(2))),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(2)]));
        bytecode.insert_as::<_, Ptr<array<u8, K>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <InputLocationsImpl<4> as GetInput<K, 3, N2>>::get_input(memory, *inputs.index_mut(3))),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(3)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                *Simd128::new().bytes().add(0),
                *Simd128::new().bytes().add(1),
                *Simd128::new().bytes().add(2),
                *Simd128::new().bytes().add(3),
                *Simd128::new().bytes().add(4),
                *Simd128::new().bytes().add(5),
                *Simd128::new().bytes().add(6),
                *Simd128::new().bytes().add(7),
                *Simd128::new().bytes().add(8),
                *Simd128::new().bytes().add(9),
                *Simd128::new().bytes().add(10),
                *Simd128::new().bytes().add(11),
                *Simd128::new().bytes().add(12),
                *Simd128::new().bytes().add(13),
                *Simd128::new().bytes().add(14),
                *Simd128::new().bytes().add(15),
            ]),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, locals_idx(4)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
        );
        bytecode.insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_SET as u8, iteration]));
        // Push the memory index for the final store.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                EXPR_BLOCK as u8,
                WASM_S128_STATIC.p().value_type_code(),
                EXPR_LOOP as u8,
                VOID_CODE,
            ]),
        );
        // The extmul opcodes, their inputs, and extadd_pairwise opcode are fuzzed.
        let emit_extmul_pairwise = move |op: FuzzExtMulPairwiseOp, local_offset: u8| {
            let shifted_local = move |local: u8| ((local as i32 + local_offset as i32) % 4) as u8;
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(shifted_local(op.local_lhs))]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(shifted_local(op.local_rhs))]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(op.extmul_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(op.extmul_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(op.pairwise_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(op.pairwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
        };
        let emit_extmul_pairwise_tree = move |use_root_add_again: bool, local_offset: u8| {
            emit_extmul_pairwise(tree.left_branch, local_offset);
            emit_extmul_pairwise(tree.right_branch, local_offset);
            bytecode.insert_initializer_list(
                bytecode.end_mut(),
                initializer_list::of(&[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ]),
            );
            if !tree.suppress_final_binop {
                // Sometimes we insert an extra user of the add, so keep it in a local.
                if use_root_add_again {
                    bytecode.insert_initializer_list(
                        bytecode.end_mut(),
                        initializer_list::of(&[EXPR_LOCAL_TEE as u8, locals_idx(5)]),
                    );
                }
                bytecode.insert_initializer_list(
                    bytecode.end_mut(),
                    initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(tree.final_rhs_local)]),
                );
                bytecode.insert_initializer_list(
                    bytecode.end_mut(),
                    initializer_list::of(&[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(tree.final_binop_opcode) as u8 & (1u8 << 7).wrapping_sub(1))
                            | 0x80,
                        ((extract_prefixed_opcode_bytes(tree.final_binop_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    ]),
                );
                // The extra user of the add.
                if use_root_add_again {
                    bytecode.insert_initializer_list(
                        bytecode.end_mut(),
                        initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(5)]),
                    );
                    bytecode.insert_initializer_list(
                        bytecode.end_mut(),
                        initializer_list::of(&[
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(tree.root_add_reuse_binop_opcode) as u8
                                & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(tree.root_add_reuse_binop_opcode) as i32 >> 7)
                                & ((1 << 7) - 1)) as u8,
                        ]),
                    );
                }
            }
        };
        // For the first pairwise add, never add an extra user so it's always
        // chained with the second, only with an add, for a multiply-accumulate.
        emit_extmul_pairwise_tree(false, 0);
        emit_extmul_pairwise_tree(tree.use_root_add_again, 2);
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(4)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_TEE as u8, locals_idx(4)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                iteration,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_TEE as u8,
                iteration,
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_EQ as u8,
                EXPR_BR_IF as u8,
                1,
                EXPR_DROP as u8,
                EXPR_BR as u8,
                0,
                EXPR_END as u8,
                EXPR_UNREACHABLE as u8,
                EXPR_END as u8,
            ]),
        );
        // Horizontally add the lanes.
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_TEE as u8, locals_idx(6)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0,
            ]),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(6)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1,
            ]),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(6)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                2,
            ]),
        );
        bytecode
            .insert_initializer_list(bytecode.end_mut(), initializer_list::of(&[EXPR_LOCAL_GET as u8, locals_idx(6)]));
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                3,
            ]),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[EXPR_I32_ADD as u8, EXPR_I32_ADD as u8, EXPR_I32_ADD as u8]),
        );
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            ]),
        );
        // Store the result in memory.
        bytecode.insert_initializer_list(
            bytecode.end_mut(),
            initializer_list::of(&[
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0,
                0,
            ]),
        );
        // Explicitly return (ignoring left-over constants pushed above).
        bytecode.push_back(EXPR_RETURN as u8);
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.build_vector(vector_of::<_, u8, SmallVector<u8, 402>>(bytecode).to_vector());
        // Call Wasm.
        runner.call();
        // Read result from memory.
        *memory.add(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestVtable {
    pub destroy: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub delete: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub set_up: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub tear_down: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub test_body: unsafe fn(*mut SimdCrossCompilerDeterminismTest),
    pub setup: unsafe fn(*mut SimdCrossCompilerDeterminismTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTABLE: rt::Const<(
    rt::VTableOf<SimdCrossCompilerDeterminismTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimdCrossCompilerDeterminismTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type))
                    .cast::<SimdCrossCompilerDeterminismTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type))
                    .cast::<SimdCrossCompilerDeterminismTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(88).cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(88).cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().tear_down()
            },
        },
    },
));

static SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithNativeContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithNativeContext> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .tear_down()
            },
        },
    },
));
pub static SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTABLE)),
    Ptr::new(rt::table!(SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTABLE, 1)),
]);

impl<const N: i32, const N_2: usize> GetInput<19, N, 0> for InputLocationsImpl<N_2> {
    #[inline(always)]
    unsafe fn get_input(memory: Ptr<Simd128>, value: Simd128) -> array<u8, 19> {
        InputLocationsImpl::<N_2>::get_input_2(memory, value)
    }
}

impl<const N: i32, const N_2: usize, const M: usize> GetInput<7, N, M> for InputLocationsImpl<N_2> {
    #[inline(always)]
    unsafe fn get_input(memory: Ptr<Simd128>, value: Simd128) -> array<u8, 7> {
        InputLocationsImpl::<N_2>::get_input::<M>(memory, value)
    }
}

pub trait GetInput<const N: usize, const PARAM_IDX: i32, const M: usize>: Sized {
    unsafe fn get_input(memory: Ptr<Simd128>, value: Simd128) -> array<u8, N>;
}

#[inline]
pub unsafe fn all_results_equal_i32(results: Vector<i32>) -> bool {
    // DCHECK(!results.empty());
    let first = *results.index(0);
    let equals_first = move |v: i32| v == first;
    all_of(results.begin().add(1), results.end(), equals_first)
}

#[inline]
pub unsafe fn all_results_equal_simd128(results: Vector<Simd128>) -> bool {
    // DCHECK(!results.empty());
    let first = *results.index(0);
    let equals_first = move |v: Simd128| v.eq(first.p());
    all_of(results.begin().add(1), results.end(), equals_first)
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_tern_op(
        &self,
        opcode: WasmOpcode,
        inputs: array<Simd128, 3>,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Remember all values from all configurations.
        // Liftoff does not special-handle SIMD constants, so we only test this
        // one Liftoff mode (but with a dynamic amount of preconsumed registers).
        // Different Turbofan configs, embedding inputs as constants or having
        // dynamic inputs.
        // - all inputs constant
        // - first input constant, rest dynamic
        // - second input constant, rest dynamic
        // - third input constant, rest dynamic
        // - all inputs dynamic
        let mut results: [Simd128; 6] = [
            self.get_tern_op_result::<19, 19, _, 19, _>(
                test_execution_tier::LIFTOFF,
                opcode,
                inputs,
                preconsumed_liftoff_regs,
            ),
            self.get_tern_op_result::<19, 19, _, 19, _>(test_execution_tier::TURBOFAN, opcode, inputs, 0),
            self.get_tern_op_result::<19, 7, 1, 7, 2>(test_execution_tier::TURBOFAN, opcode, inputs, 0),
            self.get_tern_op_result::<19, 7, 1, 19, _>(test_execution_tier::TURBOFAN, opcode, inputs, 0),
            self.get_tern_op_result::<7, 7, 1, 19, _>(test_execution_tier::TURBOFAN, opcode, inputs, 0),
            self.get_tern_op_result::<7, 7, 1, 7, 2>(test_execution_tier::TURBOFAN, opcode, inputs, 0),
        ];
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal_simd128(
                    vector_of_2(results.p()).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_3 = rt::room!(FormatSpecTemplate4<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>);
            rt::temp!(t_2, string);
            let mut t_6 = rt::room!(PrintIteratorRange<Ptr<Simd128>>);
            t.p().construct();
            let a = t
                .live()
                .shl_string({
                    t_3 = FormatSpecTemplate4::<
                        262148,
                        { format_conversion_char_set::V },
                        { format_conversion_char_set::V },
                    >::new(c"Operation %s on inputs %v, %v, %v\n".p());
                    str_format_simd128(
                        t_2.p(),
                        t_3.p(),
                        WasmOpcodes::opcode_name(opcode),
                        inputs.index_mut(0),
                        inputs.index_mut(1),
                        inputs.index_mut(2),
                    );
                    t_2.live()
                })
                .shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0")))
                .shl_3::<Ptr<PrintIteratorRange<Ptr<Simd128>>>, _>({
                    t_6 = print_collection(vector_of_2(results.p()));
                    t_6.p()
                });
            let a_2 = string_view::of(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual<Simd128>(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_4 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    640,
                    t_5.to_basic_string_view()
                )
            );
            t_4.assign(a);
        }
    }
}

#[inline]
pub unsafe fn arbitrary_simd(ret: Ptr<Domain<Simd128>>) {
    // Mapping function.
    // Inverse mapping function, for mapping back initial seeds.
    // Input to the mapping function.
    *ret.m() = {
        let a = ArbitrarySimdClosure { _empty: 0 };
        let a_2 = ArbitrarySimdClosure_2 { _empty: 0 };
        rt::object!(ArbitraryImpl<i32>, t = arbitrary::<i32>());
        rt::object!(
            AggregateOfImplI32ArbitraryImpl,
            t_2 = array_of::<4, ArbitraryImpl<i32>, AggregateOfImplI32ArbitraryImpl, 4>(t)
        );
        rt::object!(ReversibleMapImplArbitrarySimdClosure, t_3 = reversible_map_arbitrary_simd_closure(a, a_2, t_2));
        Domain::<Simd128>::new::<ReversibleMapImplArbitrarySimdClosure, TupleArray<array<i32, 4>>>(t_3.cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitrarySimdClosure {
    pub _empty: u8,
}

impl ArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(&self, bits: array<i32, 4>) -> Simd128 { Simd128::with_val_i32(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitrarySimdClosure_2 {
    pub _empty: u8,
}

impl ArbitrarySimdClosure_2 {
    #[inline]
    pub unsafe fn call(&self, value: Simd128) -> OptionalI32Array {
        OptionalI32Array::from_value(TupleArray::<array<i32, 4>>::from_i32(value.to_i32x4()))
    }
}

pub static TERN_OPS: rt::Const<array<WasmOpcode, 10>> = rt::Const::new(array::<WasmOpcode, 10> {
    __elems: [
        EXPR_S128_SELECT,
        EXPR_F32X4_QFMA,
        EXPR_F32X4_QFMS,
        EXPR_F64X2_QFMA,
        EXPR_F64X2_QFMS,
        EXPR_I8X16_RELAXED_LANE_SELECT,
        EXPR_I16X8_RELAXED_LANE_SELECT,
        EXPR_I32X4_RELAXED_LANE_SELECT,
        EXPR_I64X2_RELAXED_LANE_SELECT,
        EXPR_I32X4_DOT_I8X16_I7X16_ADD_S,
    ],
});

pub static TERN_OP_SEEDS: rt::Const<[TupleWasmOpcodeBoolSimd128; 2]> = rt::Const::new([
    TupleWasmOpcodeBoolSimd128 {
        __base: TupleImplSimd128ArraySimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32X4_QFMS },
            base___tuple_leaf_: __tuple_leaf::<1, array<Simd128, 3>> {
                __value: array::<Simd128, 3> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [2, 0, 192, 127, 2, 0, 192, 127, 2, 0, 192, 127, 2, 0, 192, 127],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [1, 0, 192, 127, 1, 0, 192, 127, 1, 0, 192, 127, 1, 0, 192, 127],
                            },
                        },
                        Simd128 { val: array::<u8, 16> { __elems: [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0] } },
                    ],
                },
            },
            base___tuple_leaf__: __tuple_leaf::<2, i32> { __value: 7 },
            base___tuple_leaf___: __tuple_leaf::<3, bool> { __value: true },
        },
    },
    TupleWasmOpcodeBoolSimd128 {
        __base: TupleImplSimd128ArraySimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F64X2_QFMA },
            base___tuple_leaf_: __tuple_leaf::<1, array<Simd128, 3>> {
                __value: array::<Simd128, 3> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> { __elems: [1, 0, 0, 0, 0, 0, 248, 127, 1, 0, 0, 0, 0, 0, 248, 127] },
                        },
                        Simd128 {
                            val: array::<u8, 16> { __elems: [2, 0, 0, 0, 0, 0, 248, 127, 2, 0, 0, 0, 0, 0, 248, 127] },
                        },
                        Simd128 { val: array::<u8, 16> { __elems: [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0] } },
                    ],
                },
            },
            base___tuple_leaf__: __tuple_leaf::<2, i32> { __value: 7 },
            base___tuple_leaf___: __tuple_leaf::<3, bool> { __value: true },
        },
    },
]);

pub static FUZZTEST_REG_SIMD_CROSS_COMPILER_DETERMINISM_TEST_TEST_TERN_OP: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simd_cross_compiler_determinism_test_test_tern_op() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_9, string);
        rt::temp!(t_10, string);
        rt::temp!(t_3, RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseSimd128WasmOpcode>);
        rt::temp!(t_4, ElementOfImplWasmOpcode);
        rt::temp!(t_6, Domain<Simd128>);
        rt::temp!(t_5, AggregateOfImplSimd128DomainSimd128);
        rt::temp!(t_7, InRangeImpl<i32>);
        rt::temp!(t_8, ArbitraryImplBool);
        rt::temp!(t_2, Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>);
        rt::temp!(t_11, RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>, SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128, ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool, ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, *const CopyableAny) -> TupleWasmOpcodeBoolSimd128>({
            *t.p().m() = string::with_value(c"SimdCrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_9.p().m() = string::with_value(c"TestTernOp".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_9.live();
            *t_10.p().m() = string::with_value(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseSimd128WasmOpcode>(t_3.p(), a, a_2, t_10.live(), 711, rt::MemberFn::new(SimdCrossCompilerDeterminismTest::test_tern_op_plain as unsafe fn(*mut SimdCrossCompilerDeterminismTest, WasmOpcode, array<Simd128, 3>, i32, bool)));
            t_3.live().with_domains_move(t_2.p(), {
                element_of_array(t_4.p(), *TERN_OPS.p());
                t_4.live()
            }, {
                arbitrary_simd(t_6.p());
                array_of::<3, Domain<Simd128>, AggregateOfImplSimd128DomainSimd128, 3>(t_5.p(), t_6.live());
                t_5.live()
            }, {
                in_range(t_7.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                t_7.live()
            }, {
                arbitrary_bool(t_8.p());
                t_8.live()
            });
            t_2.live().with_seeds::<ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool, ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, *const CopyableAny) -> TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode, 4>(t_11.p(), Span::<TupleWasmOpcodeBoolSimd128>::from_wasm_opcode::<2>(TERN_OP_SEEDS.p()));
            t_11.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_halving_add(
        &self,
        add_opcode: WasmOpcode,
        shift_opcode: WasmOpcode,
        bitwise_opcode: WasmOpcode,
        shifted_bitwise_opcode: WasmOpcode,
        inputs: array<Simd128, 2>,
        shift: i32,
        operand_choices: u8,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Liftoff reference.
        // Use both constant folding and mixed input.
        // Dynamic inputs to stop the pattern being constant-folded.
        let mut results: [Simd128; 5] = [
            self.get_halving_add_result::<19, 19, _>(
                test_execution_tier::LIFTOFF,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                preconsumed_liftoff_regs,
            ),
            self.get_halving_add_result::<19, 19, _>(
                test_execution_tier::TURBOFAN,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
            self.get_halving_add_result::<19, 7, 1>(
                test_execution_tier::TURBOFAN,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
            self.get_halving_add_result::<7, 19, _>(
                test_execution_tier::TURBOFAN,
                add_opcode,
                shift_opcode,
                bitwise_opcode,
                shifted_bitwise_opcode,
                inputs,
                shift,
                operand_choices,
                0,
            ),
            self.get_halving_add_result::<7, 7, 1>(
                test_execution_tier::TURBOFAN,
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
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal_simd128(
                    vector_of_2(results.p()).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_3 = rt::room!(FormatSpecTemplate_2<262148, { format_conversion_char_set::V }>);
            rt::temp!(t_2, string);
            let mut t_6 = rt::room!(PrintIteratorRange<Ptr<Simd128>>);
            t.p().construct();
            let a = t.live().shl_string({
                t_3 = FormatSpecTemplate_2::<262148, { format_conversion_char_set::V }>::new(c"HalvingAdd with arithmetic %s, shift %s, bitwise %s, shifted bitwise %s, shift %d, operand_choices %d on inputs %v, %v\n".p());
                str_format_str_str(t_2.p(), t_3.p(), WasmOpcodes::opcode_name(add_opcode), WasmOpcodes::opcode_name(shift_opcode), WasmOpcodes::opcode_name(bitwise_opcode), WasmOpcodes::opcode_name(shifted_bitwise_opcode), shift.p(), operand_choices.p(), inputs.index_mut(0), inputs.index_mut(1));
                t_2.live()
            }).shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0"))).shl_3::<Ptr<PrintIteratorRange<Ptr<Simd128>>>, _>({
                t_6 = print_collection(vector_of_2(results.p()));
                t_6.p()
            });
            let a_2 = string_view::of(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual<Simd128>(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_4 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    758,
                    t_5.to_basic_string_view()
                )
            );
            t_4.assign(a);
        }
    }
}

pub static HALVING_ADD_ARITHMETIC_OPS: rt::Const<array<WasmOpcode, 8>> = rt::Const::new(array::<WasmOpcode, 8> {
    __elems: [
        EXPR_I8X16_ADD,
        EXPR_I8X16_SUB,
        EXPR_I16X8_ADD,
        EXPR_I16X8_SUB,
        EXPR_I32X4_ADD,
        EXPR_I32X4_SUB,
        EXPR_I64X2_ADD,
        EXPR_I64X2_SUB,
    ],
});

pub static HALVING_ADD_SHIFT_OPS: rt::Const<array<u32, 12>> = rt::Const::new(array::<u32, 12> {
    __elems: [
        EXPR_I8X16_SHL,
        EXPR_I8X16_SHR_S,
        EXPR_I8X16_SHR_U,
        EXPR_I16X8_SHL,
        EXPR_I16X8_SHR_S,
        EXPR_I16X8_SHR_U,
        EXPR_I32X4_SHL,
        EXPR_I32X4_SHR_S,
        EXPR_I32X4_SHR_U,
        EXPR_I64X2_SHL,
        EXPR_I64X2_SHR_S,
        EXPR_I64X2_SHR_U,
    ],
});

pub static HALVING_ADD_BITWISE_OPS: rt::Const<array<u32, 3>> =
    rt::Const::new(array::<u32, 3> { __elems: [EXPR_S128_AND, EXPR_S128_OR, EXPR_S128_XOR] });

pub static HALVING_ADD_SEEDS: rt::Const<[TupleWasmOpcodeWasmOpcodeSimd128; 23]> = rt::Const::new([
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 9 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 9 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: -15 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 6 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 17 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 5 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 33 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 26 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: -31 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 25 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I64X2_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I64X2_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 22 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I64X2_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I64X2_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 65 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 21 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_SUB },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_SUB },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 26 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I64X2_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I64X2_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_OR },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_OR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 10 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 2 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 14 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 253, 255, 255, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 0, 0, 128, 255, 255, 255, 127, 255, 255, 255, 255, 0, 0, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 8 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 0, 1, 128, 127, 253, 128, 127, 255, 0, 1, 128, 127, 253],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [128, 127, 255, 255, 0, 127, 128, 0, 128, 127, 255, 255, 0, 127, 128, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 0 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
    TupleWasmOpcodeWasmOpcodeSimd128 {
        __base: TupleImplWasmOpcodeU8Simd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>> {
                __value: array::<Simd128, 2> {
                    __elems: [
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 0, 0, 1, 0, 0, 128, 255, 127, 253, 255],
                            },
                        },
                        Simd128 {
                            val: array::<u8, 16> {
                                __elems: [0, 128, 255, 127, 255, 255, 255, 255, 0, 0, 255, 127, 0, 128, 0, 0],
                            },
                        },
                    ],
                },
            },
            base___tuple_leaf_____: __tuple_leaf::<5, i32> { __value: 1 },
            base___tuple_leaf______: __tuple_leaf::<6, u8> { __value: 31 },
            base___tuple_leaf_______: __tuple_leaf::<7, i32> { __value: 0 },
            base___tuple_leaf________: __tuple_leaf::<8, bool> { __value: true },
        },
    },
]);

pub static FUZZTEST_REG_SIMD_CROSS_COMPILER_DETERMINISM_TEST_TEST_HALVING_ADD: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simd_cross_compiler_determinism_test_test_halving_add() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_16, string);
        rt::temp!(t_17, string);
        rt::temp!(t_3, RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseSimd128Array>);
        rt::temp!(t_4, ElementOfImplWasmOpcode);
        rt::temp!(t_5, ElementOfImplWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, ElementOfImplWasmOpcode);
        rt::temp!(t_9, Domain<Simd128>);
        rt::temp!(t_8, AggregateOfImplSimd128);
        let mut t_18 = rt::room!([i32; 9]);
        rt::temp!(t_11, ElementOfImpl<i32>);
        rt::temp!(t_12, ArbitraryImpl<i32>);
        rt::temp!(t_10, OneOfImplI32);
        rt::temp!(t_13, InRangeImpl<u8>);
        rt::temp!(t_14, InRangeImpl<i32>);
        rt::temp!(t_15, ArbitraryImplBool);
        rt::temp!(t_2, Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>);
        rt::temp!(t_19, RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>, SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128, _, _, _, _, _, _, (), (), _, _, _, _>({
            *t.p().m() = string::with_value(c"SimdCrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_16.p().m() = string::with_value(c"TestHalvingAdd".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_16.live();
            *t_17.p().m() = string::with_value(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseSimd128Array>(t_3.p(), a, a_2, t_17.live(), 852, rt::MemberFn::new(SimdCrossCompilerDeterminismTest::test_halving_add_plain as unsafe fn(*mut SimdCrossCompilerDeterminismTest, WasmOpcode, WasmOpcode, WasmOpcode, WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool)));
            t_3.live().with_domains_move(t_2.p(), {
                element_of_array(t_4.p(), *HALVING_ADD_ARITHMETIC_OPS.p());
                t_4.live()
            }, {
                element_of_array(t_5.p(), *HALVING_ADD_SHIFT_OPS.p());
                t_5.live()
            }, {
                element_of_array(t_6.p(), *HALVING_ADD_BITWISE_OPS.p());
                t_6.live()
            }, {
                element_of_array(t_7.p(), *HALVING_ADD_BITWISE_OPS.p());
                t_7.live()
            }, {
                arbitrary_simd(t_9.p());
                array_of::<2, Domain<Simd128>, AggregateOfImplSimd128, 2>(t_8.p(), t_9.live());
                t_8.live()
            }, {
                t_18 = [1, 9, 17, 33, 65, -7, -15, -31, -63];
                element_of(t_11.p(), initializer_list::<i32>::of(t_18.p().raw()));
                let a_3 = t_11.live();
                arbitrary::<i32>(t_12.p());
                one_of_i32(t_10.p(), a_3, t_12.live());
                t_10.live()
            }, {
                in_range::<u8>(t_13.p(), 0, 31);
                t_13.live()
            }, {
                in_range(t_14.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                t_14.live()
            }, {
                arbitrary_bool(t_15.p());
                t_15.live()
            });
            t_2.live().with_seeds::<(), (), (), (), (), (), (), (), (), (), (), (), AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, 9>(t_19.p(), Span::<TupleWasmOpcodeWasmOpcodeSimd128>::from_wasm_opcode::<23>(HALVING_ADD_SEEDS.p()));
            t_19.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_ext_mul_pairwise_tree(
        &self,
        inputs: array<Simd128, 4>,
        tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Remember all values from all configurations.
        // Liftoff does not special-handle SIMD constants, so we only test this
        // one Liftoff mode (but with a dynamic amount of preconsumed registers).
        // Different Turbofan configs, embedding inputs as constants or having
        // dynamic inputs.
        // - all inputs constant
        // - first two inputs constant, rest dynamic
        // - first two inputs dynamic, rest constant
        // - all inputs dynamic
        let mut results: [Simd128; 5] = [
            self.get_ext_mul_pairwise_tree_result::<19, _, 19, _, _>(
                test_execution_tier::LIFTOFF,
                inputs,
                tree,
                preconsumed_liftoff_regs,
            ),
            self.get_ext_mul_pairwise_tree_result::<19, _, 19, _, _>(test_execution_tier::TURBOFAN, inputs, tree, 0),
            self.get_ext_mul_pairwise_tree_result::<19, _, 7, 2, 3>(test_execution_tier::TURBOFAN, inputs, tree, 0),
            self.get_ext_mul_pairwise_tree_result::<7, 1, 19, _, _>(test_execution_tier::TURBOFAN, inputs, tree, 0),
            self.get_ext_mul_pairwise_tree_result::<7, 1, 7, 2, 3>(test_execution_tier::TURBOFAN, inputs, tree, 0),
        ];
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal_simd128(
                    vector_of_2(results.p()).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_3 = rt::room!(FormatSpecTemplate4<{ format_conversion_char_set::V }, { format_conversion_char_set::V }, { format_conversion_char_set::V }>);
            rt::temp!(t_2, string);
            let mut t_6 = rt::room!(PrintIteratorRange<Ptr<Simd128>>);
            t.p().construct();
            let a = t
                .live()
                .shl_string({
                    t_3 = FormatSpecTemplate4::<
                        { format_conversion_char_set::V },
                        { format_conversion_char_set::V },
                        { format_conversion_char_set::V },
                    >::new(c"ExtMulPairwiseTree pattern on inputs %v, %v, %v, and %v\n".p());
                    str_format_with_4_args(
                        t_2.p(),
                        t_3.p(),
                        inputs.index_mut(0),
                        inputs.index_mut(1),
                        inputs.index_mut(2),
                        inputs.index_mut(3),
                    );
                    t_2.live()
                })
                .shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0")))
                .shl_3::<Ptr<PrintIteratorRange<Ptr<Simd128>>>, _>({
                    t_6 = print_collection(vector_of_2(results.p()));
                    t_6.p()
                });
            let a_2 = string_view::of(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual<Simd128>(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_4 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    904,
                    t_5.to_basic_string_view()
                )
            );
            t_4.assign(a);
        }
    }
}

pub static DOT_I8X16_ADD_REDUCE_TREE: rt::Const<FuzzExtMulPairwiseTree> = rt::Const::new(FuzzExtMulPairwiseTree {
    left_branch: FuzzExtMulPairwiseOp {
        extmul_opcode: EXPR_I16X8_EXT_MUL_LOW_I8X16_S,
        pairwise_opcode: EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
        local_lhs: 0,
        local_rhs: 1,
    },
    right_branch: FuzzExtMulPairwiseOp {
        extmul_opcode: EXPR_I16X8_EXT_MUL_HIGH_I8X16_S,
        pairwise_opcode: EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
        local_lhs: 0,
        local_rhs: 1,
    },
    final_binop_opcode: EXPR_I32X4_ADD,
    final_rhs_local: 2,
    use_root_add_again: false,
    root_add_reuse_binop_opcode: EXPR_I32X4_ADD,
    suppress_final_binop: true,
});

pub static DOT_I8X16_ADD_REDUCE_TREE_WITH_SIDE_USER: rt::Const<FuzzExtMulPairwiseTree> =
    rt::Const::new(FuzzExtMulPairwiseTree {
        left_branch: FuzzExtMulPairwiseOp {
            extmul_opcode: EXPR_I16X8_EXT_MUL_LOW_I8X16_S,
            pairwise_opcode: EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
            local_lhs: 0,
            local_rhs: 1,
        },
        right_branch: FuzzExtMulPairwiseOp {
            extmul_opcode: EXPR_I16X8_EXT_MUL_HIGH_I8X16_S,
            pairwise_opcode: EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
            local_lhs: 0,
            local_rhs: 1,
        },
        final_binop_opcode: EXPR_I32X4_ADD,
        final_rhs_local: 2,
        use_root_add_again: true,
        root_add_reuse_binop_opcode: EXPR_I32X4_ADD,
        suppress_final_binop: false,
    });

#[inline]
pub unsafe fn ext_mul_pairwise_tree(ret: Ptr<Domain<FuzzExtMulPairwiseTree>>) {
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
    // Branch inputs refer to the four initial s128 locals loaded from the
    // fuzzed Simd128 inputs.
    // When the optional final binop is emitted, its RHS is another one of
    // the four original s128 input locals.
    rt::local!(random_tree, MapImplWasmOpcode);
    {
        let a = ExtMulPairwiseTreeClosure { _empty: 0 };
        rt::object!(ElementOfImplWasmOpcode, t = element_of_array::<8>(*EXT_MUL_OPS.p()));
        rt::object!(ElementOfImplWasmOpcode, t_2 = element_of_array::<4>(*EXT_ADD_PAIRWISE_OPS.p()));
        rt::object!(InRangeImpl<u8>, t_3 = in_range::<u8>(0, 3));
        rt::object!(InRangeImpl<u8>, t_4 = in_range::<u8>(0, 3));
        rt::object!(ElementOfImplWasmOpcode, t_5 = element_of_array::<8>(*EXT_MUL_OPS.p()));
        rt::object!(ElementOfImplWasmOpcode, t_6 = element_of_array::<4>(*EXT_ADD_PAIRWISE_OPS.p()));
        rt::object!(InRangeImpl<u8>, t_7 = in_range::<u8>(0, 3));
        rt::object!(InRangeImpl<u8>, t_8 = in_range::<u8>(0, 3));
        rt::object!(ElementOfImplWasmOpcode, t_9 = element_of_array::<11>(*EXT_MUL_PAIRWISE_FINAL_BIN_OPS.p()));
        rt::object!(InRangeImpl<u8>, t_10 = in_range::<u8>(0, 3));
        rt::object!(ArbitraryImplBool, t_11 = arbitrary_bool());
        rt::object!(ElementOfImplWasmOpcode, t_12 = element_of_array::<11>(*EXT_MUL_PAIRWISE_FINAL_BIN_OPS.p()));
        rt::object!(ArbitraryImplBool, t_13 = arbitrary_bool());
        map_wasm_opcode(random_tree, a, t, t_2, t_3, t_4, t_5, t_6, t_7, t_8, t_9, t_10, t_11, t_12, t_13);
    }
    let _random_tree = rt::guard(random_tree);
    // Always include focused dot-product-shaped trees in addition to the fully
    // random tree so shrinking can land on known interesting patterns.
    *ret.m() = {
        rt::object!(
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            t = just::<FuzzExtMulPairwiseTree>(*DOT_I8X16_ADD_REDUCE_TREE.p())
        );
        rt::object!(
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            t_2 = just::<FuzzExtMulPairwiseTree>(*DOT_I8X16_ADD_REDUCE_TREE_WITH_SIDE_USER.p())
        );
        rt::object!(t_3 = MapImplWasmOpcode::construct_copy(random_tree));
        rt::object!(OneOfImplExtMulPairwiseTreeClosure, t_4 = one_of_fuzz_ext_mul_pairwise_tree(t, t_2, t_3));
        Domain::<FuzzExtMulPairwiseTree>::new::<
            OneOfImplExtMulPairwiseTreeClosure,
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        >(t_4.cast())
    };
}

/// ExtMul opcodes cover both input widths, signedness variants, and low/high
/// halves. Pairing these independently with the pairwise-add opcodes below
/// lets the fuzzer exercise a broad set of wasm SIMD shapes.
pub static EXT_MUL_OPS: rt::Const<array<WasmOpcode, 8>> = rt::Const::new(array::<WasmOpcode, 8> {
    __elems: [
        EXPR_I16X8_EXT_MUL_LOW_I8X16_S,
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_S,
        EXPR_I16X8_EXT_MUL_LOW_I8X16_U,
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_U,
        EXPR_I32X4_EXT_MUL_LOW_I16X8_S,
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_S,
        EXPR_I32X4_EXT_MUL_LOW_I16X8_U,
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_U,
    ],
});

/// Pairwise-add opcodes are generated separately from extmul opcodes because
/// this test is interested in compiler determinism across many SIMD trees, not
/// only the hand-written dot-product-shaped trees below.
pub static EXT_ADD_PAIRWISE_OPS: rt::Const<array<u32, 4>> = rt::Const::new(array::<u32, 4> {
    __elems: [
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S,
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U,
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U,
    ],
});

/// After the two extmul/pairwise branches are added together, optionally feed
/// that root through another SIMD binop. All selected opcodes have s128 inputs
/// and s128 results, so they fit the same generated bytecode shape.
pub static EXT_MUL_PAIRWISE_FINAL_BIN_OPS: rt::Const<array<WasmOpcode, 11>> = rt::Const::new(array::<WasmOpcode, 11> {
    __elems: [
        EXPR_S128_AND,
        EXPR_S128_OR,
        EXPR_S128_XOR,
        EXPR_I8X16_ADD,
        EXPR_I8X16_SUB,
        EXPR_I16X8_ADD,
        EXPR_I16X8_SUB,
        EXPR_I32X4_ADD,
        EXPR_I32X4_SUB,
        EXPR_I64X2_ADD,
        EXPR_I64X2_SUB,
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtMulPairwiseTreeClosure {
    pub _empty: u8,
}

impl ExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call(
        &self,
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
        let make_branch = |extmul_opcode: WasmOpcode, pairwise_opcode: WasmOpcode, local_lhs: u8, local_rhs: u8| {
            FuzzExtMulPairwiseOp { extmul_opcode, pairwise_opcode, local_lhs, local_rhs }
        };
        FuzzExtMulPairwiseTree {
            left_branch: make_branch(left_extmul_opcode, left_pairwise_opcode, left_lhs, left_rhs),
            right_branch: make_branch(right_extmul_opcode, right_pairwise_opcode, right_lhs, right_rhs),
            final_binop_opcode,
            final_rhs_local,
            use_root_add_again,
            root_add_reuse_binop_opcode,
            suppress_final_binop,
        }
    }
}

pub static FUZZTEST_REG_SIMD_CROSS_COMPILER_DETERMINISM_TEST_TEST_EXT_MUL_PAIRWISE_TREE: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simd_cross_compiler_determinism_test_test_ext_mul_pairwise_tree() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_8, string);
        rt::temp!(t_9, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseSimd128Simd128>);
        rt::temp!(t_4, Domain<Simd128>);
        rt::temp!(t_3, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_5, Domain<FuzzExtMulPairwiseTree>);
        rt::temp!(t_6, InRangeImpl<i32>);
        rt::temp!(t_7, ArbitraryImplBool);
        rt::temp!(t_10, Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleSimd128ArraySimd128>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithDomainsBase<TupleSimd128ArraySimd128>, SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128, AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128, unsafe fn(*const TypedDomainConcept<TupleSimd128ArraySimd128>, *const CopyableAny) -> TupleSimd128ArraySimd128>({
            *t.p().m() = string::with_value(c"SimdCrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_8.p().m() = string::with_value(c"TestExtMulPairwiseTree".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_8.live();
            *t_9.p().m() = string::with_value(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseSimd128Simd128>(t_2.p(), a, a_2, t_9.live(), 1003, rt::MemberFn::new(SimdCrossCompilerDeterminismTest::test_ext_mul_pairwise_tree_plain as unsafe fn(*mut SimdCrossCompilerDeterminismTest, array<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool)));
            t_2.live().with_domains_move(t_10.p(), {
                arbitrary_simd(t_4.p());
                array_of::<4, Domain<Simd128>, AggregateOfImplSimd128DomainSimd128Domain, 4>(t_3.p(), t_4.live());
                t_3.live()
            }, {
                ext_mul_pairwise_tree(t_5.p());
                t_5.live()
            }, {
                in_range(t_6.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                t_6.live()
            }, {
                arbitrary_bool(t_7.p());
                t_7.live()
            });
            t_10.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_shuffle_tree(
        &self,
        binop: WasmOpcode,
        unop: WasmOpcode,
        ternop: WasmOpcode,
        inputs: array<Simd128, 4>,
        shuffle0: array<u8, 16>,
        shuffle1: array<u8, 16>,
        shuffle2: array<u8, 16>,
        shuffle3: array<u8, 16>,
        shuffle4: array<u8, 16>,
        shuffle5: array<u8, 16>,
        preconsumed_liftoff_regs: i32,
        allow_avx: bool,
    ) {
        let _avx_support = rt::scoped(AVXSupport::new(allow_avx));
        // Remember all values from all configurations.
        // Liftoff does not special-handle SIMD constants, so we only test this
        // one Liftoff mode (but with a dynamic amount of preconsumed registers).
        // Different Turbofan configs, embedding inputs as constants or having
        // dynamic inputs.
        // - input constant
        // - input dynamic
        let mut results: [Simd128; 3] = [
            self.get_shuffle_tree_result::<19, 4, _, _, _>(
                test_execution_tier::LIFTOFF,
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
            self.get_shuffle_tree_result::<19, 4, _, _, _>(
                test_execution_tier::TURBOFAN,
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
            self.get_shuffle_tree_result::<7, 5, 1, 2, 3>(
                test_execution_tier::TURBOFAN,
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
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal_simd128(
                    vector_of_2(results.p()).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_3 = rt::room!(FormatSpecTemplate262148);
            rt::temp!(t_2, string);
            let mut t_6 = rt::room!(PrintIteratorRange<Ptr<Simd128>>);
            t.p().construct();
            let a = t
                .live()
                .shl_string({
                    t_3 = FormatSpecTemplate262148::new(
                        c"Operations: %s, %s, %s\nShuffles: %v, %v, %v, %v, %v and %v\n".p(),
                    );
                    str_format_str_simd128(
                        t_2.p(),
                        t_3.p(),
                        WasmOpcodes::opcode_name(binop),
                        WasmOpcodes::opcode_name(unop),
                        WasmOpcodes::opcode_name(ternop),
                        shuffle0.data_mut().cast(),
                        shuffle1.data_mut().cast(),
                        shuffle2.data_mut().cast(),
                        shuffle3.data_mut().cast(),
                        shuffle4.data_mut().cast(),
                        shuffle5.data_mut().cast(),
                    );
                    t_2.live()
                })
                .shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0")))
                .shl_3::<Ptr<PrintIteratorRange<Ptr<Simd128>>>, _>({
                    t_6 = print_collection(vector_of_2(results.p()));
                    t_6.p()
                });
            let a_2 = string_view::of(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual<Simd128>(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_4 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    1051,
                    t_5.to_basic_string_view()
                )
            );
            t_4.assign(a);
        }
    }
}

pub static BIN_OPS: rt::Const<array<WasmOpcode, 117>> = rt::Const::new(array::<WasmOpcode, 117> {
    __elems: [
        EXPR_I8X16_EQ,
        EXPR_I8X16_NE,
        EXPR_I8X16_LT_S,
        EXPR_I8X16_LT_U,
        EXPR_I8X16_GT_S,
        EXPR_I8X16_GT_U,
        EXPR_I8X16_LE_S,
        EXPR_I8X16_LE_U,
        EXPR_I8X16_GE_S,
        EXPR_I8X16_GE_U,
        EXPR_I16X8_EQ,
        EXPR_I16X8_NE,
        EXPR_I16X8_LT_S,
        EXPR_I16X8_LT_U,
        EXPR_I16X8_GT_S,
        EXPR_I16X8_GT_U,
        EXPR_I16X8_LE_S,
        EXPR_I16X8_LE_U,
        EXPR_I16X8_GE_S,
        EXPR_I16X8_GE_U,
        EXPR_I32X4_EQ,
        EXPR_I32X4_NE,
        EXPR_I32X4_LT_S,
        EXPR_I32X4_LT_U,
        EXPR_I32X4_GT_S,
        EXPR_I32X4_GT_U,
        EXPR_I32X4_LE_S,
        EXPR_I32X4_LE_U,
        EXPR_I32X4_GE_S,
        EXPR_I32X4_GE_U,
        EXPR_F32X4_EQ,
        EXPR_F32X4_NE,
        EXPR_F32X4_LT,
        EXPR_F32X4_GT,
        EXPR_F32X4_LE,
        EXPR_F32X4_GE,
        EXPR_F64X2_EQ,
        EXPR_F64X2_NE,
        EXPR_F64X2_LT,
        EXPR_F64X2_GT,
        EXPR_F64X2_LE,
        EXPR_F64X2_GE,
        EXPR_S128_AND,
        EXPR_S128_AND_NOT,
        EXPR_S128_OR,
        EXPR_S128_XOR,
        EXPR_I8X16_ADD,
        EXPR_I8X16_ADD_SAT_S,
        EXPR_I8X16_ADD_SAT_U,
        EXPR_I8X16_SUB,
        EXPR_I8X16_SUB_SAT_S,
        EXPR_I8X16_SUB_SAT_U,
        EXPR_I8X16_MIN_S,
        EXPR_I8X16_MIN_U,
        EXPR_I8X16_MAX_S,
        EXPR_I8X16_MAX_U,
        EXPR_I8X16_ROUNDING_AVERAGE_U,
        EXPR_I8X16_S_CONVERT_I16X8,
        EXPR_I8X16_U_CONVERT_I16X8,
        EXPR_I16X8_Q15_MUL_R_SAT_S,
        EXPR_I16X8_ADD,
        EXPR_I16X8_ADD_SAT_S,
        EXPR_I16X8_ADD_SAT_U,
        EXPR_I16X8_SUB,
        EXPR_I16X8_SUB_SAT_S,
        EXPR_I16X8_SUB_SAT_U,
        EXPR_I16X8_MUL,
        EXPR_I16X8_MIN_S,
        EXPR_I16X8_MIN_U,
        EXPR_I16X8_MAX_S,
        EXPR_I16X8_MAX_U,
        EXPR_I16X8_ROUNDING_AVERAGE_U,
        EXPR_I16X8_EXT_MUL_LOW_I8X16_S,
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_S,
        EXPR_I16X8_EXT_MUL_LOW_I8X16_U,
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_U,
        EXPR_I16X8_S_CONVERT_I32X4,
        EXPR_I16X8_U_CONVERT_I32X4,
        EXPR_I32X4_ADD,
        EXPR_I32X4_SUB,
        EXPR_I32X4_MUL,
        EXPR_I32X4_MIN_S,
        EXPR_I32X4_MIN_U,
        EXPR_I32X4_MAX_S,
        EXPR_I32X4_MAX_U,
        EXPR_I32X4_DOT_I16X8_S,
        EXPR_I32X4_EXT_MUL_LOW_I16X8_S,
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_S,
        EXPR_I32X4_EXT_MUL_LOW_I16X8_U,
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_U,
        EXPR_I64X2_ADD,
        EXPR_I64X2_SUB,
        EXPR_I64X2_MUL,
        EXPR_I64X2_EQ,
        EXPR_I64X2_NE,
        EXPR_I64X2_LT_S,
        EXPR_I64X2_GT_S,
        EXPR_I64X2_LE_S,
        EXPR_I64X2_GE_S,
        EXPR_I64X2_EXT_MUL_LOW_I32X4_S,
        EXPR_I64X2_EXT_MUL_HIGH_I32X4_S,
        EXPR_I64X2_EXT_MUL_LOW_I32X4_U,
        EXPR_I64X2_EXT_MUL_HIGH_I32X4_U,
        EXPR_F32X4_ADD,
        EXPR_F32X4_SUB,
        EXPR_F32X4_MUL,
        EXPR_F32X4_MIN,
        EXPR_F32X4_MAX,
        EXPR_F32X4_PMIN,
        EXPR_F32X4_PMAX,
        EXPR_F64X2_ADD,
        EXPR_F64X2_SUB,
        EXPR_F64X2_MUL,
        EXPR_F64X2_MIN,
        EXPR_F64X2_MAX,
        EXPR_F64X2_PMIN,
        EXPR_F64X2_PMAX,
    ],
});

pub static UN_OPS: rt::Const<array<WasmOpcode, 50>> = rt::Const::new(array::<WasmOpcode, 50> {
    __elems: [
        EXPR_S128_NOT,
        EXPR_F32X4_DEMOTE_F64X2_ZERO,
        EXPR_F64X2_PROMOTE_LOW_F32X4,
        EXPR_I8X16_ABS,
        EXPR_I8X16_NEG,
        EXPR_I8X16_POPCNT,
        EXPR_F32X4_CEIL,
        EXPR_F32X4_FLOOR,
        EXPR_F32X4_TRUNC,
        EXPR_F32X4_NEAREST_INT,
        EXPR_F64X2_CEIL,
        EXPR_F64X2_FLOOR,
        EXPR_F64X2_TRUNC,
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S,
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U,
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U,
        EXPR_I16X8_ABS,
        EXPR_I16X8_NEG,
        EXPR_I16X8_S_CONVERT_I8X16_LOW,
        EXPR_I16X8_S_CONVERT_I8X16_HIGH,
        EXPR_I16X8_U_CONVERT_I8X16_LOW,
        EXPR_I16X8_U_CONVERT_I8X16_HIGH,
        EXPR_F64X2_NEAREST_INT,
        EXPR_I32X4_ABS,
        EXPR_I32X4_NEG,
        EXPR_I32X4_S_CONVERT_I16X8_LOW,
        EXPR_I32X4_S_CONVERT_I16X8_HIGH,
        EXPR_I32X4_U_CONVERT_I16X8_LOW,
        EXPR_I32X4_U_CONVERT_I16X8_HIGH,
        EXPR_I64X2_S_CONVERT_I32X4_LOW,
        EXPR_I64X2_S_CONVERT_I32X4_HIGH,
        EXPR_I64X2_U_CONVERT_I32X4_LOW,
        EXPR_I64X2_U_CONVERT_I32X4_HIGH,
        EXPR_I64X2_ABS,
        EXPR_I64X2_NEG,
        EXPR_F32X4_ABS,
        EXPR_F32X4_NEG,
        EXPR_F32X4_SQRT,
        EXPR_F64X2_ABS,
        EXPR_F64X2_NEG,
        EXPR_F64X2_SQRT,
        EXPR_I32X4_S_CONVERT_F32X4,
        EXPR_I32X4_U_CONVERT_F32X4,
        EXPR_F32X4_S_CONVERT_I32X4,
        EXPR_F32X4_U_CONVERT_I32X4,
        EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO,
        EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO,
        EXPR_F64X2_CONVERT_LOW_I32X4_S,
        EXPR_F64X2_CONVERT_LOW_I32X4_U,
    ],
});

pub static FUZZTEST_REG_SIMD_CROSS_COMPILER_DETERMINISM_TEST_TEST_SHUFFLE_TREE: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simd_cross_compiler_determinism_test_test_shuffle_tree() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_22, string);
        rt::temp!(t_23, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseU8Array>);
        rt::temp!(t_3, ElementOfImplWasmOpcode);
        rt::temp!(t_4, ElementOfImplWasmOpcode);
        rt::temp!(t_5, ElementOfImplWasmOpcode);
        rt::temp!(t_7, Domain<Simd128>);
        rt::temp!(t_6, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_9, InRangeImpl<u8>);
        rt::temp!(t_8, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_11, InRangeImpl<u8>);
        rt::temp!(t_10, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_13, InRangeImpl<u8>);
        rt::temp!(t_12, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_15, InRangeImpl<u8>);
        rt::temp!(t_14, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_17, InRangeImpl<u8>);
        rt::temp!(t_16, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_19, InRangeImpl<u8>);
        rt::temp!(t_18, AggregateOfImplU8InRangeImplU8);
        rt::temp!(t_20, InRangeImpl<i32>);
        rt::temp!(t_21, ArbitraryImplBool);
        rt::temp!(t_24, Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>, SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128, _, _, _, _, _, _, (), (), _, _, _, _>({
            *t.p().m() = string::with_value(c"SimdCrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_22.p().m() = string::with_value(c"TestShuffleTree".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_22.live();
            *t_23.p().m() = string::with_value(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseU8Array>(t_2.p(), a, a_2, t_23.live(), 1240, rt::MemberFn::new(SimdCrossCompilerDeterminismTest::test_shuffle_tree_plain as unsafe fn(*mut SimdCrossCompilerDeterminismTest, WasmOpcode, WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool)));
            t_2.live().with_domains_move(t_24.p(), {
                element_of_array(t_3.p(), *BIN_OPS.p());
                t_3.live()
            }, {
                element_of_array(t_4.p(), *UN_OPS.p());
                t_4.live()
            }, {
                element_of_array(t_5.p(), *TERN_OPS.p());
                t_5.live()
            }, {
                arbitrary_simd(t_7.p());
                array_of::<4, Domain<Simd128>, AggregateOfImplSimd128DomainSimd128Domain, 4>(t_6.p(), t_7.live());
                t_6.live()
            }, {
                in_range::<u8>(t_9.p(), 0, 31);
                array_of::<16, InRangeImpl<u8>, AggregateOfImplU8InRangeImplU8, 16>(t_8.p(), t_9.live());
                t_8.live()
            }, {
                in_range::<u8>(t_11.p(), 0, 31);
                array_of::<16, InRangeImpl<u8>, AggregateOfImplU8InRangeImplU8, 16>(t_10.p(), t_11.live());
                t_10.live()
            }, {
                in_range::<u8>(t_13.p(), 0, 31);
                array_of::<16, InRangeImpl<u8>, AggregateOfImplU8InRangeImplU8, 16>(t_12.p(), t_13.live());
                t_12.live()
            }, {
                in_range::<u8>(t_15.p(), 0, 31);
                array_of::<16, InRangeImpl<u8>, AggregateOfImplU8InRangeImplU8, 16>(t_14.p(), t_15.live());
                t_14.live()
            }, {
                in_range::<u8>(t_17.p(), 0, 31);
                array_of::<16, InRangeImpl<u8>, AggregateOfImplU8InRangeImplU8, 16>(t_16.p(), t_17.live());
                t_16.live()
            }, {
                in_range::<u8>(t_19.p(), 0, 31);
                array_of::<16, InRangeImpl<u8>, AggregateOfImplU8InRangeImplU8, 16>(t_18.p(), t_19.live());
                t_18.live()
            }, {
                in_range(t_20.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                t_20.live()
            }, {
                arbitrary_bool(t_21.p());
                t_21.live()
            });
            t_24.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test32x4_binop_tree(
        &self,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) {
        // Remember all values from all configurations.
        // Liftoff does not special-handle SIMD constants, so we only test this
        // one Liftoff mode (but with a dynamic amount of preconsumed registers).
        // Different Turbofan configs, embedding inputs as constants or having
        // dynamic inputs.
        // - input constant
        // - input dynamic
        let mut results: [i32; 3] = [
            self.get32x4_binop_tree_result::<19>(
                test_execution_tier::LIFTOFF,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
            self.get32x4_binop_tree_result::<19>(
                test_execution_tier::TURBOFAN,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
            self.get32x4_binop_tree_result::<7>(
                test_execution_tier::TURBOFAN,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
        ];
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal_i32(
                    vector_of_2(results.p()).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_3 = rt::room!(FormatSpecTemplate2<262148, { format_conversion_char_set::V }>);
            rt::temp!(t_2, string);
            let mut t_6 = rt::room!(PrintIteratorRange<Ptr<i32>>);
            t.p().construct();
            let a = t
                .live()
                .shl_string({
                    t_3 = FormatSpecTemplate2::<262148, { format_conversion_char_set::V }>::new(
                        c"Operation %s on input %v\n".p(),
                    );
                    str_format(t_2.p(), t_3.p(), WasmOpcodes::opcode_name(opcode), input.p());
                    t_2.live()
                })
                .shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0")))
                .shl_3::<Ptr<PrintIteratorRange<Ptr<i32>>>, _>({
                    t_6 = print_collection(vector_of_2(results.p()));
                    t_6.p()
                });
            let a_2 = string_view::of(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual<int32_t>(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_4 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    1291,
                    t_5.to_basic_string_view()
                )
            );
            t_4.assign(a);
        }
    }
}

#[inline]
pub unsafe fn arbitrary_binop_structure(ret: Ptr<Domain<FuzzBinopOp>>) {
    // 50% = 0.5 chance to use the positive opcode in 4 cases
    // => 4throot(0.5) = 0.84 chance to use it per case
    *ret.m() = {
        rt::object!(InRangeImpl<i32>, t = in_range::<i32>(0, 6 + 2));
        rt::object!(InRangeImpl<i32>, t_2 = in_range::<i32>(0, 6 + 2));
        let a = ArbitraryBinopStructureClosure { _empty: 0 };
        rt::object!(InRangeImpl<i32>, t_3 = in_range::<i32>(0, 100));
        rt::object!(
            MapImplI32,
            t_4 = map::<
                ArbitraryBinopStructureClosure,
                InRangeImpl<i32>,
                bool,
                tuple_1_2,
                TupleInRangeImpl<InRangeImpl<i32>>,
                VectorBool,
            >(a, t_3)
        );
        rt::object!(MapImplI32InRangeImpl, t_5 = constructor_of_fuzz_binop_op(t, t_2, t_4));
        Domain::<FuzzBinopOp>::new::<MapImplI32InRangeImpl, tuple<i32, i32, tuple_1_2>>(t_5.cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBinopStructureClosure {
    pub _empty: u8,
}

impl ArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn call(&self, p: i32) -> bool { p > 84 }
}

pub static POSITIVE_SCALAR_BIN_OPS: rt::Const<array<u32, 1>> =
    rt::Const::new(array::<u32, 1> { __elems: [EXPR_I32_ADD] });

pub static SCALAR_BIN_OPS: rt::Const<array<u32, 2>> =
    rt::Const::new(array::<u32, 2> { __elems: [EXPR_I32_ADD, EXPR_I32_SUB] });

/// Test a tree of scalar binary operations, on assorted extractlane results.
/// This tests turboshaft machine optimization reductions,
/// such as AddReduce I32x4 (which goes to ADDV on arm64).
pub static FUZZTEST_REG_SIMD_CROSS_COMPILER_DETERMINISM_TEST_TEST32X4_BINOP_TREE: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simd_cross_compiler_determinism_test_test32x4_binop_tree() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_10, string);
        rt::temp!(t_11, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseFuzzBinopOp>);
        rt::temp!(t_3, ElementOfImplWasmOpcode);
        rt::temp!(t_4, ElementOfImplWasmOpcode);
        rt::temp!(t_5, Domain<Simd128>);
        rt::temp!(t_9, Domain<FuzzBinopOp>);
        rt::temp!(t_8, SequenceContainerOfImplFuzzBinopOp);
        rt::temp!(t_7, SequenceContainerOfImplFuzzBinopOp);
        rt::temp!(t_6, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>);
        rt::temp!(t_12, Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, CopyableAny, CopyableAny, unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, BitGenRef), unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, *const CopyableAny)>({
            *t.p().m() = string::with_value(c"SimdCrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_10.p().m() = string::with_value(c"Test32x4BinopTree".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_10.live();
            *t_11.p().m() = string::with_value(c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseFuzzBinopOp>(t_2.p(), a, a_2, t_11.live(), 1319, rt::MemberFn::new(SimdCrossCompilerDeterminismTest::test32x4_binop_tree_plain as unsafe fn(*mut SimdCrossCompilerDeterminismTest, WasmOpcode, WasmOpcode, Simd128, *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>)));
            t_2.live().with_domains_move(t_12.p(), {
                element_of_array(t_3.p(), *POSITIVE_SCALAR_BIN_OPS.p());
                t_3.live()
            }, {
                element_of_array(t_4.p(), *SCALAR_BIN_OPS.p());
                t_4.live()
            }, {
                arbitrary_simd(t_5.p());
                t_5.live()
            }, {
                let a_3 = Closure { _empty: 0 };
                arbitrary_binop_structure(t_9.p());
                domain_core::vector_of::<Domain<FuzzBinopOp>, FuzzBinopOp, list<CopyableAny, allocator<CopyableAny>>, bool, optional_2<bool>>(t_8.p(), t_9.live());
                t_7.p().construct_copy(ContainerOfImplBaseFuzzBinopOp::with_max_size(&*ContainerOfImplBaseFuzzBinopOp::with_min_size(&*t_8.live(), 2), 6));
                filter::<SequenceContainerOfImplFuzzBinopOp, _, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, list<CopyableAny, allocator<CopyableAny>>>(t_6.p(), a_3, t_7.live());
                t_6.live()
            });
            t_12.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn call(&self, ops: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) -> bool {
        for i in 0..ops.size() {
            if ops.index(i).local_lhs as usize > i.wrapping_add(3)
                || ops.index(i).local_rhs as usize > i.wrapping_add(3)
            {
                return false;
            }
        }
        true
    }
}
