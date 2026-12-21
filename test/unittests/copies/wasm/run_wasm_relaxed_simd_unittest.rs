// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc

use crate::lib::array::array;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::check_eq;
use crate::src::base::memory::write_little_endian_value_ptr;
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::base::vector::{Vector, array_vector};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::WASM_S128;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32X4_SPLAT, EXPR_GLOBAL_SET, EXPR_I32_CONST, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_S128_CONST,
    EXPR_S128_LOAD_MEM, EXPR_S128_STORE_MEM, SIMD_PREFIX, WasmOpcode,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::extract_prefixed_opcode_bytes;
use crate::test_::common::wasm::wasm_run_utils::{TestExecutionTier, test_execution_tier};
use crate::test_::unittests::copies::src::base::numerics::safe_conversions::{checked_cast_i32_f32, checked_cast_u32_f32};
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest;
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::{
    FMOperation, LARGE_N, LARGE_N_2, should_skip_testing_constant,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmRunner, WasmRunner0, WasmRunner4};
use crate::test_::unittests::wasm::wasm_simd_utils::{ExpectedResult, TSSimd256VerifyScope};
use rt::{Place as _, Ptr, Text as _};

/// Fused Multiply-Add performs a * b + c.
pub static QFMA_ARRAY_F64: rt::Const<[FMOperation<f64>; 5]> = rt::Const::new([
    FMOperation::<f64> { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0, unfused_result: 7.0 },
    FMOperation::<f64> {
        a: LARGE_N,
        b: LARGE_N,
        c: f64::NEG_INFINITY,
        fused_result: f64::NEG_INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> {
        a: -1e200,
        b: LARGE_N,
        c: f64::INFINITY,
        fused_result: f64::INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> { a: 2.0, b: 3.0, c: f64::NAN, fused_result: f64::NAN, unfused_result: f64::NAN },
    FMOperation::<f64> {
        a: 2.0,
        b: 3.0,
        c: f64::from_bits(0xFFF8000000000000),
        fused_result: f64::NAN,
        unfused_result: f64::NAN,
    },
]);

pub static QFMA_ARRAY_F32: rt::Const<[FMOperation<f32>; 5]> = rt::Const::new([
    FMOperation::<f32> { a: 2.0, b: 3.0, c: 1.0, fused_result: 7.0, unfused_result: 7.0 },
    FMOperation::<f32> {
        a: LARGE_N_2,
        b: LARGE_N_2,
        c: f32::NEG_INFINITY,
        fused_result: f32::NEG_INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> {
        a: -1e20,
        b: LARGE_N_2,
        c: f32::INFINITY,
        fused_result: f32::INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> { a: 2.0, b: 3.0, c: f32::NAN, fused_result: f32::NAN, unfused_result: f32::NAN },
    FMOperation::<f32> {
        a: 2.0,
        b: 3.0,
        c: f32::from_bits(0xFFC00000),
        fused_result: f32::NAN,
        unfused_result: f32::NAN,
    },
]);

#[inline]
pub unsafe fn qfma_vector_f64() -> Vector<FMOperation<f64>> { array_vector::<_, 5>(QFMA_ARRAY_F64.p()) }

#[inline]
pub unsafe fn qfma_vector_f32() -> Vector<FMOperation<f32>> { array_vector::<_, 5>(QFMA_ARRAY_F32.p()) }

/// Fused Multiply-Subtract performs -(a * b) + c.
pub static QFMS_ARRAY_F64: rt::Const<[FMOperation<f64>; 5]> = rt::Const::new([
    FMOperation::<f64> { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0, unfused_result: -5.0 },
    FMOperation::<f64> {
        a: LARGE_N,
        b: LARGE_N,
        c: f64::INFINITY,
        fused_result: f64::INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> {
        a: -1e200,
        b: LARGE_N,
        c: f64::NEG_INFINITY,
        fused_result: f64::NEG_INFINITY,
        unfused_result: f64::NAN,
    },
    FMOperation::<f64> { a: 2.0, b: 3.0, c: f64::NAN, fused_result: f64::NAN, unfused_result: f64::NAN },
    FMOperation::<f64> {
        a: 2.0,
        b: 3.0,
        c: f64::from_bits(0xFFF8000000000000),
        fused_result: f64::NAN,
        unfused_result: f64::NAN,
    },
]);

pub static QFMS_ARRAY_F32: rt::Const<[FMOperation<f32>; 5]> = rt::Const::new([
    FMOperation::<f32> { a: 2.0, b: 3.0, c: 1.0, fused_result: -5.0, unfused_result: -5.0 },
    FMOperation::<f32> {
        a: LARGE_N_2,
        b: LARGE_N_2,
        c: f32::INFINITY,
        fused_result: f32::INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> {
        a: -1e20,
        b: LARGE_N_2,
        c: f32::NEG_INFINITY,
        fused_result: f32::NEG_INFINITY,
        unfused_result: f32::NAN,
    },
    FMOperation::<f32> { a: 2.0, b: 3.0, c: f32::NAN, fused_result: f32::NAN, unfused_result: f32::NAN },
    FMOperation::<f32> {
        a: 2.0,
        b: 3.0,
        c: f32::from_bits(0xFFC00000),
        fused_result: f32::NAN,
        unfused_result: f32::NAN,
    },
]);

#[inline]
pub unsafe fn qfms_vector_f64() -> Vector<FMOperation<f64>> { array_vector::<_, 5>(QFMS_ARRAY_F64.p()) }

#[inline]
pub unsafe fn qfms_vector_f32() -> Vector<FMOperation<f32>> { array_vector::<_, 5>(QFMS_ARRAY_F32.p()) }

/// Helper to convert an array of T into an array of uint8_t to be used a v128
/// constants.
pub unsafe fn as_uint8(src: Ptr<u8>) -> array<u8, 16> {
    rt::local!(arr, array<u8, 16>);
    for i in 0..16usize {
        write_little_endian_value_ptr(arr.index_mut(0).add(i), *src.add(i));
    }
    *arr
}

pub unsafe fn relaxed_lane_select_test_u8(
    execution_tier: TestExecutionTier,
    v1: Ptr<u8>,
    v2: Ptr<u8>,
    s: Ptr<u8>,
    expected: Ptr<u8>,
    laneselect: WasmOpcode,
) {
    let lhs = as_uint8(v1);
    let rhs = as_uint8(v2);
    let mask = as_uint8(s);
    rt::object!(r = WasmRunner0::<i32>::construct(execution_tier));
    let dst = r.builder().add_global(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *lhs.index_mut(0),
        *lhs.index_mut(1),
        *lhs.index_mut(2),
        *lhs.index_mut(3),
        *lhs.index_mut(4),
        *lhs.index_mut(5),
        *lhs.index_mut(6),
        *lhs.index_mut(7),
        *lhs.index_mut(8),
        *lhs.index_mut(9),
        *lhs.index_mut(10),
        *lhs.index_mut(11),
        *lhs.index_mut(12),
        *lhs.index_mut(13),
        *lhs.index_mut(14),
        *lhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *rhs.index_mut(0),
        *rhs.index_mut(1),
        *rhs.index_mut(2),
        *rhs.index_mut(3),
        *rhs.index_mut(4),
        *rhs.index_mut(5),
        *rhs.index_mut(6),
        *rhs.index_mut(7),
        *rhs.index_mut(8),
        *rhs.index_mut(9),
        *rhs.index_mut(10),
        *rhs.index_mut(11),
        *rhs.index_mut(12),
        *rhs.index_mut(13),
        *rhs.index_mut(14),
        *rhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *mask.index_mut(0),
        *mask.index_mut(1),
        *mask.index_mut(2),
        *mask.index_mut(3),
        *mask.index_mut(4),
        *mask.index_mut(5),
        *mask.index_mut(6),
        *mask.index_mut(7),
        *mask.index_mut(8),
        *mask.index_mut(9),
        *mask.index_mut(10),
        *mask.index_mut(11),
        *mask.index_mut(12),
        *mask.index_mut(13),
        *mask.index_mut(14),
        *mask.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_GLOBAL_SET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_eq!(1, r.call(), c"1 == r.Call()");
    let actual = r.builder().read_global(dst).to_s128();
    for i in 0..16i32 {
        let actual_lane = *actual.bytes().offset(i as isize);
        check_eq!(*expected.offset(i as isize), actual_lane, c"expected[i] == actual_lane");
    }
}

pub unsafe fn relaxed_lane_select_test_u32(
    execution_tier: TestExecutionTier,
    v1: Ptr<u32>,
    v2: Ptr<u32>,
    s: Ptr<u32>,
    expected: Ptr<u32>,
    laneselect: WasmOpcode,
) {
    let lhs = run_wasm_relaxed_simd_unittest::as_uint8::<_, 4>(v1);
    let rhs = run_wasm_relaxed_simd_unittest::as_uint8::<_, 4>(v2);
    let mask = run_wasm_relaxed_simd_unittest::as_uint8::<_, 4>(s);
    rt::object!(r = WasmRunner0::<i32>::construct(execution_tier));
    let dst = r.builder().add_global(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *lhs.index_mut(0),
        *lhs.index_mut(1),
        *lhs.index_mut(2),
        *lhs.index_mut(3),
        *lhs.index_mut(4),
        *lhs.index_mut(5),
        *lhs.index_mut(6),
        *lhs.index_mut(7),
        *lhs.index_mut(8),
        *lhs.index_mut(9),
        *lhs.index_mut(10),
        *lhs.index_mut(11),
        *lhs.index_mut(12),
        *lhs.index_mut(13),
        *lhs.index_mut(14),
        *lhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *rhs.index_mut(0),
        *rhs.index_mut(1),
        *rhs.index_mut(2),
        *rhs.index_mut(3),
        *rhs.index_mut(4),
        *rhs.index_mut(5),
        *rhs.index_mut(6),
        *rhs.index_mut(7),
        *rhs.index_mut(8),
        *rhs.index_mut(9),
        *rhs.index_mut(10),
        *rhs.index_mut(11),
        *rhs.index_mut(12),
        *rhs.index_mut(13),
        *rhs.index_mut(14),
        *rhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *mask.index_mut(0),
        *mask.index_mut(1),
        *mask.index_mut(2),
        *mask.index_mut(3),
        *mask.index_mut(4),
        *mask.index_mut(5),
        *mask.index_mut(6),
        *mask.index_mut(7),
        *mask.index_mut(8),
        *mask.index_mut(9),
        *mask.index_mut(10),
        *mask.index_mut(11),
        *mask.index_mut(12),
        *mask.index_mut(13),
        *mask.index_mut(14),
        *mask.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_GLOBAL_SET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_eq!(1, r.call(), c"1 == r.Call()");
    let actual = r.builder().read_global(dst).to_s128();
    for i in 0..4i32 {
        let actual_lane = *actual.bytes().cast::<u32>().offset(i as isize);
        check_eq!(*expected.offset(i as isize), actual_lane, c"expected[i] == actual_lane");
    }
}

pub unsafe fn relaxed_lane_select_test_usize(
    execution_tier: TestExecutionTier,
    v1: Ptr<usize>,
    v2: Ptr<usize>,
    s: Ptr<usize>,
    expected: Ptr<usize>,
    laneselect: WasmOpcode,
) {
    let lhs = run_wasm_relaxed_simd_unittest::as_uint8::<_, 2>(v1);
    let rhs = run_wasm_relaxed_simd_unittest::as_uint8::<_, 2>(v2);
    let mask = run_wasm_relaxed_simd_unittest::as_uint8::<_, 2>(s);
    rt::object!(r = WasmRunner0::<i32>::construct(execution_tier));
    let dst = r.builder().add_global(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *lhs.index_mut(0),
        *lhs.index_mut(1),
        *lhs.index_mut(2),
        *lhs.index_mut(3),
        *lhs.index_mut(4),
        *lhs.index_mut(5),
        *lhs.index_mut(6),
        *lhs.index_mut(7),
        *lhs.index_mut(8),
        *lhs.index_mut(9),
        *lhs.index_mut(10),
        *lhs.index_mut(11),
        *lhs.index_mut(12),
        *lhs.index_mut(13),
        *lhs.index_mut(14),
        *lhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *rhs.index_mut(0),
        *rhs.index_mut(1),
        *rhs.index_mut(2),
        *rhs.index_mut(3),
        *rhs.index_mut(4),
        *rhs.index_mut(5),
        *rhs.index_mut(6),
        *rhs.index_mut(7),
        *rhs.index_mut(8),
        *rhs.index_mut(9),
        *rhs.index_mut(10),
        *rhs.index_mut(11),
        *rhs.index_mut(12),
        *rhs.index_mut(13),
        *rhs.index_mut(14),
        *rhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *mask.index_mut(0),
        *mask.index_mut(1),
        *mask.index_mut(2),
        *mask.index_mut(3),
        *mask.index_mut(4),
        *mask.index_mut(5),
        *mask.index_mut(6),
        *mask.index_mut(7),
        *mask.index_mut(8),
        *mask.index_mut(9),
        *mask.index_mut(10),
        *mask.index_mut(11),
        *mask.index_mut(12),
        *mask.index_mut(13),
        *mask.index_mut(14),
        *mask.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_GLOBAL_SET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_eq!(1, r.call(), c"1 == r.Call()");
    let actual = r.builder().read_global(dst).to_s128();
    for i in 0..2i32 {
        let actual_lane = *actual.bytes().cast::<usize>().offset(i as isize);
        check_eq!(*expected.offset(i as isize), actual_lane, c"expected[i] == actual_lane");
    }
}

pub unsafe fn relaxed_lane_select_test_u16(
    execution_tier: TestExecutionTier,
    v1: Ptr<u16>,
    v2: Ptr<u16>,
    s: Ptr<u16>,
    expected: Ptr<u16>,
    laneselect: WasmOpcode,
) {
    let lhs = run_wasm_relaxed_simd_unittest::as_uint8::<_, 8>(v1);
    let rhs = run_wasm_relaxed_simd_unittest::as_uint8::<_, 8>(v2);
    let mask = run_wasm_relaxed_simd_unittest::as_uint8::<_, 8>(s);
    rt::object!(r = WasmRunner0::<i32>::construct(execution_tier));
    let dst = r.builder().add_global(WASM_S128.to_value_type());
    r.build(initializer_list::of(&[
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *lhs.index_mut(0),
        *lhs.index_mut(1),
        *lhs.index_mut(2),
        *lhs.index_mut(3),
        *lhs.index_mut(4),
        *lhs.index_mut(5),
        *lhs.index_mut(6),
        *lhs.index_mut(7),
        *lhs.index_mut(8),
        *lhs.index_mut(9),
        *lhs.index_mut(10),
        *lhs.index_mut(11),
        *lhs.index_mut(12),
        *lhs.index_mut(13),
        *lhs.index_mut(14),
        *lhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *rhs.index_mut(0),
        *rhs.index_mut(1),
        *rhs.index_mut(2),
        *rhs.index_mut(3),
        *rhs.index_mut(4),
        *rhs.index_mut(5),
        *rhs.index_mut(6),
        *rhs.index_mut(7),
        *rhs.index_mut(8),
        *rhs.index_mut(9),
        *rhs.index_mut(10),
        *rhs.index_mut(11),
        *rhs.index_mut(12),
        *rhs.index_mut(13),
        *rhs.index_mut(14),
        *rhs.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        *mask.index_mut(0),
        *mask.index_mut(1),
        *mask.index_mut(2),
        *mask.index_mut(3),
        *mask.index_mut(4),
        *mask.index_mut(5),
        *mask.index_mut(6),
        *mask.index_mut(7),
        *mask.index_mut(8),
        *mask.index_mut(9),
        *mask.index_mut(10),
        *mask.index_mut(11),
        *mask.index_mut(12),
        *mask.index_mut(13),
        *mask.index_mut(14),
        *mask.index_mut(15),
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_GLOBAL_SET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_eq!(1, r.call(), c"1 == r.Call()");
    let actual = r.builder().read_global(dst).to_s128();
    for i in 0..8i32 {
        let actual_lane = *actual.bytes().cast::<u16>().offset(i as isize);
        check_eq!(*expected.offset(i as isize), actual_lane, c"expected[i] == actual_lane");
    }
}

pub unsafe fn relaxed_lane_select_revec_test_u8(
    l1: Ptr<u8>,
    l2: Ptr<u8>,
    r1: Ptr<u8>,
    r2: Ptr<u8>,
    s1: Ptr<u8>,
    s2: Ptr<u8>,
    expected: Ptr<u8>,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
    let vector_gap = (16 / size_of::<u8>()) as i32;
    rt::object!(r = WasmRunner4::<i32, i32, i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = r.builder().add_memory_elems::<u8>(8i32.wrapping_mul(vector_gap) as u32, AddressType::I32);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    let offset: u8 = 16;
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp1,
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp2,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    for i in 0..(16 / size_of::<u8>()) as i32 {
        r.builder().write_memory(memory.offset((0 * vector_gap + i) as isize), *l1.offset(i as isize));
        r.builder().write_memory(memory.offset((1 * vector_gap).wrapping_add(i) as isize), *l2.offset(i as isize));
        r.builder().write_memory(
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    check_eq!(1, r.call(0, 32, 64, 96), c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 16 {
        check_eq!(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            c"expected[i] == memory[6 * vector_gap + i]"
        );
    }
}

pub unsafe fn relaxed_lane_select_revec_test_u32(
    l1: Ptr<u32>,
    l2: Ptr<u32>,
    r1: Ptr<u32>,
    r2: Ptr<u32>,
    s1: Ptr<u32>,
    s2: Ptr<u32>,
    expected: Ptr<u32>,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
    let vector_gap = (16 / size_of::<u32>()) as i32;
    rt::object!(r = WasmRunner4::<i32, i32, i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = r.builder().add_memory_elems::<u32>(8i32.wrapping_mul(vector_gap) as u32, AddressType::I32);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    let offset: u8 = 16;
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp1,
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp2,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    for i in 0..(16 / size_of::<u32>()) as i32 {
        r.builder().write_memory(memory.offset((0 * vector_gap + i) as isize), *l1.offset(i as isize));
        r.builder().write_memory(memory.offset((1 * vector_gap).wrapping_add(i) as isize), *l2.offset(i as isize));
        r.builder().write_memory(
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    check_eq!(1, r.call(0, 32, 64, 96), c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 4 {
        check_eq!(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            c"expected[i] == memory[6 * vector_gap + i]"
        );
    }
}

pub unsafe fn relaxed_lane_select_revec_test_usize(
    l1: Ptr<usize>,
    l2: Ptr<usize>,
    r1: Ptr<usize>,
    r2: Ptr<usize>,
    s1: Ptr<usize>,
    s2: Ptr<usize>,
    expected: Ptr<usize>,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
    let vector_gap = (16 / size_of::<usize>()) as i32;
    rt::object!(r = WasmRunner4::<i32, i32, i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = r.builder().add_memory_elems::<usize>(8i32.wrapping_mul(vector_gap) as u32, AddressType::I32);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    let offset: u8 = 16;
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp1,
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp2,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    for i in 0..(16 / size_of::<usize>()) as i32 {
        r.builder().write_memory(memory.offset((0 * vector_gap + i) as isize), *l1.offset(i as isize));
        r.builder().write_memory(memory.offset((1 * vector_gap).wrapping_add(i) as isize), *l2.offset(i as isize));
        r.builder().write_memory(
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    check_eq!(1, r.call(0, 32, 64, 96), c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 2 {
        check_eq!(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            c"expected[i] == memory[6 * vector_gap + i]"
        );
    }
}

pub unsafe fn relaxed_lane_select_revec_test_u16(
    l1: Ptr<u16>,
    l2: Ptr<u16>,
    r1: Ptr<u16>,
    r2: Ptr<u16>,
    s1: Ptr<u16>,
    s2: Ptr<u16>,
    expected: Ptr<u16>,
    laneselect: WasmOpcode,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
    let vector_gap = (16 / size_of::<u16>()) as i32;
    rt::object!(r = WasmRunner4::<i32, i32, i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = r.builder().add_memory_elems::<u16>(8i32.wrapping_mul(vector_gap) as u32, AddressType::I32);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let param4: u8 = 3;
    let temp1 = r.allocate_local(WASM_S128.to_value_type());
    let temp2 = r.allocate_local(WASM_S128.to_value_type());
    let offset: u8 = 16;
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp1,
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_LOCAL_GET as u8,
        param3,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_SET as u8,
        temp2,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_LOCAL_GET as u8,
        param4,
        EXPR_LOCAL_GET as u8,
        temp2,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        offset,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    for i in 0..(16 / size_of::<u16>()) as i32 {
        r.builder().write_memory(memory.offset((0 * vector_gap + i) as isize), *l1.offset(i as isize));
        r.builder().write_memory(memory.offset((1 * vector_gap).wrapping_add(i) as isize), *l2.offset(i as isize));
        r.builder().write_memory(
            memory.offset(2i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(3i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *r2.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(4i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s1.offset(i as isize),
        );
        r.builder().write_memory(
            memory.offset(5i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            *s2.offset(i as isize),
        );
    }
    check_eq!(1, r.call(0, 32, 64, 96), c"1 == r.Call(0, 32, 64, 96)");
    for i in 0..2i32 * 8 {
        check_eq!(
            *expected.offset(i as isize),
            *memory.offset(6i32.wrapping_mul(vector_gap).wrapping_add(i) as isize),
            c"expected[i] == memory[6 * vector_gap + i]"
        );
    }
}

pub unsafe fn i32x8_relaxed_trunc_f32x8_revec_test_i32(trunc_op: WasmOpcode) {
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
    rt::object!(r = WasmRunner::<i32, f32>::construct(test_execution_tier::TURBOFAN));
    let memory = r.builder().add_memory_elems::<i32>(8, AddressType::I32);
    let param1: u8 = 0;
    rt::local!(ts_scope, TSSimd256VerifyScope);
    {
        let a = r.zone();
        rt::object!(
            function_2<*const Graph>,
            t = <function_2<*const Graph>>::construct(Some(
                TSSimd256VerifyScope::verify_have_opcode_plain_simd256_unary
            ))
        );
        ts_scope.construct(a, t, ExpectedResult::Pass);
    }
    let _ts_scope = rt::guard(ts_scope);
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        16,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = ValueHelper::get_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        if should_skip_testing_constant::<i32, _, DstRangeRelationToSrcRangeImpl<i32, f32>>(x) {
            continue;
        }
        check_eq!(1, r.call(x), c"1 == r.Call(x)");
        let expected = checked_cast_i32_f32(x);
        for i in 0..8i32 {
            check_eq!(expected, *memory.offset(i as isize), c"expected == memory[i]");
        }
    }
}

pub unsafe fn i32x8_relaxed_trunc_f32x8_revec_test_u32(trunc_op: WasmOpcode) {
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_revectorize.p(), true));
    rt::object!(r = WasmRunner::<i32, f32>::construct(test_execution_tier::TURBOFAN));
    let memory = r.builder().add_memory_elems::<u32>(8, AddressType::I32);
    let param1: u8 = 0;
    rt::local!(ts_scope, TSSimd256VerifyScope);
    {
        let a = r.zone();
        rt::object!(
            function_2<*const Graph>,
            t = <function_2<*const Graph>>::construct(Some(
                TSSimd256VerifyScope::verify_have_opcode_plain_simd256_unary
            ))
        );
        ts_scope.construct(a, t, ExpectedResult::Pass);
    }
    let _ts_scope = rt::guard(ts_scope);
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        param1,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(trunc_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(trunc_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        SIMD_PREFIX as u8,
        (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
        0,
        16,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
    ]));
    let range = ValueHelper::get_vector_f32();
    for x in rt::values(range.begin(), range.end()) {
        if should_skip_testing_constant::<u32, _, DstRangeRelationToSrcRangeImplUnsigned<u32, f32>>(x) {
            continue;
        }
        check_eq!(1, r.call(x), c"1 == r.Call(x)");
        let expected = checked_cast_u32_f32(x);
        for i in 0..8i32 {
            check_eq!(expected, *memory.offset(i as isize), c"expected == memory[i]");
        }
    }
}
