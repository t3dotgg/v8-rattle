// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc

use crate::experimental::fuzztests::modules_fuzztest::Construct;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::str_format;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate262148VV, FormatSpecTemplate655355_2, FormatSpecTemplateV, FormatSpecTemplate_2,
};
use crate::lib::absl::strings::str_format::str_format_2;
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::all_of;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::ListCopyableAny;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseI32ArrayTuple, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAny_2, TupleFuzzExtMulPairwiseTreeSimd128,
    TupleI32Array, TupleImplSimd128ArraySimd128, TupleImplWasmOpcodeWasmOpcodeSimd128, TupleLeafSimd128Array1Simd128,
    TupleLeafSimd128Array4Simd128, TupleSimd128ArraySimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeWasmOpcodeSimd128, __tuple_leaf,
};
use crate::lib::vector::{VectorFuzzBinopOpAllocator, VectorFuzzExtMulPairwiseTree};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_array_ref};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::maglev::maglev_graph_builder;
use crate::src::utils::ostreams::{PrintIteratorRange, print_collection};
use crate::src::wasm::value_type::{ValueTypeBase, WASM_I32, WASM_S128, WASM_S128_STATIC};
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
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_3, ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase,
    test_execution_tier,
};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate262148_262148;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{str_format_simd128, str_format_str, str_format_u8};
use crate::test_::unittests::copies::lib::array::{to_array_19, to_array_7};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::regexp::regexp_fuzzer;
use crate::test_::unittests::test_utils::WithInternalIsolateMixinTestWithContext;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, arbitrary_bool, array_of, constructor_of_fuzz_binop_op, element_of_2, element_of_array, filter,
    in_range, just, map, map_ext_mul_pairwise_tree_closure, one_of_2, one_of_fuzz_ext_mul_pairwise_tree,
    reversible_map_arbitrary_simd_closure, vector_of_domain,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterVtable, GoogleTestFixtureAdapterVtable_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplI32ArbitraryImplI32, AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplU8InRangeImpl, AggregateOfImplWasmOpcodeBool,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseFuzzBinopOp, SequenceContainerOfImplFuzzBinopOp,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseArbitrarySimdClosure, DomainBaseConstructorOfClosureMapImplI32,
    DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConceptVtable;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplArbitraryBinopStructureClosure, MapImplI32, MapImplU8, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFuzzExtMulPairwiseTree, OneOfImplI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseFuzzBinopOp, DefaultRegistrationBaseI32, DefaultRegistrationBaseSimd128Simd128,
    DefaultRegistrationBaseSimd128WasmOpcode, DefaultRegistrationBaseU8Array,
    RegistrationSimd128ArrayDefaultRegistrationBase, RegistrationSimd128ArrayRegistrationWithDomainsBase,
    RegistrationWasmOpcodeDefaultRegistrationBaseI32, RegistrationWasmOpcodeDefaultRegistrationBaseSimd128,
    RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeSimd128,
    RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeWasmOpcode,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseI32,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseI32,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseWasmOpcode,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseSimd128,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode, RegistrationWithDomainsBaseFuzzBinopOp,
    RegistrationWithDomainsBaseI32, RegistrationWithDomainsBaseSimd128Simd128,
    RegistrationWithDomainsBaseSimd128WasmOpcode, RegistrationWithDomainsBaseU8Array, RegistrationWithSeedsBase,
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
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).previous_avx {
            CpuFeatures::set_supported(CpuFeature::AVX);
        }
        if (*this).previous_fma3 {
            CpuFeatures::set_supported(CpuFeature::FMA3);
        }
    }
}

impl rt::Destroy for AVXSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut AVXSupport) { AVXSupport::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTest {
    pub base_fixture: WithInternalIsolateMixinTestWithContext,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy_base(
            this as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
            vtt.add(1),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputLocationsImpl<const N: usize> {
    pub _empty: u8,
}

impl<const N: usize> InputLocationsImpl<N> {
    #[inline]
    pub unsafe fn get_input_2(memory: *mut Simd128, value: Simd128) -> array<u8, 19> {
        to_array_19(&mut [
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
    pub unsafe fn get_input<const M: usize>(memory: *mut Simd128, value: Simd128) -> array<u8, 7> {
        // Write the value to memory and emit code to load it from there.
        *memory.add(M) = value;
        to_array_7(&mut [
            EXPR_I32_CONST as u8,
            (M * size_of::<Simd128>()) as u8 & (1u8 << 7).wrapping_sub(1),
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            0,
            0,
        ])
    }
}

impl SimdCrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::construct_base(
            this as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    pub const MAX_PRECONSUMED_LIFTOFF_REGS: i32 = 8;

    #[inline]
    pub unsafe fn get_halving_add_result<const N: usize, const M: usize, const K: usize>(
        this: *mut Self,
        tier: TestExecutionTier,
        add_opcode: WasmOpcode,
        mut shift_opcode: WasmOpcode,
        mut bitwise_opcode: WasmOpcode,
        mut shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array<Simd128, 2>,
        mut shift: i32,
        mut operand_choices: u8,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<2>: GetInput<N, 0, 0> + GetInput<M, 1, K>,
    {
        rt::object!(
            runner = CommonWasmRunner_3::<()>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        let memory = TestingModuleBuilder::add_memory_elems::<Simd128>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            2,
            AddressType::I32,
        );
        let mut lhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
        let mut rhs = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_S128.to_value_type());
        rt::object!(SmallVector<u8, 232>, bytecode = <SmallVector<u8, 232>>::construct_232());
        for _ in 0..preconsumed_liftoff_regs {
            <SmallVector<u8, 232>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 232>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    __size: 19,
                },
            );
        }
        <SmallVector<u8, 232>>::insert_2::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            &<InputLocationsImpl<2> as GetInput<N, 0, 0>>::get_input(
                memory,
                *array::<Simd128, 2>::index(&raw mut inputs, 0),
            ),
        );
        <SmallVector<u8, 232>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            initializer_list::<u8> { __begin: &[EXPR_LOCAL_SET as u8, lhs] as *const [u8; 2] as *const u8, __size: 2 },
        );
        <SmallVector<u8, 232>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            &<InputLocationsImpl<2> as GetInput<M, 1, K>>::get_input(
                memory,
                *array::<Simd128, 2>::index(&raw mut inputs, 1),
            ),
        );
        <SmallVector<u8, 232>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            initializer_list::<u8> { __begin: &[EXPR_LOCAL_SET as u8, rhs] as *const [u8; 2] as *const u8, __size: 2 },
        );
        <SmallVector<u8, 232>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // Construct a variant of (a & b) + ((a ^ b) >> shift).
        // Bits 0-1 select lhs (0) or rhs (1) for the bitwise and's operands.
        // Bits 2-3 do the same for the shifted bitwise xor's operands.
        // Bit 4 swaps the operands of the add/sub operation.
        let emit_bitwise = SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            bitwise_opcode: &raw mut bitwise_opcode,
        };
        let emit_shift = SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure_2 {
            bytecode,
            operand_choices: &raw mut operand_choices,
            rhs: &raw mut rhs,
            lhs: &raw mut lhs,
            shifted_bitwise_opcode: &raw mut shifted_bitwise_opcode,
            shift: &raw mut shift,
            shift_opcode: &raw mut shift_opcode,
        };
        if (operand_choices & 16) != 0 {
            SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure_2::call(&raw const emit_shift);
            SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure::call(&raw const emit_bitwise);
        } else {
            SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure::call(&raw const emit_bitwise);
            SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure_2::call(&raw const emit_shift);
        }
        <SmallVector<u8, 232>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(add_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(add_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 232>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 232>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        <SmallVector<u8, 232>>::push_back_2(bytecode, EXPR_RETURN as u8);
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 232>, u8>(bytecode).to_u8_vector(),
        );
        CommonWasmRunner_3::<()>::call(runner);
        *memory.add(0)
    }

