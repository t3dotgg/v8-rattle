// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-relaxed-simd-unittest.cc

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::base::memory::write_little_endian_value_ptr;
use crate::src::base::vector::{ConstVector, array_vector_const};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::cmp_eq_impl_u8_u8;
use crate::src::wasm::value_type::WASM_S128;
use crate::src::wasm::wasm_opcodes::{EXPR_GLOBAL_SET, EXPR_I32_CONST, EXPR_S128_CONST, SIMD_PREFIX, WasmOpcode};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::wasm::wasm_macro_gen::extract_prefixed_opcode_bytes;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner0, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase,
};
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::{FMOperation, LARGE_N, LARGE_N_2};
use crate::test_::unittests::wasm::wasm_runner::WasmRunner0;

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
pub unsafe fn qfma_vector_f64() -> ConstVector<FMOperation<f64>> {
    array_vector_const::<FMOperation<f64>, 5>(QFMA_ARRAY_F64.p())
}

#[inline]
pub unsafe fn qfma_vector_f32() -> ConstVector<FMOperation<f32>> {
    array_vector_const::<FMOperation<f32>, 5>(QFMA_ARRAY_F32.p())
}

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
pub unsafe fn qfms_vector_f64() -> ConstVector<FMOperation<f64>> {
    array_vector_const::<FMOperation<f64>, 5>(QFMS_ARRAY_F64.p())
}

#[inline]
pub unsafe fn qfms_vector_f32() -> ConstVector<FMOperation<f32>> {
    array_vector_const::<FMOperation<f32>, 5>(QFMS_ARRAY_F32.p())
}

/// Helper to convert an array of T into an array of uint8_t to be used a v128
/// constants.
pub unsafe fn as_uint8(src: *const u8) -> array<u8, 16> {
    rt::local!(arr, array<u8, 16>);
    for i in 0..16usize {
        write_little_endian_value_ptr::<u8>(array::<u8, 16>::index_mut(arr, 0).add(i), *src.add(i));
    }
    *arr
}

pub unsafe fn relaxed_lane_select_test(
    execution_tier: TestExecutionTier,
    v1: *const u8,
    v2: *const u8,
    s: *const u8,
    expected: *const u8,
    laneselect: WasmOpcode,
) {
    let mut lhs = as_uint8(v1);
    let mut rhs = as_uint8(v2);
    let mut mask = as_uint8(s);
    rt::object!(r = WasmRunner0::<i32>::construct(execution_tier));
    let dst =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *array::<u8, 16>::index_mut(&raw mut lhs, 0),
            *array::<u8, 16>::index_mut(&raw mut lhs, 1),
            *array::<u8, 16>::index_mut(&raw mut lhs, 2),
            *array::<u8, 16>::index_mut(&raw mut lhs, 3),
            *array::<u8, 16>::index_mut(&raw mut lhs, 4),
            *array::<u8, 16>::index_mut(&raw mut lhs, 5),
            *array::<u8, 16>::index_mut(&raw mut lhs, 6),
            *array::<u8, 16>::index_mut(&raw mut lhs, 7),
            *array::<u8, 16>::index_mut(&raw mut lhs, 8),
            *array::<u8, 16>::index_mut(&raw mut lhs, 9),
            *array::<u8, 16>::index_mut(&raw mut lhs, 10),
            *array::<u8, 16>::index_mut(&raw mut lhs, 11),
            *array::<u8, 16>::index_mut(&raw mut lhs, 12),
            *array::<u8, 16>::index_mut(&raw mut lhs, 13),
            *array::<u8, 16>::index_mut(&raw mut lhs, 14),
            *array::<u8, 16>::index_mut(&raw mut lhs, 15),
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *array::<u8, 16>::index_mut(&raw mut rhs, 0),
            *array::<u8, 16>::index_mut(&raw mut rhs, 1),
            *array::<u8, 16>::index_mut(&raw mut rhs, 2),
            *array::<u8, 16>::index_mut(&raw mut rhs, 3),
            *array::<u8, 16>::index_mut(&raw mut rhs, 4),
            *array::<u8, 16>::index_mut(&raw mut rhs, 5),
            *array::<u8, 16>::index_mut(&raw mut rhs, 6),
            *array::<u8, 16>::index_mut(&raw mut rhs, 7),
            *array::<u8, 16>::index_mut(&raw mut rhs, 8),
            *array::<u8, 16>::index_mut(&raw mut rhs, 9),
            *array::<u8, 16>::index_mut(&raw mut rhs, 10),
            *array::<u8, 16>::index_mut(&raw mut rhs, 11),
            *array::<u8, 16>::index_mut(&raw mut rhs, 12),
            *array::<u8, 16>::index_mut(&raw mut rhs, 13),
            *array::<u8, 16>::index_mut(&raw mut rhs, 14),
            *array::<u8, 16>::index_mut(&raw mut rhs, 15),
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(EXPR_S128_CONST) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(EXPR_S128_CONST) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            *array::<u8, 16>::index_mut(&raw mut mask, 0),
            *array::<u8, 16>::index_mut(&raw mut mask, 1),
            *array::<u8, 16>::index_mut(&raw mut mask, 2),
            *array::<u8, 16>::index_mut(&raw mut mask, 3),
            *array::<u8, 16>::index_mut(&raw mut mask, 4),
            *array::<u8, 16>::index_mut(&raw mut mask, 5),
            *array::<u8, 16>::index_mut(&raw mut mask, 6),
            *array::<u8, 16>::index_mut(&raw mut mask, 7),
            *array::<u8, 16>::index_mut(&raw mut mask, 8),
            *array::<u8, 16>::index_mut(&raw mut mask, 9),
            *array::<u8, 16>::index_mut(&raw mut mask, 10),
            *array::<u8, 16>::index_mut(&raw mut mask, 11),
            *array::<u8, 16>::index_mut(&raw mut mask, 12),
            *array::<u8, 16>::index_mut(&raw mut mask, 13),
            *array::<u8, 16>::index_mut(&raw mut mask, 14),
            *array::<u8, 16>::index_mut(&raw mut mask, 15),
            SIMD_PREFIX as u8,
            (extract_prefixed_opcode_bytes(laneselect) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((extract_prefixed_opcode_bytes(laneselect) as i32 >> 7) & ((1 << 7) - 1)) as u8,
            EXPR_GLOBAL_SET as u8,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ]),
    );
    check_eq!(1, CommonWasmRunner0::<i32>::call(r as *mut CommonWasmRunner0<i32>), c"1 == r.Call()");
    let actual =
        WasmValue::to_s128(&TestingModuleBuilder::read_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), dst));
    for i in 0..16i32 {
        let actual_lane = *Simd128::bytes(&raw const actual).offset(i as isize);
        let _cmp = cmp_eq_impl_u8_u8(*expected.offset(i as isize), actual_lane);
        rt::check!(_cmp, v8_fatal, c"expected[i] == actual_lane");
    }
}