    #[inline]
    pub unsafe fn get_tern_op_result<const N: usize, const M: usize, const K: usize, const L: usize, const N2: usize>(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        mut inputs: array<Simd128, 3>,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<3>: GetInput<N, 0, 0> + GetInput<M, 1, K> + GetInput<L, 2, N2>,
    {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(
            runner = CommonWasmRunner_3::<()>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        let memory = TestingModuleBuilder::add_memory_elems::<Simd128>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            3,
            AddressType::I32,
        );
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 220>, bytecode = <SmallVector<u8, 220>>::construct_220());
        // Preconsume some registers.
        for _ in 0..preconsumed_liftoff_regs {
            <SmallVector<u8, 220>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 220>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    __size: 19,
                },
            );
        }
        // Push the memory index for the final store.
        <SmallVector<u8, 220>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 220>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // Load the three inputs.
        <SmallVector<u8, 220>>::insert_2::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 220>>::end(bytecode),
            &<InputLocationsImpl<3> as GetInput<N, 0, 0>>::get_input(
                memory,
                *array::<Simd128, 3>::index(&raw mut inputs, 0),
            ),
        );
        <SmallVector<u8, 220>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 220>>::end(bytecode),
            &<InputLocationsImpl<3> as GetInput<M, 1, K>>::get_input(
                memory,
                *array::<Simd128, 3>::index(&raw mut inputs, 1),
            ),
        );
        <SmallVector<u8, 220>>::insert_2::<*const array<u8, L>, array<u8, L>>(
            bytecode,
            <SmallVector<u8, 220>>::end(bytecode),
            &<InputLocationsImpl<3> as GetInput<L, 2, N2>>::get_input(
                memory,
                *array::<Simd128, 3>::index(&raw mut inputs, 2),
            ),
        );
        // Emit the SIMD operation.
        <SmallVector<u8, 220>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 220>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        // Store the result in memory.
        <SmallVector<u8, 220>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 220>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        <SmallVector<u8, 220>>::push_back_2(bytecode, EXPR_RETURN as u8);
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 220>, u8>(bytecode).to_u8_vector(),
        );
        // Call Wasm.
        CommonWasmRunner_3::<()>::call(runner);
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
        this: *mut Self,
        tier: TestExecutionTier,
        mut binop: WasmOpcode,
        mut unop: WasmOpcode,
        mut ternop: WasmOpcode,
        mut inputs: array<Simd128, 4>,
        mut shuffle0: array<u8, 16>,
        mut shuffle1: array<u8, 16>,
        mut shuffle2: array<u8, 16>,
        mut shuffle3: array<u8, 16>,
        mut shuffle4: array<u8, 16>,
        mut shuffle5: array<u8, 16>,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<N>: GetInput<M, 0, 0> + GetInput<M, 1, K> + GetInput<M, 2, L> + GetInput<M, 3, N2>,
    {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(
            runner = CommonWasmRunner_3::<()>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        let memory = TestingModuleBuilder::add_memory_elems::<Simd128>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            8,
            AddressType::I32,
        );
        let locals_start = WasmRunnerBase::allocate_locals(runner as *mut WasmRunnerBase, 6, WASM_S128.to_value_type());
        let mut locals_idx = SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>> {
            locals_start,
            _of: std::marker::PhantomData,
        };
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is just big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 652>, bytecode = <SmallVector<u8, 652>>::construct_652());
        // Preconsume some registers.
        for _ in 0..preconsumed_liftoff_regs {
            <SmallVector<u8, 652>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 652>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    __size: 19,
                },
            );
        }
        // x0 = shuffle(a, b)
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 0, 0>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 0),
            ),
        );
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 1, K>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 1),
            ),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_with_end_u8_2(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            array::<u8, 16>::begin(&raw mut shuffle0),
            array::<u8, 16>::end(&raw mut shuffle0),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        0,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // y0 = shuffle(c, d)
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 2, L>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 2),
            ),
        );
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 3, N2>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 3),
            ),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_with_end_u8_2(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            array::<u8, 16>::begin(&raw mut shuffle1),
            array::<u8, 16>::end(&raw mut shuffle1),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        1,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        let emit_pass_thru = SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure_2::<InputLocationsImpl<N>> {
            bytecode,
            locals_idx: &raw mut locals_idx,
            unop: &raw mut unop,
            binop: &raw mut binop,
            ternop: &raw mut ternop,
            _of: std::marker::PhantomData,
        };
        // z0 = shuffle(x0, y0)
        SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure_2::<InputLocationsImpl<N>>::call(
            &raw const emit_pass_thru,
            0,
            1,
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        1,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_with_end_u8_2(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            array::<u8, 16>::begin(&raw mut shuffle2),
            array::<u8, 16>::end(&raw mut shuffle2),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        2,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // x1 = shuffle(b, c)
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 1, K>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 1),
            ),
        );
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 2, L>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 2),
            ),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_with_end_u8_2(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            array::<u8, 16>::begin(&raw mut shuffle3),
            array::<u8, 16>::end(&raw mut shuffle3),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        3,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // y1 = shuffle(d, a)
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 3, N2>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 3),
            ),
        );
        <SmallVector<u8, 652>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            &<InputLocationsImpl<N> as GetInput<M, 0, 0>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 0),
            ),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_with_end_u8_2(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            array::<u8, 16>::begin(&raw mut shuffle4),
            array::<u8, 16>::end(&raw mut shuffle4),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        4,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // z1 = shuffle(x1, y1)
        SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure_2::<InputLocationsImpl<N>>::call(
            &raw const emit_pass_thru,
            3,
            4,
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        4,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I8X16_SHUFFLE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_with_end_u8_2(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            array::<u8, 16>::begin(&raw mut shuffle5),
            array::<u8, 16>::end(&raw mut shuffle5),
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        5,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // Push the memory index for the final store.
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // unop(binop(z0, z1));
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        2,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        &raw const locals_idx,
                        5,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(binop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(unop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        // Store the result in memory.
        <SmallVector<u8, 652>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 652>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        <SmallVector<u8, 652>>::push_back_2(bytecode, EXPR_RETURN as u8);
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 652>, u8>(bytecode).to_u8_vector(),
        );
        // Call Wasm.
        CommonWasmRunner_3::<()>::call(runner);
        // Read result from memory.
        *memory.add(0)
    }

    /// To test unary reduces, form the tree of binary ops on lanes that reduce
    /// down to the ReduceOp: (the ReduceOp is never named in the test)
    #[inline]
    pub unsafe fn get32x4_binop_tree_result<const N: usize>(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: *const VectorFuzzBinopOpAllocator,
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
        rt::object!(
            runner = CommonWasmRunner_3::<()>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        let memory = TestingModuleBuilder::add_memory_elems::<Simd128>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            1,
            AddressType::I32,
        );
        // Intermediate and final results, are stored in locals.
        // NB: the indices of our locals are encoded as
        // (locals+0, locals+1, ..., locals+9)
        let locals_start = WasmRunnerBase::allocate_locals(runner as *mut WasmRunnerBase, 10, WASM_I32.to_value_type());
        let locals_idx = Get32x4BinopTreeResultClosure { locals_start };
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 255>, bytecode = <SmallVector<u8, 255>>::construct_255());
        // Push the memory index for the final store.
        <SmallVector<u8, 255>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 255>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        for i in 0..4u8 {
            // Load the one input register.
            <SmallVector<u8, 255>>::insert_2::<*const array<u8, N>, array<u8, N>>(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                &<InputLocationsImpl<1> as GetInput<N, 0, 0>>::get_input(memory, input),
            );
            // Extract and store results to locals.
            <SmallVector<u8, 255>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1))
                            | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        i,
                    ] as *const [u8; 4] as *const u8,
                    __size: 4,
                },
            );
            <SmallVector<u8, 255>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_SET as u8, Get32x4BinopTreeResultClosure::call(&raw const locals_idx, i)]
                        as *const [u8; 2] as *const u8,
                    __size: 2,
                },
            );
        }
        let mut last_used_local: u8 = 3;
        for op in rt::each(
            VectorFuzzBinopOpAllocator::begin_const(random_binop_ops).__i,
            VectorFuzzBinopOpAllocator::end_const(random_binop_ops).__i,
        ) {
            last_used_local = last_used_local.wrapping_add(1);
            let result = last_used_local;
            <SmallVector<u8, 255>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        Get32x4BinopTreeResultClosure::call(&raw const locals_idx, (*op).local_lhs),
                    ] as *const [u8; 2] as *const u8,
                    __size: 2,
                },
            );
            <SmallVector<u8, 255>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        Get32x4BinopTreeResultClosure::call(&raw const locals_idx, (*op).local_rhs),
                    ] as *const [u8; 2] as *const u8,
                    __size: 2,
                },
            );
            <SmallVector<u8, 255>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[if (*op).use_positive_opcode { opcode } else { additional_opcode } as u8]
                        as *const [u8; 1] as *const u8,
                    __size: 1,
                },
            );
            <SmallVector<u8, 255>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 255>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_SET as u8, Get32x4BinopTreeResultClosure::call(&raw const locals_idx, result)]
                        as *const [u8; 2] as *const u8,
                    __size: 2,
                },
            );
        }
        // Store the result in memory.
        <SmallVector<u8, 255>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 255>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    Get32x4BinopTreeResultClosure::call(&raw const locals_idx, last_used_local),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 255>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 255>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_STORE_MEM as u8, 0, 0] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        <SmallVector<u8, 255>>::push_back_2(bytecode, EXPR_RETURN as u8);
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 255>, u8>(bytecode).to_u8_vector(),
        );
        // Call Wasm.
        CommonWasmRunner_3::<()>::call(runner);
        // Read result from memory.
        *(memory as *mut i32).add(0)
    }

    #[inline]
    pub unsafe fn get_ext_mul_pairwise_tree_result<
        const N: usize,
        const M: usize,
        const K: usize,
        const L: usize,
        const N2: usize,
    >(
        this: *mut Self,
        tier: TestExecutionTier,
        mut inputs: array<Simd128, 4>,
        mut tree: FuzzExtMulPairwiseTree,
        preconsumed_liftoff_regs: i32,
    ) -> Simd128
    where
        InputLocationsImpl<4>: GetInput<N, 0, 0> + GetInput<N, 1, M> + GetInput<K, 2, L> + GetInput<K, 3, N2>,
    {
        // Instantiate a runner with some memory for storing dynamic inputs and the
        // result.
        rt::object!(
            runner = CommonWasmRunner_3::<()>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        let memory = TestingModuleBuilder::add_memory_elems::<Simd128>(
            WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
            4,
            AddressType::I32,
        );
        let locals_start = WasmRunnerBase::allocate_locals(runner as *mut WasmRunnerBase, 7, WASM_S128.to_value_type());
        let mut locals_idx = SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure { locals_start };
        let iteration = WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_I32.to_value_type());
        // Build the bytecode.
        // Note: `kMaxBytecodeSize` is big enough to hold all bytes we generate
        // below across all configuration. If the DCHECK below fails, increase it as
        // necessary.
        rt::object!(SmallVector<u8, 402>, bytecode = <SmallVector<u8, 402>>::construct_402());
        // Preconsume some registers.
        for _ in 0..preconsumed_liftoff_regs {
            <SmallVector<u8, 402>>::insert_initializer_list(
                bytecode,
                <SmallVector<u8, 402>>::end(bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                    __size: 19,
                },
            );
        }
        <SmallVector<u8, 402>>::insert_2::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            &<InputLocationsImpl<4> as GetInput<N, 0, 0>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 0),
            ),
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 0),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_2::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            &<InputLocationsImpl<4> as GetInput<N, 1, M>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 1),
            ),
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 1),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_2::<*const array<u8, K>, array<u8, K>>(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            &<InputLocationsImpl<4> as GetInput<K, 2, L>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 2),
            ),
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 2),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_2::<*const array<u8, K>, array<u8, K>>(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            &<InputLocationsImpl<4> as GetInput<K, 3, N2>>::get_input(
                memory,
                *array::<Simd128, 4>::index(&raw mut inputs, 3),
            ),
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 3),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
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
                __size: 19,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_SET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 4),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_SET as u8, iteration] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // Push the memory index for the final store.
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_BLOCK as u8,
                    ValueTypeBase::value_type_code(WASM_S128_STATIC.p() as *const ValueTypeBase),
                    EXPR_LOOP as u8,
                    VOID_CODE,
                ] as *const [u8; 4] as *const u8,
                __size: 4,
            },
        );
        // The extmul opcodes, their inputs, and extadd_pairwise opcode are fuzzed.
        let mut emit_extmul_pairwise = SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_2 {
            bytecode,
            locals_idx: &raw mut locals_idx,
        };
        let emit_extmul_pairwise_tree = SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_4 {
            emit_extmul_pairwise: &raw mut emit_extmul_pairwise,
            tree: &raw mut tree,
            bytecode,
            locals_idx: &raw mut locals_idx,
        };
        // For the first pairwise add, never add an extra user so it's always
        // chained with the second, only with an add, for a multiply-accumulate.
        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_4::call(
            &raw const emit_extmul_pairwise_tree,
            false,
            0,
        );
        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_4::call(
            &raw const emit_extmul_pairwise_tree,
            tree.use_root_add_again,
            2,
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 4),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_TEE as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 4),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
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
                    1u8,
                    EXPR_DROP as u8,
                    EXPR_BR as u8,
                    0u8,
                    EXPR_END as u8,
                    EXPR_UNREACHABLE as u8,
                    EXPR_END as u8,
                ] as *const [u8; 18] as *const u8,
                __size: 18,
            },
        );
        // Horizontally add the lanes.
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_TEE as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 6),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                ] as *const [u8; 4] as *const u8,
                __size: 4,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 6),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    1,
                ] as *const [u8; 4] as *const u8,
                __size: 4,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 6),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    2,
                ] as *const [u8; 4] as *const u8,
                __size: 4,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(&raw const locals_idx, 6),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_EXTRACT_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    3,
                ] as *const [u8; 4] as *const u8,
                __size: 4,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[EXPR_I32_ADD as u8, EXPR_I32_ADD as u8, EXPR_I32_ADD as u8] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        // Store the result in memory.
        <SmallVector<u8, 402>>::insert_initializer_list(
            bytecode,
            <SmallVector<u8, 402>>::end(bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0,
                    0,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        // Explicitly return (ignoring left-over constants pushed above).
        <SmallVector<u8, 402>>::push_back_2(bytecode, EXPR_RETURN as u8);
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 402>, u8>(bytecode).to_u8_vector(),
        );
        // Call Wasm.
        CommonWasmRunner_3::<()>::call(runner);
        // Read result from memory.
        *memory.add(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure {
    pub bytecode: *mut SmallVector<u8, 232>,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub bitwise_opcode: *mut WasmOpcode,
}

impl SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        <SmallVector<u8, 232>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 232>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    if (*(*this).operand_choices & 1) != 0 { *(*this).rhs } else { *(*this).lhs },
                    EXPR_LOCAL_GET as u8,
                    if (*(*this).operand_choices & 2) != 0 { *(*this).rhs } else { *(*this).lhs },
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(*(*this).bitwise_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(*(*this).bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size: 7,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure_2 {
    pub bytecode: *mut SmallVector<u8, 232>,
    pub operand_choices: *mut u8,
    pub rhs: *mut u8,
    pub lhs: *mut u8,
    pub shifted_bitwise_opcode: *mut WasmOpcode,
    pub shift: *mut i32,
    pub shift_opcode: *mut WasmOpcode,
}

impl SimdCrossCompilerDeterminismTestGetHalvingAddResultClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        <SmallVector<u8, 232>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 232>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    if (*(*this).operand_choices & 4) != 0 { *(*this).rhs } else { *(*this).lhs },
                    EXPR_LOCAL_GET as u8,
                    if (*(*this).operand_choices & 8) != 0 { *(*this).rhs } else { *(*this).lhs },
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(*(*this).shifted_bitwise_opcode) as u8 & (1u8 << 7).wrapping_sub(1))
                        | 0x80,
                    ((extract_prefixed_opcode_bytes(*(*this).shifted_bitwise_opcode) as i32 >> 7) & ((1 << 7) - 1))
                        as u8,
                    EXPR_I32_CONST as u8,
                    ((*(*this).shift & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((*(*this).shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((*(*this).shift >> 28) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(*(*this).shift_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(*(*this).shift_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 16] as *const u8,
                __size: 16,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure<Config> {
    pub locals_start: u8,
    pub _of: std::marker::PhantomData<Config>,
}

impl<const N: usize> SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure<InputLocationsImpl<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure_2<Config> {
    /// Add unary, binary, and ternary s128->s128 operations between shuffle
    /// levels. When these are pass-through operations, the shuffle reducer's
    /// demanded-byte analysis should be able to continue through them.
    pub bytecode: *mut SmallVector<u8, 652>,
    pub locals_idx: *mut SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure<Config>,
    pub unop: *mut WasmOpcode,
    pub binop: *mut WasmOpcode,
    pub ternop: *mut WasmOpcode,
    pub _of: std::marker::PhantomData<Config>,
}

impl<const N: usize> SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure_2<InputLocationsImpl<N>> {
    #[inline]
    pub unsafe fn call(this: *const Self, left: u8, right: u8) {
        // Add unary, binary, and ternary s128->s128 operations between shuffle
        // levels. When these are pass-through operations, the shuffle reducer's
        // demanded-byte analysis should be able to continue through them.
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        (*this).locals_idx,
                        left,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(*(*this).unop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(*(*this).unop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        (*this).locals_idx,
                        left,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        (*this).locals_idx,
                        right,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(*(*this).binop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(*(*this).binop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetShuffleTreeResultClosure::<InputLocationsImpl<N>>::call(
                        (*this).locals_idx,
                        right,
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 652>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 652>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(*(*this).ternop) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(*(*this).ternop) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Get32x4BinopTreeResultClosure {
    pub locals_start: u8,
}

impl Get32x4BinopTreeResultClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure {
    pub locals_start: u8,
}

impl SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: u8) -> u8 { (*this).locals_start.wrapping_add(offset) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_2 {
    pub bytecode: *mut SmallVector<u8, 402>,
    pub locals_idx: *mut SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure,
}

impl SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, op: FuzzExtMulPairwiseOp, local_offset: u8) {
        let shifted_local = SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_3 { local_offset };
        <SmallVector<u8, 402>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 402>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(
                        (*this).locals_idx,
                        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_3::call(
                            &raw const shifted_local,
                            op.local_lhs,
                        ),
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 402>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(
                        (*this).locals_idx,
                        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_3::call(
                            &raw const shifted_local,
                            op.local_rhs,
                        ),
                    ),
                ] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 402>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(op.extmul_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(op.extmul_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 402>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(op.pairwise_opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(op.pairwise_opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_3 {
    pub local_offset: u8,
}

impl SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, local: u8) -> u8 { ((local as i32 + (*this).local_offset as i32) % 4) as u8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_4 {
    pub emit_extmul_pairwise: *mut SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_2,
    pub tree: *mut FuzzExtMulPairwiseTree,
    pub bytecode: *mut SmallVector<u8, 402>,
    pub locals_idx: *mut SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure,
}

impl SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_root_add_again: bool, local_offset: u8) {
        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_2::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).left_branch,
            local_offset,
        );
        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure_2::call(
            (*this).emit_extmul_pairwise,
            (*(*this).tree).right_branch,
            local_offset,
        );
        <SmallVector<u8, 402>>::insert_initializer_list(
            (*this).bytecode,
            <SmallVector<u8, 402>>::end((*this).bytecode),
            initializer_list::<u8> {
                __begin: &[
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_ADD) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 3] as *const u8,
                __size: 3,
            },
        );
        if !(*(*this).tree).suppress_final_binop {
            // Sometimes we insert an extra user of the add, so keep it in a local.
            if use_root_add_again {
                <SmallVector<u8, 402>>::insert_initializer_list(
                    (*this).bytecode,
                    <SmallVector<u8, 402>>::end((*this).bytecode),
                    initializer_list::<u8> {
                        __begin: &[
                            EXPR_LOCAL_TEE as u8,
                            SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(
                                (*this).locals_idx,
                                5,
                            ),
                        ] as *const [u8; 2] as *const u8,
                        __size: 2,
                    },
                );
            }
            <SmallVector<u8, 402>>::insert_initializer_list(
                (*this).bytecode,
                <SmallVector<u8, 402>>::end((*this).bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(
                            (*this).locals_idx,
                            (*(*this).tree).final_rhs_local,
                        ),
                    ] as *const [u8; 2] as *const u8,
                    __size: 2,
                },
            );
            <SmallVector<u8, 402>>::insert_initializer_list(
                (*this).bytecode,
                <SmallVector<u8, 402>>::end((*this).bytecode),
                initializer_list::<u8> {
                    __begin: &[
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes((*(*this).tree).final_binop_opcode) as u8
                            & (1u8 << 7).wrapping_sub(1))
                            | 0x80,
                        ((extract_prefixed_opcode_bytes((*(*this).tree).final_binop_opcode) as i32 >> 7)
                            & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 3] as *const u8,
                    __size: 3,
                },
            );
            // The extra user of the add.
            if use_root_add_again {
                <SmallVector<u8, 402>>::insert_initializer_list(
                    (*this).bytecode,
                    <SmallVector<u8, 402>>::end((*this).bytecode),
                    initializer_list::<u8> {
                        __begin: &[
                            EXPR_LOCAL_GET as u8,
                            SimdCrossCompilerDeterminismTestGetExtMulPairwiseTreeResultClosure::call(
                                (*this).locals_idx,
                                5,
                            ),
                        ] as *const [u8; 2] as *const u8,
                        __size: 2,
                    },
                );
                <SmallVector<u8, 402>>::insert_initializer_list(
                    (*this).bytecode,
                    <SmallVector<u8, 402>>::end((*this).bytecode),
                    initializer_list::<u8> {
                        __begin: &[
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes((*(*this).tree).root_add_reuse_binop_opcode) as u8
                                & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes((*(*this).tree).root_add_reuse_binop_opcode) as i32 >> 7)
                                & ((1 << 7) - 1)) as u8,
                        ] as *const [u8; 3] as *const u8,
                        __size: 3,
                    },
                );
            }
        }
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
        type_info: std::ptr::null(),
        slots: SimdCrossCompilerDeterminismTestVtable {
            destroy: SimdCrossCompilerDeterminismTest::destroy,
            delete: |p0| unsafe {
                SimdCrossCompilerDeterminismTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                SimdCrossCompilerDeterminismTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type))
                        as *mut SimdCrossCompilerDeterminismTest,
                )
            },
            delete: |p0| unsafe {
                SimdCrossCompilerDeterminismTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type))
                        as *mut SimdCrossCompilerDeterminismTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SimdCrossCompilerDeterminismTest, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(
                    (p0 as *mut u8).sub(88)
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    (p0 as *mut u8).sub(88)
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
        },
    },
));

static SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<WithInternalIsolateMixinTestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<WithInternalIsolateMixinTestWithContext> {
            destroy: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                    base_instantiation_type
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
        },
    },
));
pub static SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const SIMD_CROSS_COMPILER_DETERMINISM_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

impl Construct for SimdCrossCompilerDeterminismTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SimdCrossCompilerDeterminismTest::construct(this) }
}

pub trait GetInput<const N: usize, const PARAM_IDX: i32, const M: usize>: Sized {
    unsafe fn get_input(memory: *mut Simd128, value: Simd128) -> array<u8, N>;
}

impl<const N: i32, const N_2: usize> GetInput<19, N, 0> for InputLocationsImpl<N_2> {
    #[inline(always)]
    unsafe fn get_input(memory: *mut Simd128, value: Simd128) -> array<u8, 19> {
        InputLocationsImpl::<N_2>::get_input_2(memory, value)
    }
}

impl<const N: i32, const N_2: usize, const M: usize> GetInput<7, N, M> for InputLocationsImpl<N_2> {
    #[inline(always)]
    unsafe fn get_input(memory: *mut Simd128, value: Simd128) -> array<u8, 7> {
        InputLocationsImpl::<N_2>::get_input::<M>(memory, value)
    }
}

#[inline]
pub unsafe fn all_results_equal<Size: Copy>(results: ConstVector<Size>) -> bool
where
    AllResultsEqualClosure<Size>: Call<Size, bool, 0, (), 0>,
{
    let equals_first = AllResultsEqualClosure::<Size> { first: *results.index(0) };
    all_of::<*const Size, AllResultsEqualClosure<Size>>(results.begin().add(1), results.end(), equals_first)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllResultsEqualClosure<Size> {
    pub first: Size,
}

impl AllResultsEqualClosure<i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: i32) -> bool { v == (*this).first }
}

impl AllResultsEqualClosure<Simd128> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: Simd128) -> bool { Simd128::eq(&raw const v, &raw const (*this).first) }
}

impl Call<i32, bool, 0, (), 0> for AllResultsEqualClosure<i32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: i32) -> bool { AllResultsEqualClosure::<i32>::call(this, v) }
}

impl Call<Simd128, bool, 0, (), 0> for AllResultsEqualClosure<Simd128> {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: Simd128) -> bool { AllResultsEqualClosure::<Simd128>::call(this, v) }
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_tern_op(
        this: *mut Self,
        opcode: WasmOpcode,
        mut inputs: array<Simd128, 3>,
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
            Self::get_tern_op_result::<19, 19, 0, 19, 0>(
                this,
                test_execution_tier::LIFTOFF,
                opcode,
                inputs,
                preconsumed_liftoff_regs,
            ),
            Self::get_tern_op_result::<19, 19, 0, 19, 0>(this, test_execution_tier::TURBOFAN, opcode, inputs, 0),
            Self::get_tern_op_result::<19, 7, 1, 7, 2>(this, test_execution_tier::TURBOFAN, opcode, inputs, 0),
            Self::get_tern_op_result::<19, 7, 1, 19, 0>(this, test_execution_tier::TURBOFAN, opcode, inputs, 0),
            Self::get_tern_op_result::<7, 7, 1, 19, 0>(this, test_execution_tier::TURBOFAN, opcode, inputs, 0),
            Self::get_tern_op_result::<7, 7, 1, 7, 2>(this, test_execution_tier::TURBOFAN, opcode, inputs, 0),
        ];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal::<Simd128>(
                        vector_of_array_ref::<Simd128, 6>(&raw mut results).to_simd128_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_3 = rt::room!(FormatSpecTemplate262148VV);
                    rt::temp!(t_2, basic_string<i8>);
                    let mut t_6 = rt::room!(PrintIteratorRange<*mut Simd128>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut Simd128>, *mut Simd128>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_str(
                                    t_2.p(),
                                    {
                                        t_3 = FormatSpecTemplate262148VV::new(
                                            c"Operation %s on inputs %v, %v, %v\n".as_ptr(),
                                        );
                                        &raw const t_3
                                    },
                                    WasmOpcodes::opcode_name(opcode),
                                    array::<Simd128, 3>::index(&raw mut inputs, 0),
                                    array::<Simd128, 3>::index(&raw mut inputs, 1),
                                    array::<Simd128, 3>::index(&raw mut inputs, 2),
                                );
                                t_2.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_6 = print_collection::<Vector<Simd128>, *mut Simd128, Vector<Simd128>>(
                                vector_of_array_ref::<Simd128, 6>(&raw mut results),
                            );
                            &raw const t_6
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        640,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
        }
    }
}

#[inline]
pub unsafe fn arbitrary_simd(ret: *mut Domain<Simd128>) {
    // Mapping function.
    // Inverse mapping function, for mapping back initial seeds.
    // Input to the mapping function.
    *ret = {
        rt::temp!(t, ArbitraryImpl<i32>);
        rt::temp!(t_2, AggregateOfImplI32ArbitraryImplI32);
        rt::temp!(t_3, ReversibleMapImplArbitrarySimdClosure);
        reversible_map_arbitrary_simd_closure(
            t_3.p(),
            ArbitrarySimdClosure { _empty: 0 },
            ArbitrarySimdClosure_2 { _empty: 0 },
            {
                array_of::<AggregateOfImplI32ArbitraryImplI32, ArbitraryImpl<i32>, 4, 4>(t_2.p(), {
                    arbitrary::<i32>(t.p());
                    t.live()
                });
                t_2.live()
            },
        );
        Domain::<Simd128>::new::<DomainBaseArbitrarySimdClosure, ReversibleMapImplArbitrarySimdClosure>(
            t_3.live() as *mut DomainBaseArbitrarySimdClosure
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitrarySimdClosure {
    pub _empty: u8,
}

impl ArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: array<i32, 4>) -> Simd128 { Simd128::with_val_i32(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitrarySimdClosure_2 {
    pub _empty: u8,
}

impl ArbitrarySimdClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: Simd128) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::from_v_move(TupleI32Array::from_u_2(
            Simd128::to_i32x4(&raw const value),
        ))
    }
}

impl
    maglev_graph_builder::Call<
        *const ArbitrarySimdClosure_2,
        Simd128,
        optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for ArbitrarySimdClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, value: Simd128) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        ArbitrarySimdClosure_2::call(this, value)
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

pub static TERN_OP_SEEDS: rt::Const<[TupleSimd128ArraySimd128; 2]> = rt::Const::new([
    TupleSimd128ArraySimd128 {
        __base: TupleImplSimd128ArraySimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32X4_QFMS },
            base___tuple_leaf_: TupleLeafSimd128Array1Simd128 {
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
    TupleSimd128ArraySimd128 {
        __base: TupleImplSimd128ArraySimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F64X2_QFMA },
            base___tuple_leaf_: TupleLeafSimd128Array1Simd128 {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_3, RegistrationWasmOpcodeDefaultRegistrationBaseI32);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, Domain<Simd128>);
        rt::temp!(t_8, AggregateOfImplSimd128Domain);
        rt::temp!(t_9, InRangeImpl<i32>);
        rt::temp!(t_10, ArbitraryImplBool);
        rt::temp!(t_2, RegistrationWasmOpcodeRegistrationWithDomainsBaseI32);
        rt::temp!(t_11, RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseI32);
        *RegistrationToken::assign_2::<
            SimdCrossCompilerDeterminismTest,
            RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
            TupleSimd128ArraySimd128,
            unsafe fn(*mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                *const CopyableAny,
            ) -> TupleSimd128ArraySimd128,
            AggregateOfImplWasmOpcodeBool,
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeRegistrationWithDomainsBaseI32::with_seeds::<
                TupleSimd128ArraySimd128,
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                    BitGenRef,
                ) -> TupleSimd128ArraySimd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                    *const CopyableAny,
                ) -> TupleSimd128ArraySimd128,
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128Domain,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                ElementOfImplCorpusType,
                TupleCopyableAnyCopyableAny_2,
                i32,
                bool,
                AggregateOfImplWasmOpcodeBool,
                4,
            >(
                t_11.p(),
                {
                    RegistrationWasmOpcodeDefaultRegistrationBaseI32::with_domains_move_simd128(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<
                                SimdCrossCompilerDeterminismTest,
                                DefaultRegistrationBaseSimd128WasmOpcode,
                            >(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_4.p(),
                                        c"TestTernOp".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                711,
                                rt::MemberFn::new(
                                    SimdCrossCompilerDeterminismTest::test_tern_op
                                        as unsafe fn(
                                            *mut SimdCrossCompilerDeterminismTest,
                                            WasmOpcode,
                                            array<Simd128, 3>,
                                            i32,
                                            bool,
                                        ),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            element_of_array::<ElementOfImplWasmOpcode, 10>(t_6.p(), *TERN_OPS.p());
                            t_6.live()
                        },
                        {
                            array_of::<AggregateOfImplSimd128Domain, Domain<Simd128>, 3, 3>(t_8.p(), {
                                arbitrary_simd(t_7.p());
                                t_7.live()
                            });
                            t_8.live()
                        },
                        {
                            in_range::<i32>(t_9.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                            t_9.live()
                        },
                        {
                            arbitrary_bool(t_10.p());
                            t_10.live()
                        },
                    );
                    t_2.live()
                },
                <Span<TupleSimd128ArraySimd128>>::from_wasm_opcode::<2>(TERN_OP_SEEDS.p()),
            );
            t_11.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_halving_add(
        this: *mut Self,
        add_opcode: WasmOpcode,
        shift_opcode: WasmOpcode,
        bitwise_opcode: WasmOpcode,
        shifted_bitwise_opcode: WasmOpcode,
        mut inputs: array<Simd128, 2>,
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
            Self::get_halving_add_result::<19, 19, 0>(
                this,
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
            Self::get_halving_add_result::<19, 19, 0>(
                this,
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
            Self::get_halving_add_result::<19, 7, 1>(
                this,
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
            Self::get_halving_add_result::<7, 19, 0>(
                this,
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
            Self::get_halving_add_result::<7, 7, 1>(
                this,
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal::<Simd128>(
                        vector_of_array_ref::<Simd128, 5>(&raw mut results).to_simd128_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_3 = rt::room!(FormatSpecTemplate655355_2<262148, 524288>);
                    rt::temp!(t_2, basic_string<i8>);
                    let mut t_6 = rt::room!(PrintIteratorRange<*mut Simd128>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut Simd128>, *mut Simd128>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_u8(
                                    t_2.p(),
                                    {
                                        t_3 = FormatSpecTemplate655355_2::<262148, 524288>::new(c"HalvingAdd with arithmetic %s, shift %s, bitwise %s, shifted bitwise %s, shift %d, operand_choices %d on inputs %v, %v\n".as_ptr());
                                        &raw const t_3
                                    },
                                    WasmOpcodes::opcode_name(add_opcode),
                                    WasmOpcodes::opcode_name(shift_opcode),
                                    WasmOpcodes::opcode_name(bitwise_opcode),
                                    WasmOpcodes::opcode_name(shifted_bitwise_opcode),
                                    &raw const shift,
                                    &raw const operand_choices,
                                    array::<Simd128, 2>::index(&raw mut inputs, 0),
                                    array::<Simd128, 2>::index(&raw mut inputs, 1),
                                );
                                t_2.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_6 = print_collection::<Vector<Simd128>, *mut Simd128, Vector<Simd128>>(
                                vector_of_array_ref::<Simd128, 5>(&raw mut results),
                            );
                            &raw const t_6
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        758,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I64X2_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I64X2_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I64X2_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I64X2_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_SUB },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_SUB },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I64X2_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I64X2_SHL },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_OR },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_OR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I32X4_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I32X4_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I8X16_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I8X16_SHR_S },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        __base: TupleImplWasmOpcodeWasmOpcodeSimd128 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_I16X8_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, u32> { __value: EXPR_I16X8_SHR_U },
            base___tuple_leaf__: __tuple_leaf::<2, u32> { __value: EXPR_S128_AND },
            base___tuple_leaf___: __tuple_leaf::<3, u32> { __value: EXPR_S128_XOR },
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128 {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_3, RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, ElementOfImplWasmOpcode);
        rt::temp!(t_8, ElementOfImplWasmOpcode);
        rt::temp!(t_9, ElementOfImplWasmOpcode);
        rt::temp!(t_10, Domain<Simd128>);
        rt::temp!(t_11, AggregateOfImplSimd128DomainSimd128);
        let mut t_12 = rt::room!([i32; 9]);
        rt::temp!(t_14, ElementOfImpl<i32>);
        rt::temp!(t_15, ArbitraryImpl<i32>);
        rt::temp!(t_13, OneOfImplI32);
        rt::temp!(t_16, InRangeImpl<u8>);
        rt::temp!(t_17, InRangeImpl<i32>);
        rt::temp!(t_18, ArbitraryImplBool);
        rt::temp!(t_2, RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode);
        rt::temp!(t_19, RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseWasmOpcode);
        *RegistrationToken::assign_2::<
            SimdCrossCompilerDeterminismTest,
            RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
            TupleWasmOpcodeWasmOpcodeSimd128,
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode::with_seeds::<
                TupleWasmOpcodeWasmOpcodeSimd128,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
                9,
            >(
                t_19.p(),
                {
                    RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeWasmOpcode::with_domains_move_member(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseI32>(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_4.p(),
                                        c"TestHalvingAdd".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                852,
                                rt::MemberFn::new(
                                    SimdCrossCompilerDeterminismTest::test_halving_add
                                        as unsafe fn(
                                            *mut SimdCrossCompilerDeterminismTest,
                                            WasmOpcode,
                                            WasmOpcode,
                                            WasmOpcode,
                                            WasmOpcode,
                                            array<Simd128, 2>,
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
                            element_of_array::<ElementOfImplWasmOpcode, 8>(t_6.p(), *HALVING_ADD_ARITHMETIC_OPS.p());
                            t_6.live()
                        },
                        {
                            element_of_array::<ElementOfImplWasmOpcode, 12>(t_7.p(), *HALVING_ADD_SHIFT_OPS.p());
                            t_7.live()
                        },
                        {
                            element_of_array::<ElementOfImplWasmOpcode, 3>(t_8.p(), *HALVING_ADD_BITWISE_OPS.p());
                            t_8.live()
                        },
                        {
                            element_of_array::<ElementOfImplWasmOpcode, 3>(t_9.p(), *HALVING_ADD_BITWISE_OPS.p());
                            t_9.live()
                        },
                        {
                            array_of::<AggregateOfImplSimd128DomainSimd128, Domain<Simd128>, 2, 2>(t_11.p(), {
                                arbitrary_simd(t_10.p());
                                t_10.live()
                            });
                            t_11.live()
                        },
                        {
                            one_of_2::<ElementOfImpl<i32>, ArbitraryImpl<i32>, ElementOfImplCorpusType>(
                                t_13.p(),
                                {
                                    element_of_2::<i32>(
                                        t_14.p(),
                                        initializer_list::<i32> {
                                            __begin: {
                                                t_12 = [1, 9, 17, 33, 65, -7, -15, -31, -63];
                                                &raw const t_12
                                            } as *const i32,
                                            __size: 9,
                                        },
                                    );
                                    t_14.live()
                                },
                                {
                                    arbitrary::<i32>(t_15.p());
                                    t_15.live()
                                },
                            );
                            t_13.live()
                        },
                        {
                            in_range::<u8>(t_16.p(), 0, 31);
                            t_16.live()
                        },
                        {
                            in_range::<i32>(
                                t_17.p(),
                                0,
                                SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS,
                            );
                            t_17.live()
                        },
                        {
                            arbitrary_bool(t_18.p());
                            t_18.live()
                        },
                    );
                    t_2.live()
                },
                <Span<TupleWasmOpcodeWasmOpcodeSimd128>>::from_wasm_opcode::<23>(HALVING_ADD_SEEDS.p()),
            );
            t_19.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_ext_mul_pairwise_tree(
        this: *mut Self,
        mut inputs: array<Simd128, 4>,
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
            Self::get_ext_mul_pairwise_tree_result::<19, 0, 19, 0, 0>(
                this,
                test_execution_tier::LIFTOFF,
                inputs,
                tree,
                preconsumed_liftoff_regs,
            ),
            Self::get_ext_mul_pairwise_tree_result::<19, 0, 19, 0, 0>(
                this,
                test_execution_tier::TURBOFAN,
                inputs,
                tree,
                0,
            ),
            Self::get_ext_mul_pairwise_tree_result::<19, 0, 7, 2, 3>(
                this,
                test_execution_tier::TURBOFAN,
                inputs,
                tree,
                0,
            ),
            Self::get_ext_mul_pairwise_tree_result::<7, 1, 19, 0, 0>(
                this,
                test_execution_tier::TURBOFAN,
                inputs,
                tree,
                0,
            ),
            Self::get_ext_mul_pairwise_tree_result::<7, 1, 7, 2, 3>(
                this,
                test_execution_tier::TURBOFAN,
                inputs,
                tree,
                0,
            ),
        ];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal::<Simd128>(
                        vector_of_array_ref::<Simd128, 5>(&raw mut results).to_simd128_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_3 = rt::room!(FormatSpecTemplateV);
                    rt::temp!(t_2, basic_string<i8>);
                    let mut t_6 = rt::room!(PrintIteratorRange<*mut Simd128>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut Simd128>, *mut Simd128>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_2::<524288, Simd128, Simd128>(
                                    t_2.p(),
                                    {
                                        t_3 = FormatSpecTemplateV::new(
                                            c"ExtMulPairwiseTree pattern on inputs %v, %v, %v, and %v\n".as_ptr(),
                                        );
                                        &raw const t_3
                                    },
                                    array::<Simd128, 4>::index(&raw mut inputs, 0),
                                    array::<Simd128, 4>::index(&raw mut inputs, 1),
                                    array::<Simd128, 4>::index(&raw mut inputs, 2),
                                    array::<Simd128, 4>::index(&raw mut inputs, 3),
                                );
                                t_2.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_6 = print_collection::<Vector<Simd128>, *mut Simd128, Vector<Simd128>>(
                                vector_of_array_ref::<Simd128, 5>(&raw mut results),
                            );
                            &raw const t_6
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        904,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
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
pub unsafe fn ext_mul_pairwise_tree(ret: *mut Domain<FuzzExtMulPairwiseTree>) {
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
    rt::local!(random_tree, MapImplU8);
    {
        rt::temp!(t, ElementOfImplWasmOpcode);
        rt::temp!(t_2, ElementOfImplWasmOpcode);
        rt::temp!(t_3, InRangeImpl<u8>);
        rt::temp!(t_4, InRangeImpl<u8>);
        rt::temp!(t_5, ElementOfImplWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, InRangeImpl<u8>);
        rt::temp!(t_8, InRangeImpl<u8>);
        rt::temp!(t_9, ElementOfImplWasmOpcode);
        rt::temp!(t_10, InRangeImpl<u8>);
        rt::temp!(t_11, ArbitraryImplBool);
        rt::temp!(t_12, ElementOfImplWasmOpcode);
        rt::temp!(t_13, ArbitraryImplBool);
        map_ext_mul_pairwise_tree_closure(
            random_tree,
            ExtMulPairwiseTreeClosure { _empty: 0 },
            {
                element_of_array::<ElementOfImplWasmOpcode, 8>(t.p(), *EXT_MUL_OPS.p());
                t.live()
            },
            {
                element_of_array::<ElementOfImplWasmOpcode, 4>(t_2.p(), *EXT_ADD_PAIRWISE_OPS.p());
                t_2.live()
            },
            {
                in_range::<u8>(t_3.p(), 0, 3);
                t_3.live()
            },
            {
                in_range::<u8>(t_4.p(), 0, 3);
                t_4.live()
            },
            {
                element_of_array::<ElementOfImplWasmOpcode, 8>(t_5.p(), *EXT_MUL_OPS.p());
                t_5.live()
            },
            {
                element_of_array::<ElementOfImplWasmOpcode, 4>(t_6.p(), *EXT_ADD_PAIRWISE_OPS.p());
                t_6.live()
            },
            {
                in_range::<u8>(t_7.p(), 0, 3);
                t_7.live()
            },
            {
                in_range::<u8>(t_8.p(), 0, 3);
                t_8.live()
            },
            {
                element_of_array::<ElementOfImplWasmOpcode, 11>(t_9.p(), *EXT_MUL_PAIRWISE_FINAL_BIN_OPS.p());
                t_9.live()
            },
            {
                in_range::<u8>(t_10.p(), 0, 3);
                t_10.live()
            },
            {
                arbitrary_bool(t_11.p());
                t_11.live()
            },
            {
                element_of_array::<ElementOfImplWasmOpcode, 11>(t_12.p(), *EXT_MUL_PAIRWISE_FINAL_BIN_OPS.p());
                t_12.live()
            },
            {
                arbitrary_bool(t_13.p());
                t_13.live()
            },
        );
    }
    let _random_tree = rt::guard(random_tree);
    // Always include focused dot-product-shaped trees in addition to the fully
    // random tree so shrinking can land on known interesting patterns.
    *ret = {
        rt::temp!(t, ElementOfImpl<FuzzExtMulPairwiseTree>);
        rt::temp!(t_2, ElementOfImpl<FuzzExtMulPairwiseTree>);
        rt::temp!(t_3, MapImplU8);
        rt::temp!(t_4, OneOfImplFuzzExtMulPairwiseTree);
        one_of_fuzz_ext_mul_pairwise_tree(
            t_4.p(),
            {
                just::<FuzzExtMulPairwiseTree, VectorFuzzExtMulPairwiseTree>(t.p(), *DOT_I8X16_ADD_REDUCE_TREE.p());
                t.live()
            },
            {
                just::<FuzzExtMulPairwiseTree, VectorFuzzExtMulPairwiseTree>(
                    t_2.p(),
                    *DOT_I8X16_ADD_REDUCE_TREE_WITH_SIDE_USER.p(),
                );
                t_2.live()
            },
            {
                MapImplU8::construct_copy(t_3.p(), random_tree);
                t_3.live()
            },
        );
        Domain::<FuzzExtMulPairwiseTree>::new::<
            DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl,
            OneOfImplFuzzExtMulPairwiseTree,
        >(t_4.live() as *mut DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl)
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
        let make_branch = ExtMulPairwiseTreeClosure_2 { _empty: 0 };
        FuzzExtMulPairwiseTree {
            left_branch: ExtMulPairwiseTreeClosure_2::call(
                &raw const make_branch,
                left_extmul_opcode,
                left_pairwise_opcode,
                left_lhs,
                left_rhs,
            ),
            right_branch: ExtMulPairwiseTreeClosure_2::call(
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
pub struct ExtMulPairwiseTreeClosure_2 {
    pub _empty: u8,
}

impl ExtMulPairwiseTreeClosure_2 {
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

pub static FUZZTEST_REG_SIMD_CROSS_COMPILER_DETERMINISM_TEST_TEST_EXT_MUL_PAIRWISE_TREE: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_simd_cross_compiler_determinism_test_test_ext_mul_pairwise_tree() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationSimd128ArrayDefaultRegistrationBase);
        rt::temp!(t_5, Domain<Simd128>);
        rt::temp!(t_6, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_7, Domain<FuzzExtMulPairwiseTree>);
        rt::temp!(t_8, InRangeImpl<i32>);
        rt::temp!(t_9, ArbitraryImplBool);
        rt::temp!(t_10, RegistrationSimd128ArrayRegistrationWithDomainsBase);
        *RegistrationToken::assign_2::<
            SimdCrossCompilerDeterminismTest,
            RegistrationWithDomainsBaseSimd128Simd128,
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                BitGenRef,
            ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                *const CopyableAny,
            ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            AggregateOfImplSimd128DomainSimd128Domain,
            Domain<FuzzExtMulPairwiseTree>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            CopyableAny,
            i32,
            bool,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationSimd128ArrayDefaultRegistrationBase::with_domains_move_fuzz_ext_mul_pairwise_tree(
                t_10.p(),
                {
                    get_registration_with_fixture::<
                        SimdCrossCompilerDeterminismTest,
                        DefaultRegistrationBaseSimd128Simd128,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestExtMulPairwiseTree".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        1003,
                        rt::MemberFn::new(
                            SimdCrossCompilerDeterminismTest::test_ext_mul_pairwise_tree
                                as unsafe fn(
                                    *mut SimdCrossCompilerDeterminismTest,
                                    array<Simd128, 4>,
                                    FuzzExtMulPairwiseTree,
                                    i32,
                                    bool,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    array_of::<AggregateOfImplSimd128DomainSimd128Domain, Domain<Simd128>, 4, 4>(t_6.p(), {
                        arbitrary_simd(t_5.p());
                        t_5.live()
                    });
                    t_6.live()
                },
                {
                    ext_mul_pairwise_tree(t_7.p());
                    t_7.live()
                },
                {
                    in_range::<i32>(t_8.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                    t_8.live()
                },
                {
                    arbitrary_bool(t_9.p());
                    t_9.live()
                },
            );
            t_10.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test_shuffle_tree(
        this: *mut Self,
        binop: WasmOpcode,
        unop: WasmOpcode,
        ternop: WasmOpcode,
        inputs: array<Simd128, 4>,
        mut shuffle0: array<u8, 16>,
        mut shuffle1: array<u8, 16>,
        mut shuffle2: array<u8, 16>,
        mut shuffle3: array<u8, 16>,
        mut shuffle4: array<u8, 16>,
        mut shuffle5: array<u8, 16>,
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
            Self::get_shuffle_tree_result::<4, 19, 0, 0, 0>(
                this,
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
            Self::get_shuffle_tree_result::<4, 19, 0, 0, 0>(
                this,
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
            Self::get_shuffle_tree_result::<5, 7, 1, 2, 3>(
                this,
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal::<Simd128>(
                        vector_of_array_ref::<Simd128, 3>(&raw mut results).to_simd128_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_3 = rt::room!(FormatSpecTemplate262148_262148);
                    rt::temp!(t_2, basic_string<i8>);
                    let mut t_6 = rt::room!(PrintIteratorRange<*mut Simd128>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut Simd128>, *mut Simd128>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_simd128(
                                    t_2.p(),
                                    {
                                        t_3 = FormatSpecTemplate262148_262148::new(
                                            c"Operations: %s, %s, %s\nShuffles: %v, %v, %v, %v, %v and %v\n".as_ptr(),
                                        );
                                        &raw const t_3
                                    },
                                    WasmOpcodes::opcode_name(binop),
                                    WasmOpcodes::opcode_name(unop),
                                    WasmOpcodes::opcode_name(ternop),
                                    array::<u8, 16>::data(&raw mut shuffle0) as *const Simd128,
                                    array::<u8, 16>::data(&raw mut shuffle1) as *const Simd128,
                                    array::<u8, 16>::data(&raw mut shuffle2) as *const Simd128,
                                    array::<u8, 16>::data(&raw mut shuffle3) as *const Simd128,
                                    array::<u8, 16>::data(&raw mut shuffle4) as *const Simd128,
                                    array::<u8, 16>::data(&raw mut shuffle5) as *const Simd128,
                                );
                                t_2.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_6 = print_collection::<Vector<Simd128>, *mut Simd128, Vector<Simd128>>(
                                vector_of_array_ref::<Simd128, 3>(&raw mut results),
                            );
                            &raw const t_6
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        1051,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<Simd128>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeSimd128);
        rt::temp!(t_5, ElementOfImplWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, ElementOfImplWasmOpcode);
        rt::temp!(t_8, Domain<Simd128>);
        rt::temp!(t_9, AggregateOfImplSimd128DomainSimd128Domain);
        rt::temp!(t_10, InRangeImpl<u8>);
        rt::temp!(t_11, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_12, InRangeImpl<u8>);
        rt::temp!(t_13, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_14, InRangeImpl<u8>);
        rt::temp!(t_15, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_16, InRangeImpl<u8>);
        rt::temp!(t_17, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_18, InRangeImpl<u8>);
        rt::temp!(t_19, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_20, InRangeImpl<u8>);
        rt::temp!(t_21, AggregateOfImplU8InRangeImpl);
        rt::temp!(t_22, InRangeImpl<i32>);
        rt::temp!(t_23, ArbitraryImplBool);
        rt::temp!(t_24, RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128);
        *RegistrationToken::assign_2::<
            SimdCrossCompilerDeterminismTest,
            RegistrationWithDomainsBaseU8Array,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeSimd128::with_domains_move_i32_in_range_impl(
                t_24.p(),
                {
                    get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseU8Array>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestShuffleTree".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        1240,
                        rt::MemberFn::new(
                            SimdCrossCompilerDeterminismTest::test_shuffle_tree
                                as unsafe fn(
                                    *mut SimdCrossCompilerDeterminismTest,
                                    WasmOpcode,
                                    WasmOpcode,
                                    WasmOpcode,
                                    array<Simd128, 4>,
                                    array<u8, 16>,
                                    array<u8, 16>,
                                    array<u8, 16>,
                                    array<u8, 16>,
                                    array<u8, 16>,
                                    array<u8, 16>,
                                    i32,
                                    bool,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    element_of_array::<ElementOfImplWasmOpcode, 117>(t_5.p(), *BIN_OPS.p());
                    t_5.live()
                },
                {
                    element_of_array::<ElementOfImplWasmOpcode, 50>(t_6.p(), *UN_OPS.p());
                    t_6.live()
                },
                {
                    element_of_array::<ElementOfImplWasmOpcode, 10>(t_7.p(), *TERN_OPS.p());
                    t_7.live()
                },
                {
                    array_of::<AggregateOfImplSimd128DomainSimd128Domain, Domain<Simd128>, 4, 4>(t_9.p(), {
                        arbitrary_simd(t_8.p());
                        t_8.live()
                    });
                    t_9.live()
                },
                {
                    array_of::<AggregateOfImplU8InRangeImpl, InRangeImpl<u8>, 16, 16>(t_11.p(), {
                        in_range::<u8>(t_10.p(), 0, 31);
                        t_10.live()
                    });
                    t_11.live()
                },
                {
                    array_of::<AggregateOfImplU8InRangeImpl, InRangeImpl<u8>, 16, 16>(t_13.p(), {
                        in_range::<u8>(t_12.p(), 0, 31);
                        t_12.live()
                    });
                    t_13.live()
                },
                {
                    array_of::<AggregateOfImplU8InRangeImpl, InRangeImpl<u8>, 16, 16>(t_15.p(), {
                        in_range::<u8>(t_14.p(), 0, 31);
                        t_14.live()
                    });
                    t_15.live()
                },
                {
                    array_of::<AggregateOfImplU8InRangeImpl, InRangeImpl<u8>, 16, 16>(t_17.p(), {
                        in_range::<u8>(t_16.p(), 0, 31);
                        t_16.live()
                    });
                    t_17.live()
                },
                {
                    array_of::<AggregateOfImplU8InRangeImpl, InRangeImpl<u8>, 16, 16>(t_19.p(), {
                        in_range::<u8>(t_18.p(), 0, 31);
                        t_18.live()
                    });
                    t_19.live()
                },
                {
                    array_of::<AggregateOfImplU8InRangeImpl, InRangeImpl<u8>, 16, 16>(t_21.p(), {
                        in_range::<u8>(t_20.p(), 0, 31);
                        t_20.live()
                    });
                    t_21.live()
                },
                {
                    in_range::<i32>(t_22.p(), 0, SimdCrossCompilerDeterminismTest::MAX_PRECONSUMED_LIFTOFF_REGS);
                    t_22.live()
                },
                {
                    arbitrary_bool(t_23.p());
                    t_23.live()
                },
            );
            t_24.live()
        })
    };
}

impl SimdCrossCompilerDeterminismTest {
    pub unsafe fn test32x4_binop_tree(
        this: *mut Self,
        opcode: WasmOpcode,
        additional_opcode: WasmOpcode,
        input: Simd128,
        random_binop_ops: *mut VectorFuzzBinopOpAllocator,
    ) {
        // Remember all values from all configurations.
        // Liftoff does not special-handle SIMD constants, so we only test this
        // one Liftoff mode (but with a dynamic amount of preconsumed registers).
        // Different Turbofan configs, embedding inputs as constants or having
        // dynamic inputs.
        // - input constant
        // - input dynamic
        let mut results: [i32; 3] = [
            Self::get32x4_binop_tree_result::<19>(
                this,
                test_execution_tier::LIFTOFF,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
            Self::get32x4_binop_tree_result::<19>(
                this,
                test_execution_tier::TURBOFAN,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
            Self::get32x4_binop_tree_result::<7>(
                this,
                test_execution_tier::TURBOFAN,
                opcode,
                additional_opcode,
                input,
                random_binop_ops,
            ),
        ];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal::<i32>(
                        vector_of_array_ref::<i32, 3>(&raw mut results).to_i32_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_3 = rt::room!(FormatSpecTemplate_2<262148, 524288>);
                    rt::temp!(t_2, basic_string<i8>);
                    let mut t_6 = rt::room!(PrintIteratorRange<*mut i32>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut i32>, *mut i32>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format::str_format_str::<524288, Simd128>(
                                    t_2.p(),
                                    {
                                        t_3 = FormatSpecTemplate_2::<262148, 524288>::new(
                                            c"Operation %s on input %v\n".as_ptr(),
                                        );
                                        &raw const t_3
                                    },
                                    WasmOpcodes::opcode_name(opcode),
                                    &raw const input,
                                );
                                t_2.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_6 = print_collection::<Vector<i32>, *mut i32, Vector<i32>>(
                                vector_of_array_ref::<i32, 3>(&raw mut results),
                            );
                            &raw const t_6
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        1291,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual<int32_t>(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
        }
    }
}

#[inline]
pub unsafe fn arbitrary_binop_structure(ret: *mut Domain<FuzzBinopOp>) {
    // 50% = 0.5 chance to use the positive opcode in 4 cases
    // => 4throot(0.5) = 0.84 chance to use it per case
    *ret = {
        rt::temp!(t, InRangeImpl<i32>);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_3, InRangeImpl<i32>);
        rt::temp!(t_4, MapImplI32);
        rt::temp!(t_5, MapImplArbitraryBinopStructureClosure);
        constructor_of_fuzz_binop_op(
            t_5.p(),
            {
                in_range::<i32>(t.p(), 0, 6 + 2);
                t.live()
            },
            {
                in_range::<i32>(t_2.p(), 0, 6 + 2);
                t_2.live()
            },
            {
                map::<ArbitraryBinopStructureClosure, InRangeImpl<i32>, bool, i32, VectorBoolAllocator>(
                    t_4.p(),
                    ArbitraryBinopStructureClosure { _empty: 0 },
                    {
                        in_range::<i32>(t_3.p(), 0, 100);
                        t_3.live()
                    },
                );
                t_4.live()
            },
        );
        Domain::<FuzzBinopOp>::new::<DomainBaseConstructorOfClosureMapImplI32, MapImplArbitraryBinopStructureClosure>(
            t_5.live() as *mut DomainBaseConstructorOfClosureMapImplI32,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBinopStructureClosure {
    pub _empty: u8,
}

impl ArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p: i32) -> bool { p > 84 }
}

impl regexp_fuzzer::Call<i32, bool> for ArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: i32) -> bool { ArbitraryBinopStructureClosure::call(this, p) }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationWasmOpcodeDefaultRegistrationBaseSimd128);
        rt::temp!(t_5, ElementOfImplWasmOpcode);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, Domain<Simd128>);
        rt::temp!(t_8, Domain<FuzzBinopOp>);
        rt::temp!(t_11, SequenceContainerOfImplFuzzBinopOp);
        rt::temp!(t_10, SequenceContainerOfImplFuzzBinopOp);
        rt::temp!(t_9, FilterImpl<VectorFuzzBinopOpAllocator>);
        rt::temp!(t_12, RegistrationWasmOpcodeRegistrationWithDomainsBaseSimd128);
        *RegistrationToken::assign_2::<
            SimdCrossCompilerDeterminismTest,
            RegistrationWithDomainsBaseFuzzBinopOp,
            unsafe fn(
                *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                *mut TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                *const TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                *const CopyableAny,
            ),
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            Domain<Simd128>,
            FilterImpl<VectorFuzzBinopOpAllocator>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            CopyableAny,
            CopyableAny,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeDefaultRegistrationBaseSimd128::with_domains_move_wasm_opcode(
                t_12.p(),
                {
                    get_registration_with_fixture::<SimdCrossCompilerDeterminismTest, DefaultRegistrationBaseFuzzBinopOp>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"SimdCrossCompilerDeterminismTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"Test32x4BinopTree".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        1319,
                        rt::MemberFn::new(
                            SimdCrossCompilerDeterminismTest::test32x4_binop_tree
                                as unsafe fn(
                                    *mut SimdCrossCompilerDeterminismTest,
                                    WasmOpcode,
                                    WasmOpcode,
                                    Simd128,
                                    *mut VectorFuzzBinopOpAllocator,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    element_of_array::<ElementOfImplWasmOpcode, 1>(t_5.p(), *POSITIVE_SCALAR_BIN_OPS.p());
                    t_5.live()
                },
                {
                    element_of_array::<ElementOfImplWasmOpcode, 2>(t_6.p(), *SCALAR_BIN_OPS.p());
                    t_6.live()
                },
                {
                    arbitrary_simd(t_7.p());
                    t_7.live()
                },
                {
                    filter::<VectorFuzzBinopOpAllocator, Closure, SequenceContainerOfImplFuzzBinopOp, ListCopyableAny>(
                        t_9.p(),
                        Closure { _empty: 0 },
                        {
                            SequenceContainerOfImplFuzzBinopOp::construct_copy(
                                t_10.p(),
                                ContainerOfImplBaseFuzzBinopOp::with_max_size(
                                    ContainerOfImplBaseFuzzBinopOp::with_min_size(
                                        {
                                            vector_of_domain::<
                                                FuzzBinopOp,
                                                unsafe fn(
                                                    *mut TypedDomainConceptVtable<FuzzBinopOp>,
                                                    BitGenRef,
                                                )
                                                    -> FuzzBinopOp,
                                                unsafe fn(
                                                    *const TypedDomainConceptVtable<FuzzBinopOp>,
                                                    *const CopyableAny,
                                                )
                                                    -> FuzzBinopOp,
                                                MapImplArbitraryBinopStructureClosure,
                                            >(t_11.p(), {
                                                arbitrary_binop_structure(t_8.p());
                                                t_8.live()
                                            });
                                            t_11.live()
                                        }
                                            as *mut ContainerOfImplBaseFuzzBinopOp,
                                        2,
                                    ) as *mut ContainerOfImplBaseFuzzBinopOp,
                                    6,
                                ),
                            );
                            t_10.live()
                        },
                    );
                    t_9.live()
                },
            );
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
    pub unsafe fn call(this: *const Self, ops: *const VectorFuzzBinopOpAllocator) -> bool {
        for i in 0..VectorFuzzBinopOpAllocator::size(ops) {
            if (*VectorFuzzBinopOpAllocator::index_const(ops, i)).local_lhs as usize > i.wrapping_add(3)
                || (*VectorFuzzBinopOpAllocator::index_const(ops, i)).local_rhs as usize > i.wrapping_add(3)
            {
                return false;
            }
        }
        true
    }
}

impl Call<*const VectorFuzzBinopOpAllocator, bool, 0, (), 0> for Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: *const VectorFuzzBinopOpAllocator) -> bool { Closure::call(this, ops) }
}
