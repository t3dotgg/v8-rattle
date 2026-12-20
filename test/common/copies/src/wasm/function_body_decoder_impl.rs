// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder-impl.h

use crate::src::base::logging::unreachable;
use crate::src::common::globals::SIMD128_SIZE;
use crate::src::wasm::decoder::{Decoder, FullValidationTag};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BlockTypeImmediate, BrOnCastImmediate, BranchDepthImmediate, BranchTableImmediate,
    BranchTableIterator, CallFunctionImmediate, CallIndirectImmediate, ContIndexImmediate, DecodingMode,
    EffectHandlerTableImmediate, EffectHandlerTableIterator, FieldImmediate, GlobalIndexImmediate, HeapTypeImmediate,
    ImmF32Immediate, ImmF64Immediate, ImmI32Immediate, ImmI64Immediate, IndexImmediate, MemoryAccessImmediate,
    MemoryAccessImmediateKind, MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate, MemoryOrderImmediate,
    SelectTypeImmediate, SigIndexImmediate, Simd128Immediate, SimdLaneImmediate, StringConstImmediate,
    StructIndexImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate, TagIndexImmediate,
    TryTableIterator, WasmDecoder,
};
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ANY_CONVERT_EXTERN, EXPR_ARRAY_ATOMIC_ADD, EXPR_ARRAY_ATOMIC_AND,
    EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE, EXPR_ARRAY_ATOMIC_EXCHANGE, EXPR_ARRAY_ATOMIC_GET, EXPR_ARRAY_ATOMIC_GET_S,
    EXPR_ARRAY_ATOMIC_GET_U, EXPR_ARRAY_ATOMIC_OR, EXPR_ARRAY_ATOMIC_SET, EXPR_ARRAY_ATOMIC_SUB, EXPR_ARRAY_ATOMIC_XOR,
    EXPR_ARRAY_COPY, EXPR_ARRAY_FILL, EXPR_ARRAY_GET, EXPR_ARRAY_GET_S, EXPR_ARRAY_GET_U, EXPR_ARRAY_INIT_DATA,
    EXPR_ARRAY_INIT_ELEM, EXPR_ARRAY_LEN, EXPR_ARRAY_NEW, EXPR_ARRAY_NEW_DATA, EXPR_ARRAY_NEW_DEFAULT,
    EXPR_ARRAY_NEW_ELEM, EXPR_ARRAY_NEW_FIXED, EXPR_ARRAY_SET, EXPR_ARRAY_WAIT, EXPR_ATOMIC_FENCE, EXPR_ATOMIC_NOTIFY,
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_BR_ON_CAST, EXPR_BR_ON_CAST_DESC_EQ, EXPR_BR_ON_CAST_DESC_EQ_FAIL,
    EXPR_BR_ON_CAST_FAIL, EXPR_BR_ON_NON_NULL, EXPR_BR_ON_NULL, EXPR_BR_TABLE, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT,
    EXPR_CALL_REF, EXPR_CATCH, EXPR_CATCH_ALL, EXPR_CONT_BIND, EXPR_CONT_NEW, EXPR_DATA_DROP, EXPR_DELEGATE, EXPR_DROP,
    EXPR_ELEM_DROP, EXPR_ELSE, EXPR_END, EXPR_EXTERN_CONVERT_ANY, EXPR_F16X8_ABS, EXPR_F16X8_ADD, EXPR_F16X8_CEIL,
    EXPR_F16X8_DEMOTE_F32X4_ZERO, EXPR_F16X8_DEMOTE_F64X2_ZERO, EXPR_F16X8_DIV, EXPR_F16X8_EQ, EXPR_F16X8_EXTRACT_LANE,
    EXPR_F16X8_FLOOR, EXPR_F16X8_GE, EXPR_F16X8_GT, EXPR_F16X8_LE, EXPR_F16X8_LT, EXPR_F16X8_MAX, EXPR_F16X8_MIN,
    EXPR_F16X8_MUL, EXPR_F16X8_NE, EXPR_F16X8_NEAREST_INT, EXPR_F16X8_NEG, EXPR_F16X8_PMAX, EXPR_F16X8_PMIN,
    EXPR_F16X8_QFMA, EXPR_F16X8_QFMS, EXPR_F16X8_REPLACE_LANE, EXPR_F16X8_SPLAT, EXPR_F16X8_SQRT, EXPR_F16X8_SUB,
    EXPR_F16X8_S_CONVERT_I16X8, EXPR_F16X8_TRUNC, EXPR_F16X8_U_CONVERT_I16X8, EXPR_F32X4_ABS, EXPR_F32X4_ADD,
    EXPR_F32X4_CEIL, EXPR_F32X4_DEMOTE_F64X2_ZERO, EXPR_F32X4_DIV, EXPR_F32X4_EQ, EXPR_F32X4_EXTRACT_LANE,
    EXPR_F32X4_FLOOR, EXPR_F32X4_GE, EXPR_F32X4_GT, EXPR_F32X4_LE, EXPR_F32X4_LT, EXPR_F32X4_MAX, EXPR_F32X4_MIN,
    EXPR_F32X4_MUL, EXPR_F32X4_NE, EXPR_F32X4_NEAREST_INT, EXPR_F32X4_NEG, EXPR_F32X4_PMAX, EXPR_F32X4_PMIN,
    EXPR_F32X4_PROMOTE_LOW_F16X8, EXPR_F32X4_QFMA, EXPR_F32X4_QFMS, EXPR_F32X4_RELAXED_MAX, EXPR_F32X4_RELAXED_MIN,
    EXPR_F32X4_REPLACE_LANE, EXPR_F32X4_SPLAT, EXPR_F32X4_SQRT, EXPR_F32X4_SUB, EXPR_F32X4_S_CONVERT_I32X4,
    EXPR_F32X4_TRUNC, EXPR_F32X4_U_CONVERT_I32X4, EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONST,
    EXPR_F32_CONVERT_F64, EXPR_F32_COPY_SIGN, EXPR_F32_DIV, EXPR_F32_EQ, EXPR_F32_FLOOR, EXPR_F32_GE, EXPR_F32_GT,
    EXPR_F32_LE, EXPR_F32_LOAD_MEM, EXPR_F32_LOAD_MEM_F16, EXPR_F32_LT, EXPR_F32_MAX, EXPR_F32_MIN, EXPR_F32_MUL,
    EXPR_F32_NE, EXPR_F32_NEAREST_INT, EXPR_F32_NEG, EXPR_F32_REINTERPRET_I32, EXPR_F32_SQRT, EXPR_F32_STORE_MEM,
    EXPR_F32_STORE_MEM_F16, EXPR_F32_SUB, EXPR_F32_S_CONVERT_I32, EXPR_F32_S_CONVERT_I64, EXPR_F32_TRUNC,
    EXPR_F32_U_CONVERT_I32, EXPR_F32_U_CONVERT_I64, EXPR_F64X2_ABS, EXPR_F64X2_ADD, EXPR_F64X2_CEIL,
    EXPR_F64X2_CONVERT_LOW_I32X4_S, EXPR_F64X2_CONVERT_LOW_I32X4_U, EXPR_F64X2_DIV, EXPR_F64X2_EQ,
    EXPR_F64X2_EXTRACT_LANE, EXPR_F64X2_FLOOR, EXPR_F64X2_GE, EXPR_F64X2_GT, EXPR_F64X2_LE, EXPR_F64X2_LT,
    EXPR_F64X2_MAX, EXPR_F64X2_MIN, EXPR_F64X2_MUL, EXPR_F64X2_NE, EXPR_F64X2_NEAREST_INT, EXPR_F64X2_NEG,
    EXPR_F64X2_PMAX, EXPR_F64X2_PMIN, EXPR_F64X2_PROMOTE_LOW_F32X4, EXPR_F64X2_QFMA, EXPR_F64X2_QFMS,
    EXPR_F64X2_RELAXED_MAX, EXPR_F64X2_RELAXED_MIN, EXPR_F64X2_REPLACE_LANE, EXPR_F64X2_SPLAT, EXPR_F64X2_SQRT,
    EXPR_F64X2_SUB, EXPR_F64X2_TRUNC, EXPR_F64_ABS, EXPR_F64_ADD, EXPR_F64_CEIL, EXPR_F64_CONST, EXPR_F64_CONVERT_F32,
    EXPR_F64_COPY_SIGN, EXPR_F64_DIV, EXPR_F64_EQ, EXPR_F64_FLOOR, EXPR_F64_GE, EXPR_F64_GT, EXPR_F64_LE,
    EXPR_F64_LOAD_MEM, EXPR_F64_LT, EXPR_F64_MAX, EXPR_F64_MIN, EXPR_F64_MUL, EXPR_F64_NE, EXPR_F64_NEAREST_INT,
    EXPR_F64_NEG, EXPR_F64_REINTERPRET_I64, EXPR_F64_SQRT, EXPR_F64_STORE_MEM, EXPR_F64_SUB, EXPR_F64_S_CONVERT_I32,
    EXPR_F64_S_CONVERT_I64, EXPR_F64_TRUNC, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64, EXPR_GLOBAL_GET,
    EXPR_GLOBAL_SET, EXPR_I16X8_ABS, EXPR_I16X8_ADD, EXPR_I16X8_ADD_SAT_S, EXPR_I16X8_ADD_SAT_U, EXPR_I16X8_ALL_TRUE,
    EXPR_I16X8_BIT_MASK, EXPR_I16X8_DOT_I8X16_I7X16_S, EXPR_I16X8_EQ, EXPR_I16X8_EXTRACT_LANE_S,
    EXPR_I16X8_EXTRACT_LANE_U, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U,
    EXPR_I16X8_EXT_MUL_HIGH_I8X16_S, EXPR_I16X8_EXT_MUL_HIGH_I8X16_U, EXPR_I16X8_EXT_MUL_LOW_I8X16_S,
    EXPR_I16X8_EXT_MUL_LOW_I8X16_U, EXPR_I16X8_GE_S, EXPR_I16X8_GE_U, EXPR_I16X8_GT_S, EXPR_I16X8_GT_U,
    EXPR_I16X8_LE_S, EXPR_I16X8_LE_U, EXPR_I16X8_LT_S, EXPR_I16X8_LT_U, EXPR_I16X8_MAX_S, EXPR_I16X8_MAX_U,
    EXPR_I16X8_MIN_S, EXPR_I16X8_MIN_U, EXPR_I16X8_MUL, EXPR_I16X8_NE, EXPR_I16X8_NEG, EXPR_I16X8_Q15_MUL_R_SAT_S,
    EXPR_I16X8_RELAXED_LANE_SELECT, EXPR_I16X8_RELAXED_Q15_MUL_RS, EXPR_I16X8_REPLACE_LANE,
    EXPR_I16X8_ROUNDING_AVERAGE_U, EXPR_I16X8_SHL, EXPR_I16X8_SHR_S, EXPR_I16X8_SHR_U, EXPR_I16X8_SPLAT,
    EXPR_I16X8_SUB, EXPR_I16X8_SUB_SAT_S, EXPR_I16X8_SUB_SAT_U, EXPR_I16X8_S_CONVERT_F16X8, EXPR_I16X8_S_CONVERT_I32X4,
    EXPR_I16X8_S_CONVERT_I8X16_HIGH, EXPR_I16X8_S_CONVERT_I8X16_LOW, EXPR_I16X8_U_CONVERT_F16X8,
    EXPR_I16X8_U_CONVERT_I32X4, EXPR_I16X8_U_CONVERT_I8X16_HIGH, EXPR_I16X8_U_CONVERT_I8X16_LOW, EXPR_I31_GET_S,
    EXPR_I31_GET_U, EXPR_I32X4_ABS, EXPR_I32X4_ADD, EXPR_I32X4_ALL_TRUE, EXPR_I32X4_BIT_MASK, EXPR_I32X4_DOT_I16X8_S,
    EXPR_I32X4_DOT_I8X16_I7X16_ADD_S, EXPR_I32X4_EQ, EXPR_I32X4_EXTRACT_LANE, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S,
    EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U, EXPR_I32X4_EXT_MUL_HIGH_I16X8_S, EXPR_I32X4_EXT_MUL_HIGH_I16X8_U,
    EXPR_I32X4_EXT_MUL_LOW_I16X8_S, EXPR_I32X4_EXT_MUL_LOW_I16X8_U, EXPR_I32X4_GE_S, EXPR_I32X4_GE_U, EXPR_I32X4_GT_S,
    EXPR_I32X4_GT_U, EXPR_I32X4_LE_S, EXPR_I32X4_LE_U, EXPR_I32X4_LT_S, EXPR_I32X4_LT_U, EXPR_I32X4_MAX_S,
    EXPR_I32X4_MAX_U, EXPR_I32X4_MIN_S, EXPR_I32X4_MIN_U, EXPR_I32X4_MUL, EXPR_I32X4_NE, EXPR_I32X4_NEG,
    EXPR_I32X4_RELAXED_LANE_SELECT, EXPR_I32X4_RELAXED_TRUNC_F32X4_S, EXPR_I32X4_RELAXED_TRUNC_F32X4_U,
    EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO, EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO, EXPR_I32X4_REPLACE_LANE,
    EXPR_I32X4_SHL, EXPR_I32X4_SHR_S, EXPR_I32X4_SHR_U, EXPR_I32X4_SPLAT, EXPR_I32X4_SUB, EXPR_I32X4_S_CONVERT_F32X4,
    EXPR_I32X4_S_CONVERT_I16X8_HIGH, EXPR_I32X4_S_CONVERT_I16X8_LOW, EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO,
    EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO, EXPR_I32X4_U_CONVERT_F32X4, EXPR_I32X4_U_CONVERT_I16X8_HIGH,
    EXPR_I32X4_U_CONVERT_I16X8_LOW, EXPR_I32_ADD, EXPR_I32_AND, EXPR_I32_ATOMIC_ADD, EXPR_I32_ATOMIC_ADD16_U,
    EXPR_I32_ATOMIC_ADD8_U, EXPR_I32_ATOMIC_AND, EXPR_I32_ATOMIC_AND16_U, EXPR_I32_ATOMIC_AND8_U,
    EXPR_I32_ATOMIC_COMPARE_EXCHANGE, EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I32_ATOMIC_EXCHANGE, EXPR_I32_ATOMIC_EXCHANGE16_U, EXPR_I32_ATOMIC_EXCHANGE8_U, EXPR_I32_ATOMIC_LOAD,
    EXPR_I32_ATOMIC_LOAD16_U, EXPR_I32_ATOMIC_LOAD8_U, EXPR_I32_ATOMIC_OR, EXPR_I32_ATOMIC_OR16_U,
    EXPR_I32_ATOMIC_OR8_U, EXPR_I32_ATOMIC_STORE, EXPR_I32_ATOMIC_STORE16_U, EXPR_I32_ATOMIC_STORE8_U,
    EXPR_I32_ATOMIC_SUB, EXPR_I32_ATOMIC_SUB16_U, EXPR_I32_ATOMIC_SUB8_U, EXPR_I32_ATOMIC_WAIT, EXPR_I32_ATOMIC_XOR,
    EXPR_I32_ATOMIC_XOR16_U, EXPR_I32_ATOMIC_XOR8_U, EXPR_I32_CLZ, EXPR_I32_CONST, EXPR_I32_CONVERT_I64, EXPR_I32_CTZ,
    EXPR_I32_DIV_S, EXPR_I32_DIV_U, EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_GE_S, EXPR_I32_GE_U, EXPR_I32_GT_S,
    EXPR_I32_GT_U, EXPR_I32_IOR, EXPR_I32_LE_S, EXPR_I32_LE_U, EXPR_I32_LOAD_MEM, EXPR_I32_LOAD_MEM16_S,
    EXPR_I32_LOAD_MEM16_U, EXPR_I32_LOAD_MEM8_S, EXPR_I32_LOAD_MEM8_U, EXPR_I32_LT_S, EXPR_I32_LT_U, EXPR_I32_MUL,
    EXPR_I32_NE, EXPR_I32_POPCNT, EXPR_I32_REINTERPRET_F32, EXPR_I32_REM_S, EXPR_I32_REM_U, EXPR_I32_ROL, EXPR_I32_ROR,
    EXPR_I32_SHL, EXPR_I32_SHR_S, EXPR_I32_SHR_U, EXPR_I32_STORE_MEM, EXPR_I32_STORE_MEM16, EXPR_I32_STORE_MEM8,
    EXPR_I32_SUB, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64, EXPR_I32_S_CONVERT_SAT_F32,
    EXPR_I32_S_CONVERT_SAT_F64, EXPR_I32_S_EXTEND_I16, EXPR_I32_S_EXTEND_I8, EXPR_I32_U_CONVERT_F32,
    EXPR_I32_U_CONVERT_F64, EXPR_I32_U_CONVERT_SAT_F32, EXPR_I32_U_CONVERT_SAT_F64, EXPR_I32_XOR, EXPR_I64X2_ABS,
    EXPR_I64X2_ADD, EXPR_I64X2_ALL_TRUE, EXPR_I64X2_BIT_MASK, EXPR_I64X2_EQ, EXPR_I64X2_EXTRACT_LANE,
    EXPR_I64X2_EXT_MUL_HIGH_I32X4_S, EXPR_I64X2_EXT_MUL_HIGH_I32X4_U, EXPR_I64X2_EXT_MUL_LOW_I32X4_S,
    EXPR_I64X2_EXT_MUL_LOW_I32X4_U, EXPR_I64X2_GE_S, EXPR_I64X2_GT_S, EXPR_I64X2_LE_S, EXPR_I64X2_LT_S, EXPR_I64X2_MUL,
    EXPR_I64X2_NE, EXPR_I64X2_NEG, EXPR_I64X2_RELAXED_LANE_SELECT, EXPR_I64X2_REPLACE_LANE, EXPR_I64X2_SHL,
    EXPR_I64X2_SHR_S, EXPR_I64X2_SHR_U, EXPR_I64X2_SPLAT, EXPR_I64X2_SUB, EXPR_I64X2_S_CONVERT_I32X4_HIGH,
    EXPR_I64X2_S_CONVERT_I32X4_LOW, EXPR_I64X2_U_CONVERT_I32X4_HIGH, EXPR_I64X2_U_CONVERT_I32X4_LOW, EXPR_I64_ADD,
    EXPR_I64_ADD128, EXPR_I64_AND, EXPR_I64_ATOMIC_ADD, EXPR_I64_ATOMIC_ADD16_U, EXPR_I64_ATOMIC_ADD32_U,
    EXPR_I64_ATOMIC_ADD8_U, EXPR_I64_ATOMIC_AND, EXPR_I64_ATOMIC_AND16_U, EXPR_I64_ATOMIC_AND32_U,
    EXPR_I64_ATOMIC_AND8_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE, EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U, EXPR_I64_ATOMIC_EXCHANGE,
    EXPR_I64_ATOMIC_EXCHANGE16_U, EXPR_I64_ATOMIC_EXCHANGE32_U, EXPR_I64_ATOMIC_EXCHANGE8_U, EXPR_I64_ATOMIC_LOAD,
    EXPR_I64_ATOMIC_LOAD16_U, EXPR_I64_ATOMIC_LOAD32_U, EXPR_I64_ATOMIC_LOAD8_U, EXPR_I64_ATOMIC_OR,
    EXPR_I64_ATOMIC_OR16_U, EXPR_I64_ATOMIC_OR32_U, EXPR_I64_ATOMIC_OR8_U, EXPR_I64_ATOMIC_STORE,
    EXPR_I64_ATOMIC_STORE16_U, EXPR_I64_ATOMIC_STORE32_U, EXPR_I64_ATOMIC_STORE8_U, EXPR_I64_ATOMIC_SUB,
    EXPR_I64_ATOMIC_SUB16_U, EXPR_I64_ATOMIC_SUB32_U, EXPR_I64_ATOMIC_SUB8_U, EXPR_I64_ATOMIC_WAIT,
    EXPR_I64_ATOMIC_XOR, EXPR_I64_ATOMIC_XOR16_U, EXPR_I64_ATOMIC_XOR32_U, EXPR_I64_ATOMIC_XOR8_U, EXPR_I64_CLZ,
    EXPR_I64_CONST, EXPR_I64_CTZ, EXPR_I64_DIV_S, EXPR_I64_DIV_U, EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S,
    EXPR_I64_GE_U, EXPR_I64_GT_S, EXPR_I64_GT_U, EXPR_I64_IOR, EXPR_I64_LE_S, EXPR_I64_LE_U, EXPR_I64_LOAD_MEM,
    EXPR_I64_LOAD_MEM16_S, EXPR_I64_LOAD_MEM16_U, EXPR_I64_LOAD_MEM32_S, EXPR_I64_LOAD_MEM32_U, EXPR_I64_LOAD_MEM8_S,
    EXPR_I64_LOAD_MEM8_U, EXPR_I64_LT_S, EXPR_I64_LT_U, EXPR_I64_MUL, EXPR_I64_MUL_WIDE_S, EXPR_I64_MUL_WIDE_U,
    EXPR_I64_NE, EXPR_I64_POPCNT, EXPR_I64_REINTERPRET_F64, EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL, EXPR_I64_ROR,
    EXPR_I64_SHL, EXPR_I64_SHR_S, EXPR_I64_SHR_U, EXPR_I64_STORE_MEM, EXPR_I64_STORE_MEM16, EXPR_I64_STORE_MEM32,
    EXPR_I64_STORE_MEM8, EXPR_I64_SUB, EXPR_I64_SUB128, EXPR_I64_S_CONVERT_F32, EXPR_I64_S_CONVERT_F64,
    EXPR_I64_S_CONVERT_I32, EXPR_I64_S_CONVERT_SAT_F32, EXPR_I64_S_CONVERT_SAT_F64, EXPR_I64_S_EXTEND_I16,
    EXPR_I64_S_EXTEND_I32, EXPR_I64_S_EXTEND_I8, EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64,
    EXPR_I64_U_CONVERT_I32, EXPR_I64_U_CONVERT_SAT_F32, EXPR_I64_U_CONVERT_SAT_F64, EXPR_I64_XOR, EXPR_I8X16_ABS,
    EXPR_I8X16_ADD, EXPR_I8X16_ADD_SAT_S, EXPR_I8X16_ADD_SAT_U, EXPR_I8X16_ALL_TRUE, EXPR_I8X16_BIT_MASK,
    EXPR_I8X16_EQ, EXPR_I8X16_EXTRACT_LANE_S, EXPR_I8X16_EXTRACT_LANE_U, EXPR_I8X16_GE_S, EXPR_I8X16_GE_U,
    EXPR_I8X16_GT_S, EXPR_I8X16_GT_U, EXPR_I8X16_LE_S, EXPR_I8X16_LE_U, EXPR_I8X16_LT_S, EXPR_I8X16_LT_U,
    EXPR_I8X16_MAX_S, EXPR_I8X16_MAX_U, EXPR_I8X16_MIN_S, EXPR_I8X16_MIN_U, EXPR_I8X16_NE, EXPR_I8X16_NEG,
    EXPR_I8X16_POPCNT, EXPR_I8X16_RELAXED_LANE_SELECT, EXPR_I8X16_RELAXED_SWIZZLE, EXPR_I8X16_REPLACE_LANE,
    EXPR_I8X16_ROUNDING_AVERAGE_U, EXPR_I8X16_SHL, EXPR_I8X16_SHR_S, EXPR_I8X16_SHR_U, EXPR_I8X16_SHUFFLE,
    EXPR_I8X16_SPLAT, EXPR_I8X16_SUB, EXPR_I8X16_SUB_SAT_S, EXPR_I8X16_SUB_SAT_U, EXPR_I8X16_SWIZZLE,
    EXPR_I8X16_S_CONVERT_I16X8, EXPR_I8X16_U_CONVERT_I16X8, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE,
    EXPR_LOOP, EXPR_MEMORY_COPY, EXPR_MEMORY_FILL, EXPR_MEMORY_GROW, EXPR_MEMORY_INIT, EXPR_MEMORY_SIZE, EXPR_NOP,
    EXPR_NOP_FOR_TESTING_UNSUPPORTED_IN_LIFTOFF, EXPR_PAUSE, EXPR_PUBLISH, EXPR_REF_AS_NON_NULL, EXPR_REF_CAST,
    EXPR_REF_CAST_DESC_EQ, EXPR_REF_CAST_DESC_EQ_NULL, EXPR_REF_CAST_NOP, EXPR_REF_CAST_NULL, EXPR_REF_EQ,
    EXPR_REF_FUNC, EXPR_REF_GET_DESC, EXPR_REF_I31, EXPR_REF_I31_SHARED, EXPR_REF_IS_NULL, EXPR_REF_NULL,
    EXPR_REF_TEST, EXPR_REF_TEST_NULL, EXPR_RESUME, EXPR_RESUME_THROW, EXPR_RESUME_THROW_REF, EXPR_RETHROW,
    EXPR_RETURN, EXPR_RETURN_CALL, EXPR_RETURN_CALL_INDIRECT, EXPR_RETURN_CALL_REF, EXPR_S128_AND, EXPR_S128_AND_NOT,
    EXPR_S128_CONST, EXPR_S128_LOAD16X4_S, EXPR_S128_LOAD16X4_U, EXPR_S128_LOAD16_LANE, EXPR_S128_LOAD16_SPLAT,
    EXPR_S128_LOAD32X2_S, EXPR_S128_LOAD32X2_U, EXPR_S128_LOAD32_LANE, EXPR_S128_LOAD32_SPLAT, EXPR_S128_LOAD32_ZERO,
    EXPR_S128_LOAD64_LANE, EXPR_S128_LOAD64_SPLAT, EXPR_S128_LOAD64_ZERO, EXPR_S128_LOAD8X8_S, EXPR_S128_LOAD8X8_U,
    EXPR_S128_LOAD8_LANE, EXPR_S128_LOAD8_SPLAT, EXPR_S128_LOAD_MEM, EXPR_S128_NOT, EXPR_S128_OR, EXPR_S128_SELECT,
    EXPR_S128_STORE16_LANE, EXPR_S128_STORE32_LANE, EXPR_S128_STORE64_LANE, EXPR_S128_STORE8_LANE, EXPR_S128_STORE_MEM,
    EXPR_S128_XOR, EXPR_SELECT, EXPR_SELECT_WITH_TYPE, EXPR_STRING_AS_ITER, EXPR_STRING_AS_WTF16, EXPR_STRING_AS_WTF8,
    EXPR_STRING_COMPARE, EXPR_STRING_CONCAT, EXPR_STRING_CONST, EXPR_STRING_ENCODE_LOSSY_UTF8,
    EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY, EXPR_STRING_ENCODE_UTF8, EXPR_STRING_ENCODE_UTF8_ARRAY,
    EXPR_STRING_ENCODE_WTF16, EXPR_STRING_ENCODE_WTF16_ARRAY, EXPR_STRING_ENCODE_WTF8, EXPR_STRING_ENCODE_WTF8_ARRAY,
    EXPR_STRING_EQ, EXPR_STRING_FROM_CODE_POINT, EXPR_STRING_HASH, EXPR_STRING_IS_USV_SEQUENCE,
    EXPR_STRING_MEASURE_UTF8, EXPR_STRING_MEASURE_WTF16, EXPR_STRING_MEASURE_WTF8, EXPR_STRING_NEW_LOSSY_UTF8,
    EXPR_STRING_NEW_LOSSY_UTF8_ARRAY, EXPR_STRING_NEW_UTF8, EXPR_STRING_NEW_UTF8_ARRAY, EXPR_STRING_NEW_UTF8_ARRAY_TRY,
    EXPR_STRING_NEW_UTF8_TRY, EXPR_STRING_NEW_WTF16, EXPR_STRING_NEW_WTF16_ARRAY, EXPR_STRING_NEW_WTF8,
    EXPR_STRING_NEW_WTF8_ARRAY, EXPR_STRING_VIEW_ITER_ADVANCE, EXPR_STRING_VIEW_ITER_NEXT,
    EXPR_STRING_VIEW_ITER_REWIND, EXPR_STRING_VIEW_ITER_SLICE, EXPR_STRING_VIEW_WTF16_ENCODE,
    EXPR_STRING_VIEW_WTF16_GET_CODEUNIT, EXPR_STRING_VIEW_WTF16_LENGTH, EXPR_STRING_VIEW_WTF16_SLICE,
    EXPR_STRING_VIEW_WTF8_ADVANCE, EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8, EXPR_STRING_VIEW_WTF8_ENCODE_UTF8,
    EXPR_STRING_VIEW_WTF8_ENCODE_WTF8, EXPR_STRING_VIEW_WTF8_SLICE, EXPR_STRUCT_ATOMIC_ADD, EXPR_STRUCT_ATOMIC_AND,
    EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE, EXPR_STRUCT_ATOMIC_EXCHANGE, EXPR_STRUCT_ATOMIC_GET, EXPR_STRUCT_ATOMIC_GET_S,
    EXPR_STRUCT_ATOMIC_GET_U, EXPR_STRUCT_ATOMIC_OR, EXPR_STRUCT_ATOMIC_SET, EXPR_STRUCT_ATOMIC_SUB,
    EXPR_STRUCT_ATOMIC_XOR, EXPR_STRUCT_GET, EXPR_STRUCT_GET_S, EXPR_STRUCT_GET_U, EXPR_STRUCT_NEW,
    EXPR_STRUCT_NEW_DEFAULT, EXPR_STRUCT_NEW_DEFAULT_DESC, EXPR_STRUCT_NEW_DESC, EXPR_STRUCT_SET, EXPR_STRUCT_WAIT,
    EXPR_SUSPEND, EXPR_SWITCH, EXPR_TABLE_COPY, EXPR_TABLE_FILL, EXPR_TABLE_GET, EXPR_TABLE_GROW, EXPR_TABLE_INIT,
    EXPR_TABLE_SET, EXPR_TABLE_SIZE, EXPR_THROW, EXPR_THROW_REF, EXPR_TRY, EXPR_TRY_TABLE, EXPR_UNREACHABLE,
    EXPR_V128_ANY_TRUE, EXPR_WAITQUEUE_NEW, EXPR_WAITQUEUE_NOTIFY, GC_PREFIX, NUMERIC_PREFIX, SIMD_PREFIX, WasmOpcode,
    WasmOpcodes,
};
use crate::tools::wasm::mjsunit_module_disassembler_impl::MjsunitImmediatesPrinter;

impl WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }> {
    /// Returns the length of the opcode under {pc}.
    #[inline]
    pub unsafe fn opcode_length_full_validation_tag_mjsunit_immediates_printer(
        decoder: *mut Self,
        pc: *const u8,
        ios: *mut MjsunitImmediatesPrinter,
    ) -> u32 {
        let mut opcode = *pc as WasmOpcode;
        let acquire_release_atomic_enabled = true;
        match opcode {
            // ********* Control opcodes *********
            EXPR_UNREACHABLE
            | EXPR_NOP
            | EXPR_NOP_FOR_TESTING_UNSUPPORTED_IN_LIFTOFF
            | EXPR_ELSE
            | EXPR_END
            | EXPR_RETURN => return 1,
            EXPR_TRY | EXPR_IF | EXPR_LOOP | EXPR_BLOCK => {
                rt::local!(
                    imm = BlockTypeImmediate::construct_full_validation_tag(
                        WasmEnabledFeatures::all(),
                        (*decoder).detected,
                        decoder as *mut Decoder,
                        pc.add(1)
                    )
                );
                MjsunitImmediatesPrinter::block_type(ios, imm);
                return 1u32.wrapping_add((*imm).length);
            }
            EXPR_RETHROW | EXPR_BR | EXPR_BR_IF | EXPR_BR_ON_NULL | EXPR_BR_ON_NON_NULL | EXPR_DELEGATE => {
                let mut imm = BranchDepthImmediate::new_full_validation_tag(decoder as *mut Decoder, pc.add(1));
                MjsunitImmediatesPrinter::branch_depth(ios, imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_BR_TABLE => {
                let mut imm = BranchTableImmediate::new_full_validation_tag(decoder as *mut Decoder, pc.add(1));
                MjsunitImmediatesPrinter::branch_table(ios, &raw mut imm);
                let mut iterator =
                    BranchTableIterator::<FullValidationTag>::new(decoder as *mut Decoder, &raw const imm);
                while BranchTableIterator::<FullValidationTag>::has_next(&raw const iterator) {
                    BranchTableIterator::<FullValidationTag>::next(&raw mut iterator);
                }
                return 1u32.wrapping_add(BranchTableIterator::<FullValidationTag>::length(&raw const iterator));
            }
            EXPR_TRY_TABLE => {
                rt::local!(
                    block_type_imm = BlockTypeImmediate::construct_full_validation_tag(
                        WasmEnabledFeatures::all(),
                        (*decoder).detected,
                        decoder as *mut Decoder,
                        pc.add(1)
                    )
                );
                MjsunitImmediatesPrinter::block_type(ios, block_type_imm);
                let mut try_table_imm = BranchTableImmediate::new_full_validation_tag(
                    decoder as *mut Decoder,
                    pc.add(1).offset((*block_type_imm).length as isize),
                );
                MjsunitImmediatesPrinter::try_table(ios, &raw mut try_table_imm);
                let mut iterator =
                    TryTableIterator::<FullValidationTag>::new(decoder as *mut Decoder, &raw const try_table_imm);
                while TryTableIterator::<FullValidationTag>::has_next(&raw const iterator) {
                    TryTableIterator::<FullValidationTag>::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add((*block_type_imm).length)
                    .wrapping_add(TryTableIterator::<FullValidationTag>::length(&raw const iterator));
            }
            EXPR_THROW | EXPR_CATCH => {
                let mut imm =
                    TagIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::tag_index(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_THROW_REF => return 1,
            // ********* Sign extension opcodes *********
            EXPR_I32_S_EXTEND_I8
            | EXPR_I32_S_EXTEND_I16
            | EXPR_I64_S_EXTEND_I8
            | EXPR_I64_S_EXTEND_I16
            | EXPR_I64_S_EXTEND_I32 => return 1,
            // ********* Core stack switching *******
            EXPR_CONT_NEW => {
                let mut imm =
                    ContIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_CONT_BIND => {
                let mut src =
                    ContIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut src.base);
                let mut dst = ContIndexImmediate::new::<FullValidationTag>(
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize),
                    Self::VALIDATE,
                );
                MjsunitImmediatesPrinter::type_index(ios, &raw mut dst.base);
                return 1u32.wrapping_add(src.base.length).wrapping_add(dst.base.length);
            }
            EXPR_SUSPEND => {
                let mut imm =
                    TagIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::tag_index(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_RESUME => {
                let mut src =
                    ContIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut src.base);
                let mut handler_table = EffectHandlerTableImmediate::new_2(
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize),
                );
                MjsunitImmediatesPrinter::effect_handler_table(ios, &raw mut handler_table);
                let mut iterator = EffectHandlerTableIterator::<FullValidationTag>::new(
                    decoder as *mut Decoder,
                    &raw const handler_table,
                );
                while EffectHandlerTableIterator::<FullValidationTag>::has_next(&raw const iterator) {
                    EffectHandlerTableIterator::<FullValidationTag>::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(src.base.length)
                    .wrapping_add(EffectHandlerTableIterator::<FullValidationTag>::length(&raw const iterator));
            }
            EXPR_RESUME_THROW => {
                let mut src =
                    ContIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut src.base);
                let mut event = TagIndexImmediate::new::<FullValidationTag>(
                    decoder as *mut Decoder,
                    pc.offset(src.base.length as isize).add(1),
                    Self::VALIDATE,
                );
                MjsunitImmediatesPrinter::tag_index(ios, &raw mut event);
                let mut handler_table = EffectHandlerTableImmediate::new_2(
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize).offset(event.base.length as isize),
                );
                MjsunitImmediatesPrinter::effect_handler_table(ios, &raw mut handler_table);
                let mut iterator = EffectHandlerTableIterator::<FullValidationTag>::new(
                    decoder as *mut Decoder,
                    &raw const handler_table,
                );
                while EffectHandlerTableIterator::<FullValidationTag>::has_next(&raw const iterator) {
                    EffectHandlerTableIterator::<FullValidationTag>::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(src.base.length)
                    .wrapping_add(event.base.length)
                    .wrapping_add(EffectHandlerTableIterator::<FullValidationTag>::length(&raw const iterator));
            }
            EXPR_RESUME_THROW_REF => {
                let mut src =
                    ContIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut src.base);
                let mut handler_table = EffectHandlerTableImmediate::new_2(
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize),
                );
                MjsunitImmediatesPrinter::effect_handler_table(ios, &raw mut handler_table);
                let mut iterator = EffectHandlerTableIterator::<FullValidationTag>::new(
                    decoder as *mut Decoder,
                    &raw const handler_table,
                );
                while EffectHandlerTableIterator::<FullValidationTag>::has_next(&raw const iterator) {
                    EffectHandlerTableIterator::<FullValidationTag>::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(src.base.length)
                    .wrapping_add(EffectHandlerTableIterator::<FullValidationTag>::length(&raw const iterator));
            }
            EXPR_SWITCH => {
                let mut src =
                    ContIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut src.base);
                let mut tag = TagIndexImmediate::new::<FullValidationTag>(
                    decoder as *mut Decoder,
                    pc.offset(src.base.length as isize).add(1),
                    Self::VALIDATE,
                );
                MjsunitImmediatesPrinter::tag_index(ios, &raw mut tag);
                return 1u32.wrapping_add(src.base.length).wrapping_add(tag.base.length);
            }
            // ********* Misc opcodes *********
            EXPR_CALL_FUNCTION | EXPR_RETURN_CALL => {
                let mut imm =
                    CallFunctionImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::function_index(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_CALL_INDIRECT | EXPR_RETURN_CALL_INDIRECT => {
                let mut imm =
                    CallIndirectImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::call_indirect(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_CALL_REF | EXPR_RETURN_CALL_REF => {
                let mut imm =
                    SigIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::type_index(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_DROP | EXPR_SELECT | EXPR_CATCH_ALL | EXPR_REF_EQ => return 1,
            EXPR_SELECT_WITH_TYPE => {
                let mut imm = SelectTypeImmediate::new_full_validation_tag(
                    WasmEnabledFeatures::all(),
                    (*decoder).detected,
                    decoder as *mut Decoder,
                    pc.add(1),
                );
                MjsunitImmediatesPrinter::select_type(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_LOCAL_GET | EXPR_LOCAL_SET | EXPR_LOCAL_TEE => {
                let mut imm = IndexImmediate::new_full_validation_tag(
                    decoder as *mut Decoder,
                    pc.add(1),
                    c"local index".as_ptr(),
                );
                MjsunitImmediatesPrinter::local_index(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_GLOBAL_GET | EXPR_GLOBAL_SET => {
                let mut imm =
                    GlobalIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::global_index(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_TABLE_GET | EXPR_TABLE_SET => {
                let mut imm =
                    TableIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::table_index(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            EXPR_I32_CONST => {
                let mut imm = ImmI32Immediate::new_full_validation_tag(decoder as *mut Decoder, pc.add(1));
                MjsunitImmediatesPrinter::i32_const(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_I64_CONST => {
                let mut imm = ImmI64Immediate::new_full_validation_tag(decoder as *mut Decoder, pc.add(1));
                MjsunitImmediatesPrinter::i64_const(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_F32_CONST => {
                let mut imm = ImmF32Immediate::new_full_validation_tag(decoder as *mut Decoder, pc.add(1));
                MjsunitImmediatesPrinter::f32_const(ios, &raw mut imm);
                return 5;
            }
            EXPR_F64_CONST => {
                let mut imm = ImmF64Immediate::new_full_validation_tag(decoder as *mut Decoder, pc.add(1));
                MjsunitImmediatesPrinter::f64_const(ios, &raw mut imm);
                return 9;
            }
            EXPR_REF_NULL => {
                let mut imm = HeapTypeImmediate::new::<FullValidationTag>(
                    WasmEnabledFeatures::all(),
                    (*decoder).detected,
                    decoder as *mut Decoder,
                    pc.add(1),
                );
                MjsunitImmediatesPrinter::heap_type_heap_type_immediate(ios, imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_REF_IS_NULL | EXPR_REF_AS_NON_NULL => return 1,
            EXPR_REF_FUNC => {
                let mut imm = IndexImmediate::new_full_validation_tag(
                    decoder as *mut Decoder,
                    pc.add(1),
                    c"function index".as_ptr(),
                );
                MjsunitImmediatesPrinter::function_index(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            EXPR_I32_ADD
            | EXPR_I32_SUB
            | EXPR_I32_MUL
            | EXPR_I64_ADD
            | EXPR_I64_SUB
            | EXPR_I64_MUL
            | EXPR_I32_EQZ
            | EXPR_I32_EQ
            | EXPR_I32_NE
            | EXPR_I32_LT_S
            | EXPR_I32_LT_U
            | EXPR_I32_GT_S
            | EXPR_I32_GT_U
            | EXPR_I32_LE_S
            | EXPR_I32_LE_U
            | EXPR_I32_GE_S
            | EXPR_I32_GE_U
            | EXPR_I64_EQZ
            | EXPR_I64_EQ
            | EXPR_I64_NE
            | EXPR_I64_LT_S
            | EXPR_I64_LT_U
            | EXPR_I64_GT_S
            | EXPR_I64_GT_U
            | EXPR_I64_LE_S
            | EXPR_I64_LE_U
            | EXPR_I64_GE_S
            | EXPR_I64_GE_U
            | EXPR_F32_EQ
            | EXPR_F32_NE
            | EXPR_F32_LT
            | EXPR_F32_GT
            | EXPR_F32_LE
            | EXPR_F32_GE
            | EXPR_F64_EQ
            | EXPR_F64_NE
            | EXPR_F64_LT
            | EXPR_F64_GT
            | EXPR_F64_LE
            | EXPR_F64_GE
            | EXPR_I32_CLZ
            | EXPR_I32_CTZ
            | EXPR_I32_POPCNT
            | EXPR_I32_DIV_S
            | EXPR_I32_DIV_U
            | EXPR_I32_REM_S
            | EXPR_I32_REM_U
            | EXPR_I32_AND
            | EXPR_I32_IOR
            | EXPR_I32_XOR
            | EXPR_I32_SHL
            | EXPR_I32_SHR_S
            | EXPR_I32_SHR_U
            | EXPR_I32_ROL
            | EXPR_I32_ROR
            | EXPR_I64_CLZ
            | EXPR_I64_CTZ
            | EXPR_I64_POPCNT
            | EXPR_I64_DIV_S
            | EXPR_I64_DIV_U
            | EXPR_I64_REM_S
            | EXPR_I64_REM_U
            | EXPR_I64_AND
            | EXPR_I64_IOR
            | EXPR_I64_XOR
            | EXPR_I64_SHL
            | EXPR_I64_SHR_S
            | EXPR_I64_SHR_U
            | EXPR_I64_ROL
            | EXPR_I64_ROR
            | EXPR_F32_ABS
            | EXPR_F32_NEG
            | EXPR_F32_CEIL
            | EXPR_F32_FLOOR
            | EXPR_F32_TRUNC
            | EXPR_F32_NEAREST_INT
            | EXPR_F32_SQRT
            | EXPR_F32_ADD
            | EXPR_F32_SUB
            | EXPR_F32_MUL
            | EXPR_F32_DIV
            | EXPR_F32_MIN
            | EXPR_F32_MAX
            | EXPR_F32_COPY_SIGN
            | EXPR_F64_ABS
            | EXPR_F64_NEG
            | EXPR_F64_CEIL
            | EXPR_F64_FLOOR
            | EXPR_F64_TRUNC
            | EXPR_F64_NEAREST_INT
            | EXPR_F64_SQRT
            | EXPR_F64_ADD
            | EXPR_F64_SUB
            | EXPR_F64_MUL
            | EXPR_F64_DIV
            | EXPR_F64_MIN
            | EXPR_F64_MAX
            | EXPR_F64_COPY_SIGN
            | EXPR_I32_CONVERT_I64
            | EXPR_I32_S_CONVERT_F32
            | EXPR_I32_U_CONVERT_F32
            | EXPR_I32_S_CONVERT_F64
            | EXPR_I32_U_CONVERT_F64
            | EXPR_I64_S_CONVERT_I32
            | EXPR_I64_U_CONVERT_I32
            | EXPR_I64_S_CONVERT_F32
            | EXPR_I64_U_CONVERT_F32
            | EXPR_I64_S_CONVERT_F64
            | EXPR_I64_U_CONVERT_F64
            | EXPR_F32_S_CONVERT_I32
            | EXPR_F32_U_CONVERT_I32
            | EXPR_F32_S_CONVERT_I64
            | EXPR_F32_U_CONVERT_I64
            | EXPR_F32_CONVERT_F64
            | EXPR_F64_S_CONVERT_I32
            | EXPR_F64_U_CONVERT_I32
            | EXPR_F64_S_CONVERT_I64
            | EXPR_F64_U_CONVERT_I64
            | EXPR_F64_CONVERT_F32
            | EXPR_I32_REINTERPRET_F32
            | EXPR_I64_REINTERPRET_F64
            | EXPR_F32_REINTERPRET_I32
            | EXPR_F64_REINTERPRET_I64 => return 1,
            EXPR_I32_LOAD_MEM
            | EXPR_I64_LOAD_MEM
            | EXPR_F32_LOAD_MEM
            | EXPR_F64_LOAD_MEM
            | EXPR_I32_LOAD_MEM8_S
            | EXPR_I32_LOAD_MEM8_U
            | EXPR_I32_LOAD_MEM16_S
            | EXPR_I32_LOAD_MEM16_U
            | EXPR_I64_LOAD_MEM8_S
            | EXPR_I64_LOAD_MEM8_U
            | EXPR_I64_LOAD_MEM16_S
            | EXPR_I64_LOAD_MEM16_U
            | EXPR_I64_LOAD_MEM32_S
            | EXPR_I64_LOAD_MEM32_U
            | EXPR_F32_LOAD_MEM_F16
            | EXPR_I32_STORE_MEM
            | EXPR_I64_STORE_MEM
            | EXPR_F32_STORE_MEM
            | EXPR_F64_STORE_MEM
            | EXPR_I32_STORE_MEM8
            | EXPR_I32_STORE_MEM16
            | EXPR_I64_STORE_MEM8
            | EXPR_I64_STORE_MEM16
            | EXPR_I64_STORE_MEM32
            | EXPR_F32_STORE_MEM_F16 => {
                rt::local!(
                    imm = MemoryAccessImmediate::construct_full_validation_tag(
                        decoder as *mut Decoder,
                        pc.add(1),
                        u32::MAX,
                        acquire_release_atomic_enabled,
                        MemoryAccessImmediateKind::NonAtomic
                    )
                );
                MjsunitImmediatesPrinter::memory_access(ios, imm);
                return 1u32.wrapping_add((*imm).length);
            }
            // clang-format on
            EXPR_MEMORY_GROW | EXPR_MEMORY_SIZE => {
                let mut imm =
                    MemoryIndexImmediate::new::<FullValidationTag>(decoder as *mut Decoder, pc.add(1), Self::VALIDATE);
                MjsunitImmediatesPrinter::memory_index(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            // ********* Prefixed opcodes *********
            NUMERIC_PREFIX => {
                let t = Decoder::read_prefixed_opcode_full_validation_tag(decoder as *mut Decoder, pc);
                opcode = t.first;
                let length = t.second;
                match opcode {
                    EXPR_I32_S_CONVERT_SAT_F32
                    | EXPR_I32_U_CONVERT_SAT_F32
                    | EXPR_I32_S_CONVERT_SAT_F64
                    | EXPR_I32_U_CONVERT_SAT_F64
                    | EXPR_I64_S_CONVERT_SAT_F32
                    | EXPR_I64_U_CONVERT_SAT_F32
                    | EXPR_I64_S_CONVERT_SAT_F64
                    | EXPR_I64_U_CONVERT_SAT_F64
                    | EXPR_I64_ADD128
                    | EXPR_I64_SUB128
                    | EXPR_I64_MUL_WIDE_S
                    | EXPR_I64_MUL_WIDE_U => return length,
                    EXPR_MEMORY_INIT => {
                        let mut imm = MemoryInitImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::memory_init(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_DATA_DROP => {
                        let mut imm = IndexImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            c"data segment index".as_ptr(),
                        );
                        MjsunitImmediatesPrinter::data_segment_index(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_MEMORY_COPY => {
                        let mut imm = MemoryCopyImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::memory_copy(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_MEMORY_FILL => {
                        let mut imm = MemoryIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::memory_index(ios, &raw mut imm);
                        return length.wrapping_add(imm.base.length);
                    }
                    EXPR_TABLE_INIT => {
                        let mut imm = TableInitImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::table_init(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_ELEM_DROP => {
                        let mut imm = IndexImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            c"element segment index".as_ptr(),
                        );
                        MjsunitImmediatesPrinter::elem_segment_index(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_TABLE_COPY => {
                        let mut imm = TableCopyImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::table_copy(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_TABLE_GROW | EXPR_TABLE_SIZE | EXPR_TABLE_FILL => {
                        let mut imm = TableIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::table_index(ios, &raw mut imm);
                        return length.wrapping_add(imm.base.length);
                    }
                    EXPR_F32_LOAD_MEM_F16 | EXPR_F32_STORE_MEM_F16 => {
                        rt::local!(
                            imm = MemoryAccessImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize),
                                u32::MAX,
                                acquire_release_atomic_enabled,
                                MemoryAccessImmediateKind::NonAtomic
                            )
                        );
                        MjsunitImmediatesPrinter::memory_access(ios, imm);
                        return length.wrapping_add((*imm).length);
                    }
                    _ => {
                        // This path is only possible if we are validating.
                        Self::decode_error_str_str_2(decoder, pc, c"invalid numeric opcode".as_ptr());
                        return length;
                    }
                }
            }
            SIMD_PREFIX => {
                let t = Decoder::read_prefixed_opcode_full_validation_tag(decoder as *mut Decoder, pc);
                opcode = t.first;
                let length = t.second;
                match opcode {
                    EXPR_I8X16_SWIZZLE
                    | EXPR_I8X16_SPLAT
                    | EXPR_I16X8_SPLAT
                    | EXPR_I32X4_SPLAT
                    | EXPR_I64X2_SPLAT
                    | EXPR_F32X4_SPLAT
                    | EXPR_F64X2_SPLAT
                    | EXPR_I8X16_EQ
                    | EXPR_I8X16_NE
                    | EXPR_I8X16_LT_S
                    | EXPR_I8X16_LT_U
                    | EXPR_I8X16_GT_S
                    | EXPR_I8X16_GT_U
                    | EXPR_I8X16_LE_S
                    | EXPR_I8X16_LE_U
                    | EXPR_I8X16_GE_S
                    | EXPR_I8X16_GE_U
                    | EXPR_I16X8_EQ
                    | EXPR_I16X8_NE
                    | EXPR_I16X8_LT_S
                    | EXPR_I16X8_LT_U
                    | EXPR_I16X8_GT_S
                    | EXPR_I16X8_GT_U
                    | EXPR_I16X8_LE_S
                    | EXPR_I16X8_LE_U
                    | EXPR_I16X8_GE_S
                    | EXPR_I16X8_GE_U
                    | EXPR_I32X4_EQ
                    | EXPR_I32X4_NE
                    | EXPR_I32X4_LT_S
                    | EXPR_I32X4_LT_U
                    | EXPR_I32X4_GT_S
                    | EXPR_I32X4_GT_U
                    | EXPR_I32X4_LE_S
                    | EXPR_I32X4_LE_U
                    | EXPR_I32X4_GE_S
                    | EXPR_I32X4_GE_U
                    | EXPR_F32X4_EQ
                    | EXPR_F32X4_NE
                    | EXPR_F32X4_LT
                    | EXPR_F32X4_GT
                    | EXPR_F32X4_LE
                    | EXPR_F32X4_GE
                    | EXPR_F64X2_EQ
                    | EXPR_F64X2_NE
                    | EXPR_F64X2_LT
                    | EXPR_F64X2_GT
                    | EXPR_F64X2_LE
                    | EXPR_F64X2_GE
                    | EXPR_S128_NOT
                    | EXPR_S128_AND
                    | EXPR_S128_AND_NOT
                    | EXPR_S128_OR
                    | EXPR_S128_XOR
                    | EXPR_S128_SELECT
                    | EXPR_V128_ANY_TRUE
                    | EXPR_F32X4_DEMOTE_F64X2_ZERO
                    | EXPR_F64X2_PROMOTE_LOW_F32X4
                    | EXPR_I8X16_ABS
                    | EXPR_I8X16_NEG
                    | EXPR_I8X16_POPCNT
                    | EXPR_I8X16_ALL_TRUE
                    | EXPR_I8X16_BIT_MASK
                    | EXPR_I8X16_S_CONVERT_I16X8
                    | EXPR_I8X16_U_CONVERT_I16X8
                    | EXPR_F32X4_CEIL
                    | EXPR_F32X4_FLOOR
                    | EXPR_F32X4_TRUNC
                    | EXPR_F32X4_NEAREST_INT
                    | EXPR_I8X16_SHL
                    | EXPR_I8X16_SHR_S
                    | EXPR_I8X16_SHR_U
                    | EXPR_I8X16_ADD
                    | EXPR_I8X16_ADD_SAT_S
                    | EXPR_I8X16_ADD_SAT_U
                    | EXPR_I8X16_SUB
                    | EXPR_I8X16_SUB_SAT_S
                    | EXPR_I8X16_SUB_SAT_U
                    | EXPR_F64X2_CEIL
                    | EXPR_F64X2_FLOOR
                    | EXPR_I8X16_MIN_S
                    | EXPR_I8X16_MIN_U
                    | EXPR_I8X16_MAX_S
                    | EXPR_I8X16_MAX_U
                    | EXPR_F64X2_TRUNC
                    | EXPR_I8X16_ROUNDING_AVERAGE_U
                    | EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S
                    | EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U
                    | EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S
                    | EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U
                    | EXPR_I16X8_ABS
                    | EXPR_I16X8_NEG
                    | EXPR_I16X8_Q15_MUL_R_SAT_S
                    | EXPR_I16X8_ALL_TRUE
                    | EXPR_I16X8_BIT_MASK
                    | EXPR_I16X8_S_CONVERT_I32X4
                    | EXPR_I16X8_U_CONVERT_I32X4
                    | EXPR_I16X8_S_CONVERT_I8X16_LOW
                    | EXPR_I16X8_S_CONVERT_I8X16_HIGH
                    | EXPR_I16X8_U_CONVERT_I8X16_LOW
                    | EXPR_I16X8_U_CONVERT_I8X16_HIGH
                    | EXPR_I16X8_SHL
                    | EXPR_I16X8_SHR_S
                    | EXPR_I16X8_SHR_U
                    | EXPR_I16X8_ADD
                    | EXPR_I16X8_ADD_SAT_S
                    | EXPR_I16X8_ADD_SAT_U
                    | EXPR_I16X8_SUB
                    | EXPR_I16X8_SUB_SAT_S
                    | EXPR_I16X8_SUB_SAT_U
                    | EXPR_F64X2_NEAREST_INT
                    | EXPR_I16X8_MUL
                    | EXPR_I16X8_MIN_S
                    | EXPR_I16X8_MIN_U
                    | EXPR_I16X8_MAX_S
                    | EXPR_I16X8_MAX_U
                    | EXPR_I16X8_ROUNDING_AVERAGE_U
                    | EXPR_I16X8_EXT_MUL_LOW_I8X16_S
                    | EXPR_I16X8_EXT_MUL_HIGH_I8X16_S
                    | EXPR_I16X8_EXT_MUL_LOW_I8X16_U
                    | EXPR_I16X8_EXT_MUL_HIGH_I8X16_U
                    | EXPR_I32X4_ABS
                    | EXPR_I32X4_NEG
                    | EXPR_I32X4_ALL_TRUE
                    | EXPR_I32X4_BIT_MASK
                    | EXPR_I32X4_S_CONVERT_I16X8_LOW
                    | EXPR_I32X4_S_CONVERT_I16X8_HIGH
                    | EXPR_I32X4_U_CONVERT_I16X8_LOW
                    | EXPR_I32X4_U_CONVERT_I16X8_HIGH
                    | EXPR_I32X4_SHL
                    | EXPR_I32X4_SHR_S
                    | EXPR_I32X4_SHR_U
                    | EXPR_I32X4_ADD
                    | EXPR_I32X4_SUB
                    | EXPR_I32X4_MUL
                    | EXPR_I32X4_MIN_S
                    | EXPR_I32X4_MIN_U
                    | EXPR_I32X4_MAX_S
                    | EXPR_I32X4_MAX_U
                    | EXPR_I32X4_DOT_I16X8_S
                    | EXPR_I32X4_EXT_MUL_LOW_I16X8_S
                    | EXPR_I32X4_EXT_MUL_HIGH_I16X8_S
                    | EXPR_I32X4_EXT_MUL_LOW_I16X8_U
                    | EXPR_I32X4_EXT_MUL_HIGH_I16X8_U
                    | EXPR_I64X2_ABS
                    | EXPR_I64X2_NEG
                    | EXPR_I64X2_ALL_TRUE
                    | EXPR_I64X2_BIT_MASK
                    | EXPR_I64X2_S_CONVERT_I32X4_LOW
                    | EXPR_I64X2_S_CONVERT_I32X4_HIGH
                    | EXPR_I64X2_U_CONVERT_I32X4_LOW
                    | EXPR_I64X2_U_CONVERT_I32X4_HIGH
                    | EXPR_I64X2_SHL
                    | EXPR_I64X2_SHR_S
                    | EXPR_I64X2_SHR_U
                    | EXPR_I64X2_ADD
                    | EXPR_I64X2_SUB
                    | EXPR_I64X2_MUL
                    | EXPR_I64X2_EQ
                    | EXPR_I64X2_NE
                    | EXPR_I64X2_LT_S
                    | EXPR_I64X2_GT_S
                    | EXPR_I64X2_LE_S
                    | EXPR_I64X2_GE_S
                    | EXPR_I64X2_EXT_MUL_LOW_I32X4_S
                    | EXPR_I64X2_EXT_MUL_HIGH_I32X4_S
                    | EXPR_I64X2_EXT_MUL_LOW_I32X4_U
                    | EXPR_I64X2_EXT_MUL_HIGH_I32X4_U
                    | EXPR_F32X4_ABS
                    | EXPR_F32X4_NEG
                    | EXPR_F32X4_SQRT
                    | EXPR_F32X4_ADD
                    | EXPR_F32X4_SUB
                    | EXPR_F32X4_MUL
                    | EXPR_F32X4_DIV
                    | EXPR_F32X4_MIN
                    | EXPR_F32X4_MAX
                    | EXPR_F32X4_PMIN
                    | EXPR_F32X4_PMAX
                    | EXPR_F64X2_ABS
                    | EXPR_F64X2_NEG
                    | EXPR_F64X2_SQRT
                    | EXPR_F64X2_ADD
                    | EXPR_F64X2_SUB
                    | EXPR_F64X2_MUL
                    | EXPR_F64X2_DIV
                    | EXPR_F64X2_MIN
                    | EXPR_F64X2_MAX
                    | EXPR_F64X2_PMIN
                    | EXPR_F64X2_PMAX
                    | EXPR_I32X4_S_CONVERT_F32X4
                    | EXPR_I32X4_U_CONVERT_F32X4
                    | EXPR_F32X4_S_CONVERT_I32X4
                    | EXPR_F32X4_U_CONVERT_I32X4
                    | EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO
                    | EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO
                    | EXPR_F64X2_CONVERT_LOW_I32X4_S
                    | EXPR_F64X2_CONVERT_LOW_I32X4_U
                    | EXPR_I8X16_RELAXED_SWIZZLE
                    | EXPR_I32X4_RELAXED_TRUNC_F32X4_S
                    | EXPR_I32X4_RELAXED_TRUNC_F32X4_U
                    | EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO
                    | EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO
                    | EXPR_F32X4_QFMA
                    | EXPR_F32X4_QFMS
                    | EXPR_F64X2_QFMA
                    | EXPR_F64X2_QFMS
                    | EXPR_I8X16_RELAXED_LANE_SELECT
                    | EXPR_I16X8_RELAXED_LANE_SELECT
                    | EXPR_I32X4_RELAXED_LANE_SELECT
                    | EXPR_I64X2_RELAXED_LANE_SELECT
                    | EXPR_F32X4_RELAXED_MIN
                    | EXPR_F32X4_RELAXED_MAX
                    | EXPR_F64X2_RELAXED_MIN
                    | EXPR_F64X2_RELAXED_MAX
                    | EXPR_I16X8_RELAXED_Q15_MUL_RS
                    | EXPR_I16X8_DOT_I8X16_I7X16_S
                    | EXPR_I32X4_DOT_I8X16_I7X16_ADD_S
                    | EXPR_F16X8_SPLAT
                    | EXPR_F16X8_ABS
                    | EXPR_F16X8_NEG
                    | EXPR_F16X8_SQRT
                    | EXPR_F16X8_CEIL
                    | EXPR_F16X8_FLOOR
                    | EXPR_F16X8_TRUNC
                    | EXPR_F16X8_NEAREST_INT
                    | EXPR_F16X8_EQ
                    | EXPR_F16X8_NE
                    | EXPR_F16X8_LT
                    | EXPR_F16X8_GT
                    | EXPR_F16X8_LE
                    | EXPR_F16X8_GE
                    | EXPR_F16X8_ADD
                    | EXPR_F16X8_SUB
                    | EXPR_F16X8_MUL
                    | EXPR_F16X8_DIV
                    | EXPR_F16X8_MIN
                    | EXPR_F16X8_MAX
                    | EXPR_F16X8_PMIN
                    | EXPR_F16X8_PMAX
                    | EXPR_I16X8_S_CONVERT_F16X8
                    | EXPR_I16X8_U_CONVERT_F16X8
                    | EXPR_F16X8_S_CONVERT_I16X8
                    | EXPR_F16X8_U_CONVERT_I16X8
                    | EXPR_F16X8_DEMOTE_F32X4_ZERO
                    | EXPR_F16X8_DEMOTE_F64X2_ZERO
                    | EXPR_F32X4_PROMOTE_LOW_F16X8
                    | EXPR_F16X8_QFMA
                    | EXPR_F16X8_QFMS => return length,
                    EXPR_I8X16_EXTRACT_LANE_S
                    | EXPR_I8X16_EXTRACT_LANE_U
                    | EXPR_I16X8_EXTRACT_LANE_S
                    | EXPR_I16X8_EXTRACT_LANE_U
                    | EXPR_I32X4_EXTRACT_LANE
                    | EXPR_I64X2_EXTRACT_LANE
                    | EXPR_F32X4_EXTRACT_LANE
                    | EXPR_F64X2_EXTRACT_LANE
                    | EXPR_F16X8_EXTRACT_LANE
                    | EXPR_I8X16_REPLACE_LANE
                    | EXPR_I16X8_REPLACE_LANE
                    | EXPR_I32X4_REPLACE_LANE
                    | EXPR_I64X2_REPLACE_LANE
                    | EXPR_F32X4_REPLACE_LANE
                    | EXPR_F64X2_REPLACE_LANE
                    | EXPR_F16X8_REPLACE_LANE => {
                        let mut lane_imm = SimdLaneImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                        );
                        MjsunitImmediatesPrinter::simd_lane(ios, &raw mut lane_imm);
                        return length.wrapping_add(1);
                    }
                    EXPR_S128_LOAD_MEM
                    | EXPR_S128_LOAD8X8_S
                    | EXPR_S128_LOAD8X8_U
                    | EXPR_S128_LOAD16X4_S
                    | EXPR_S128_LOAD16X4_U
                    | EXPR_S128_LOAD32X2_S
                    | EXPR_S128_LOAD32X2_U
                    | EXPR_S128_LOAD8_SPLAT
                    | EXPR_S128_LOAD16_SPLAT
                    | EXPR_S128_LOAD32_SPLAT
                    | EXPR_S128_LOAD64_SPLAT
                    | EXPR_S128_STORE_MEM
                    | EXPR_S128_LOAD32_ZERO
                    | EXPR_S128_LOAD64_ZERO => {
                        rt::local!(
                            imm = MemoryAccessImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize),
                                u32::MAX,
                                acquire_release_atomic_enabled,
                                MemoryAccessImmediateKind::NonAtomic
                            )
                        );
                        MjsunitImmediatesPrinter::memory_access(ios, imm);
                        return length.wrapping_add((*imm).length);
                    }
                    EXPR_S128_LOAD8_LANE
                    | EXPR_S128_LOAD16_LANE
                    | EXPR_S128_LOAD32_LANE
                    | EXPR_S128_LOAD64_LANE
                    | EXPR_S128_STORE8_LANE
                    | EXPR_S128_STORE16_LANE
                    | EXPR_S128_STORE32_LANE
                    | EXPR_S128_STORE64_LANE => {
                        rt::local!(
                            imm = MemoryAccessImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize),
                                u32::MAX,
                                acquire_release_atomic_enabled,
                                MemoryAccessImmediateKind::NonAtomic
                            )
                        );
                        let mut lane_imm = SimdLaneImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset((*imm).length as isize),
                        );
                        MjsunitImmediatesPrinter::memory_access(ios, imm);
                        MjsunitImmediatesPrinter::simd_lane(ios, &raw mut lane_imm);
                        // 1 more byte for lane index immediate.
                        return length.wrapping_add((*imm).length).wrapping_add(1);
                    }
                    // clang-format on
                    // Shuffles require a byte per lane, or 16 immediate bytes.
                    EXPR_S128_CONST | EXPR_I8X16_SHUFFLE => {
                        let mut imm = Simd128Immediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                        );
                        MjsunitImmediatesPrinter::s128_const(ios, &raw mut imm);
                        return length.wrapping_add(SIMD128_SIZE as u32);
                    }
                    _ => {
                        // This path is only possible if we are validating.
                        Self::decode_error_str_str_2(decoder, pc, c"invalid SIMD opcode".as_ptr());
                        return length;
                    }
                }
            }
            ATOMIC_PREFIX => {
                let t = Decoder::read_prefixed_opcode_full_validation_tag(decoder as *mut Decoder, pc);
                opcode = t.first;
                let length = t.second;
                match opcode {
                    EXPR_ATOMIC_NOTIFY
                    | EXPR_I32_ATOMIC_WAIT
                    | EXPR_I64_ATOMIC_WAIT
                    | EXPR_I32_ATOMIC_LOAD
                    | EXPR_I64_ATOMIC_LOAD
                    | EXPR_I32_ATOMIC_LOAD8_U
                    | EXPR_I32_ATOMIC_LOAD16_U
                    | EXPR_I64_ATOMIC_LOAD8_U
                    | EXPR_I64_ATOMIC_LOAD16_U
                    | EXPR_I64_ATOMIC_LOAD32_U
                    | EXPR_I32_ATOMIC_STORE
                    | EXPR_I64_ATOMIC_STORE
                    | EXPR_I32_ATOMIC_STORE8_U
                    | EXPR_I32_ATOMIC_STORE16_U
                    | EXPR_I64_ATOMIC_STORE8_U
                    | EXPR_I64_ATOMIC_STORE16_U
                    | EXPR_I64_ATOMIC_STORE32_U
                    | EXPR_I32_ATOMIC_ADD
                    | EXPR_I64_ATOMIC_ADD
                    | EXPR_I32_ATOMIC_ADD8_U
                    | EXPR_I32_ATOMIC_ADD16_U
                    | EXPR_I64_ATOMIC_ADD8_U
                    | EXPR_I64_ATOMIC_ADD16_U
                    | EXPR_I64_ATOMIC_ADD32_U
                    | EXPR_I32_ATOMIC_SUB
                    | EXPR_I64_ATOMIC_SUB
                    | EXPR_I32_ATOMIC_SUB8_U
                    | EXPR_I32_ATOMIC_SUB16_U
                    | EXPR_I64_ATOMIC_SUB8_U
                    | EXPR_I64_ATOMIC_SUB16_U
                    | EXPR_I64_ATOMIC_SUB32_U
                    | EXPR_I32_ATOMIC_AND
                    | EXPR_I64_ATOMIC_AND
                    | EXPR_I32_ATOMIC_AND8_U
                    | EXPR_I32_ATOMIC_AND16_U
                    | EXPR_I64_ATOMIC_AND8_U
                    | EXPR_I64_ATOMIC_AND16_U
                    | EXPR_I64_ATOMIC_AND32_U
                    | EXPR_I32_ATOMIC_OR
                    | EXPR_I64_ATOMIC_OR
                    | EXPR_I32_ATOMIC_OR8_U
                    | EXPR_I32_ATOMIC_OR16_U
                    | EXPR_I64_ATOMIC_OR8_U
                    | EXPR_I64_ATOMIC_OR16_U
                    | EXPR_I64_ATOMIC_OR32_U
                    | EXPR_I32_ATOMIC_XOR
                    | EXPR_I64_ATOMIC_XOR
                    | EXPR_I32_ATOMIC_XOR8_U
                    | EXPR_I32_ATOMIC_XOR16_U
                    | EXPR_I64_ATOMIC_XOR8_U
                    | EXPR_I64_ATOMIC_XOR16_U
                    | EXPR_I64_ATOMIC_XOR32_U
                    | EXPR_I32_ATOMIC_EXCHANGE
                    | EXPR_I64_ATOMIC_EXCHANGE
                    | EXPR_I32_ATOMIC_EXCHANGE8_U
                    | EXPR_I32_ATOMIC_EXCHANGE16_U
                    | EXPR_I64_ATOMIC_EXCHANGE8_U
                    | EXPR_I64_ATOMIC_EXCHANGE16_U
                    | EXPR_I64_ATOMIC_EXCHANGE32_U
                    | EXPR_I32_ATOMIC_COMPARE_EXCHANGE
                    | EXPR_I64_ATOMIC_COMPARE_EXCHANGE
                    | EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U
                    | EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U
                    | EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U
                    | EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U
                    | EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => {
                        let full_opcode = (ATOMIC_PREFIX << 8) | opcode;
                        let kind: MemoryAccessImmediateKind = if WasmOpcodes::is_atomic_rmw_opcode(full_opcode) {
                            MemoryAccessImmediateKind::AtomicRMW
                        } else {
                            MemoryAccessImmediateKind::Atomic
                        };
                        rt::local!(
                            imm = MemoryAccessImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize),
                                u32::MAX,
                                acquire_release_atomic_enabled,
                                kind
                            )
                        );
                        MjsunitImmediatesPrinter::memory_access(ios, imm);
                        return length.wrapping_add((*imm).length);
                    }
                    EXPR_ATOMIC_FENCE => {
                        rt::local!(
                            memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize)
                            )
                        );
                        MjsunitImmediatesPrinter::memory_order(ios, memory_order);
                        return length.wrapping_add(MemoryOrderImmediate::LENGTH);
                    }
                    EXPR_PUBLISH | EXPR_PAUSE | EXPR_WAITQUEUE_NEW | EXPR_WAITQUEUE_NOTIFY => return length,
                    EXPR_STRUCT_ATOMIC_GET
                    | EXPR_STRUCT_ATOMIC_GET_S
                    | EXPR_STRUCT_ATOMIC_GET_U
                    | EXPR_STRUCT_ATOMIC_SET
                    | EXPR_STRUCT_ATOMIC_ADD
                    | EXPR_STRUCT_ATOMIC_SUB
                    | EXPR_STRUCT_ATOMIC_AND
                    | EXPR_STRUCT_ATOMIC_OR
                    | EXPR_STRUCT_ATOMIC_XOR
                    | EXPR_STRUCT_ATOMIC_EXCHANGE
                    | EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE => {
                        rt::local!(
                            memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize)
                            )
                        );
                        MjsunitImmediatesPrinter::memory_order(ios, memory_order);
                        let mut field = FieldImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::field(ios, &raw mut field);
                        return length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(field.length);
                    }
                    EXPR_STRUCT_WAIT => {
                        let mut field = FieldImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::field(ios, &raw mut field);
                        return length.wrapping_add(field.length);
                    }
                    EXPR_ARRAY_WAIT => {
                        let mut array = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut array.base);
                        return length.wrapping_add(array.base.length);
                    }
                    EXPR_ARRAY_ATOMIC_GET
                    | EXPR_ARRAY_ATOMIC_GET_S
                    | EXPR_ARRAY_ATOMIC_GET_U
                    | EXPR_ARRAY_ATOMIC_SET
                    | EXPR_ARRAY_ATOMIC_ADD
                    | EXPR_ARRAY_ATOMIC_SUB
                    | EXPR_ARRAY_ATOMIC_AND
                    | EXPR_ARRAY_ATOMIC_OR
                    | EXPR_ARRAY_ATOMIC_XOR
                    | EXPR_ARRAY_ATOMIC_EXCHANGE
                    | EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => {
                        rt::local!(
                            memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                                decoder as *mut Decoder,
                                pc.offset(length as isize)
                            )
                        );
                        MjsunitImmediatesPrinter::memory_order(ios, memory_order);
                        let mut array = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut array.base);
                        return length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(array.base.length);
                    }
                    _ => {
                        // This path is only possible if we are validating.
                        Self::decode_error_str_str_2(decoder, pc, c"invalid Atomics opcode".as_ptr());
                        return length;
                    }
                }
            }
            GC_PREFIX => {
                let t = Decoder::read_prefixed_opcode_full_validation_tag(decoder as *mut Decoder, pc);
                opcode = t.first;
                let length = t.second;
                match opcode {
                    EXPR_STRUCT_NEW
                    | EXPR_STRUCT_NEW_DEFAULT
                    | EXPR_STRUCT_NEW_DESC
                    | EXPR_STRUCT_NEW_DEFAULT_DESC
                    | EXPR_REF_GET_DESC => {
                        let mut imm = StructIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut imm.base);
                        return length.wrapping_add(imm.base.length);
                    }
                    EXPR_STRUCT_GET | EXPR_STRUCT_GET_S | EXPR_STRUCT_GET_U | EXPR_STRUCT_SET => {
                        let mut imm = FieldImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::field(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_ARRAY_NEW
                    | EXPR_ARRAY_NEW_DEFAULT
                    | EXPR_ARRAY_GET
                    | EXPR_ARRAY_GET_S
                    | EXPR_ARRAY_GET_U
                    | EXPR_ARRAY_SET => {
                        let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut imm.base);
                        return length.wrapping_add(imm.base.length);
                    }
                    EXPR_ARRAY_NEW_FIXED => {
                        let mut array_imm = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        let length_imm = IndexImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(array_imm.base.length as isize),
                            c"array length".as_ptr(),
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut array_imm.base);
                        MjsunitImmediatesPrinter::length(ios, length_imm);
                        return length.wrapping_add(array_imm.base.length).wrapping_add(length_imm.length);
                    }
                    EXPR_ARRAY_COPY => {
                        let mut dst_imm = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        let mut src_imm = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(dst_imm.base.length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::array_copy(ios, &raw mut dst_imm.base, &raw mut src_imm.base);
                        return length.wrapping_add(dst_imm.base.length).wrapping_add(src_imm.base.length);
                    }
                    EXPR_ARRAY_FILL => {
                        let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut imm.base);
                        return length.wrapping_add(imm.base.length);
                    }
                    EXPR_ARRAY_NEW_DATA | EXPR_ARRAY_NEW_ELEM | EXPR_ARRAY_INIT_DATA | EXPR_ARRAY_INIT_ELEM => {
                        let mut array_imm = ArrayIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        let mut data_imm = IndexImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(array_imm.base.length as isize),
                            c"segment index".as_ptr(),
                        );
                        MjsunitImmediatesPrinter::type_index(ios, &raw mut array_imm.base);
                        if opcode == EXPR_ARRAY_NEW_DATA || opcode == EXPR_ARRAY_INIT_DATA {
                            MjsunitImmediatesPrinter::data_segment_index(ios, &raw mut data_imm);
                        } else {
                            MjsunitImmediatesPrinter::elem_segment_index(ios, &raw mut data_imm);
                        }
                        return length.wrapping_add(array_imm.base.length).wrapping_add(data_imm.length);
                    }
                    EXPR_REF_CAST
                    | EXPR_REF_CAST_NULL
                    | EXPR_REF_CAST_NOP
                    | EXPR_REF_CAST_DESC_EQ
                    | EXPR_REF_CAST_DESC_EQ_NULL
                    | EXPR_REF_TEST
                    | EXPR_REF_TEST_NULL => {
                        let mut imm = HeapTypeImmediate::new::<FullValidationTag>(
                            WasmEnabledFeatures::all(),
                            (*decoder).detected,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                        );
                        MjsunitImmediatesPrinter::heap_type_heap_type_immediate(ios, imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_BR_ON_CAST | EXPR_BR_ON_CAST_FAIL | EXPR_BR_ON_CAST_DESC_EQ | EXPR_BR_ON_CAST_DESC_EQ_FAIL => {
                        let mut flags_imm = BrOnCastImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                        );
                        let branch = BranchDepthImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(flags_imm.length as isize),
                        );
                        let source_imm = HeapTypeImmediate::new::<FullValidationTag>(
                            WasmEnabledFeatures::all(),
                            (*decoder).detected,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(flags_imm.length as isize).offset(branch.length as isize),
                        );
                        let target_imm = HeapTypeImmediate::new::<FullValidationTag>(
                            WasmEnabledFeatures::all(),
                            (*decoder).detected,
                            decoder as *mut Decoder,
                            pc.offset(length as isize)
                                .offset(flags_imm.length as isize)
                                .offset(branch.length as isize)
                                .offset(source_imm.length as isize),
                        );
                        MjsunitImmediatesPrinter::br_on_cast_flags(ios, &raw mut flags_imm);
                        MjsunitImmediatesPrinter::branch_depth(ios, branch);
                        MjsunitImmediatesPrinter::value_type(
                            ios,
                            ValueType::ref_maybe_null(
                                source_imm.type_,
                                if flags_imm.flags.src_is_null {
                                    Nullability::Nullable
                                } else {
                                    Nullability::NonNullable
                                },
                            ),
                        );
                        MjsunitImmediatesPrinter::value_type(
                            ios,
                            ValueType::ref_maybe_null(
                                target_imm.type_,
                                if flags_imm.flags.res_is_null {
                                    Nullability::Nullable
                                } else {
                                    Nullability::NonNullable
                                },
                            ),
                        );
                        return length
                            .wrapping_add(flags_imm.length)
                            .wrapping_add(branch.length)
                            .wrapping_add(source_imm.length)
                            .wrapping_add(target_imm.length);
                    }
                    EXPR_REF_I31
                    | EXPR_REF_I31_SHARED
                    | EXPR_I31_GET_S
                    | EXPR_I31_GET_U
                    | EXPR_ANY_CONVERT_EXTERN
                    | EXPR_EXTERN_CONVERT_ANY
                    | EXPR_ARRAY_LEN => return length,
                    EXPR_STRING_NEW_UTF8
                    | EXPR_STRING_NEW_UTF8_TRY
                    | EXPR_STRING_NEW_LOSSY_UTF8
                    | EXPR_STRING_NEW_WTF8
                    | EXPR_STRING_ENCODE_UTF8
                    | EXPR_STRING_ENCODE_LOSSY_UTF8
                    | EXPR_STRING_ENCODE_WTF8
                    | EXPR_STRING_VIEW_WTF8_ENCODE_UTF8
                    | EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8
                    | EXPR_STRING_VIEW_WTF8_ENCODE_WTF8
                    | EXPR_STRING_NEW_WTF16
                    | EXPR_STRING_ENCODE_WTF16
                    | EXPR_STRING_VIEW_WTF16_ENCODE => {
                        let mut imm = MemoryIndexImmediate::new::<FullValidationTag>(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::VALIDATE,
                        );
                        MjsunitImmediatesPrinter::memory_index(ios, &raw mut imm);
                        return length.wrapping_add(imm.base.length);
                    }
                    EXPR_STRING_CONST => {
                        let mut imm = StringConstImmediate::new_full_validation_tag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                        );
                        MjsunitImmediatesPrinter::string_const(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    EXPR_STRING_MEASURE_UTF8
                    | EXPR_STRING_MEASURE_WTF8
                    | EXPR_STRING_NEW_UTF8_ARRAY
                    | EXPR_STRING_NEW_UTF8_ARRAY_TRY
                    | EXPR_STRING_NEW_LOSSY_UTF8_ARRAY
                    | EXPR_STRING_NEW_WTF8_ARRAY
                    | EXPR_STRING_ENCODE_UTF8_ARRAY
                    | EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY
                    | EXPR_STRING_ENCODE_WTF8_ARRAY
                    | EXPR_STRING_MEASURE_WTF16
                    | EXPR_STRING_CONCAT
                    | EXPR_STRING_EQ
                    | EXPR_STRING_IS_USV_SEQUENCE
                    | EXPR_STRING_AS_WTF8
                    | EXPR_STRING_VIEW_WTF8_ADVANCE
                    | EXPR_STRING_VIEW_WTF8_SLICE
                    | EXPR_STRING_AS_WTF16
                    | EXPR_STRING_VIEW_WTF16_LENGTH
                    | EXPR_STRING_VIEW_WTF16_GET_CODEUNIT
                    | EXPR_STRING_VIEW_WTF16_SLICE
                    | EXPR_STRING_AS_ITER
                    | EXPR_STRING_VIEW_ITER_NEXT
                    | EXPR_STRING_VIEW_ITER_ADVANCE
                    | EXPR_STRING_VIEW_ITER_REWIND
                    | EXPR_STRING_VIEW_ITER_SLICE
                    | EXPR_STRING_NEW_WTF16_ARRAY
                    | EXPR_STRING_ENCODE_WTF16_ARRAY
                    | EXPR_STRING_COMPARE
                    | EXPR_STRING_FROM_CODE_POINT
                    | EXPR_STRING_HASH => return length,
                    _ => {
                        // This path is only possible if we are validating.
                        Self::decode_error_str_str_2(decoder, pc, c"invalid gc opcode".as_ptr());
                        return length;
                    }
                }
            }
            EXPR_I8X16_SWIZZLE
            | EXPR_I8X16_SPLAT
            | EXPR_I16X8_SPLAT
            | EXPR_I32X4_SPLAT
            | EXPR_I64X2_SPLAT
            | EXPR_F32X4_SPLAT
            | EXPR_F64X2_SPLAT
            | EXPR_I8X16_EQ
            | EXPR_I8X16_NE
            | EXPR_I8X16_LT_S
            | EXPR_I8X16_LT_U
            | EXPR_I8X16_GT_S
            | EXPR_I8X16_GT_U
            | EXPR_I8X16_LE_S
            | EXPR_I8X16_LE_U
            | EXPR_I8X16_GE_S
            | EXPR_I8X16_GE_U
            | EXPR_I16X8_EQ
            | EXPR_I16X8_NE
            | EXPR_I16X8_LT_S
            | EXPR_I16X8_LT_U
            | EXPR_I16X8_GT_S
            | EXPR_I16X8_GT_U
            | EXPR_I16X8_LE_S
            | EXPR_I16X8_LE_U
            | EXPR_I16X8_GE_S
            | EXPR_I16X8_GE_U
            | EXPR_I32X4_EQ
            | EXPR_I32X4_NE
            | EXPR_I32X4_LT_S
            | EXPR_I32X4_LT_U
            | EXPR_I32X4_GT_S
            | EXPR_I32X4_GT_U
            | EXPR_I32X4_LE_S
            | EXPR_I32X4_LE_U
            | EXPR_I32X4_GE_S
            | EXPR_I32X4_GE_U
            | EXPR_F32X4_EQ
            | EXPR_F32X4_NE
            | EXPR_F32X4_LT
            | EXPR_F32X4_GT
            | EXPR_F32X4_LE
            | EXPR_F32X4_GE
            | EXPR_F64X2_EQ
            | EXPR_F64X2_NE
            | EXPR_F64X2_LT
            | EXPR_F64X2_GT
            | EXPR_F64X2_LE
            | EXPR_F64X2_GE
            | EXPR_S128_NOT
            | EXPR_S128_AND
            | EXPR_S128_AND_NOT
            | EXPR_S128_OR
            | EXPR_S128_XOR
            | EXPR_S128_SELECT
            | EXPR_V128_ANY_TRUE
            | EXPR_F32X4_DEMOTE_F64X2_ZERO
            | EXPR_F64X2_PROMOTE_LOW_F32X4
            | EXPR_I8X16_ABS
            | EXPR_I8X16_NEG
            | EXPR_I8X16_POPCNT
            | EXPR_I8X16_ALL_TRUE
            | EXPR_I8X16_BIT_MASK
            | EXPR_I8X16_S_CONVERT_I16X8
            | EXPR_I8X16_U_CONVERT_I16X8
            | EXPR_F32X4_CEIL
            | EXPR_F32X4_FLOOR
            | EXPR_F32X4_TRUNC
            | EXPR_F32X4_NEAREST_INT
            | EXPR_I8X16_SHL
            | EXPR_I8X16_SHR_S
            | EXPR_I8X16_SHR_U
            | EXPR_I8X16_ADD
            | EXPR_I8X16_ADD_SAT_S
            | EXPR_I8X16_ADD_SAT_U
            | EXPR_I8X16_SUB
            | EXPR_I8X16_SUB_SAT_S
            | EXPR_I8X16_SUB_SAT_U
            | EXPR_F64X2_CEIL
            | EXPR_F64X2_FLOOR
            | EXPR_I8X16_MIN_S
            | EXPR_I8X16_MIN_U
            | EXPR_I8X16_MAX_S
            | EXPR_I8X16_MAX_U
            | EXPR_F64X2_TRUNC
            | EXPR_I8X16_ROUNDING_AVERAGE_U
            | EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S
            | EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U
            | EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S
            | EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U
            | EXPR_I16X8_ABS
            | EXPR_I16X8_NEG
            | EXPR_I16X8_Q15_MUL_R_SAT_S
            | EXPR_I16X8_ALL_TRUE
            | EXPR_I16X8_BIT_MASK
            | EXPR_I16X8_S_CONVERT_I32X4
            | EXPR_I16X8_U_CONVERT_I32X4
            | EXPR_I16X8_S_CONVERT_I8X16_LOW
            | EXPR_I16X8_S_CONVERT_I8X16_HIGH
            | EXPR_I16X8_U_CONVERT_I8X16_LOW
            | EXPR_I16X8_U_CONVERT_I8X16_HIGH
            | EXPR_I16X8_SHL
            | EXPR_I16X8_SHR_S
            | EXPR_I16X8_SHR_U
            | EXPR_I16X8_ADD
            | EXPR_I16X8_ADD_SAT_S
            | EXPR_I16X8_ADD_SAT_U
            | EXPR_I16X8_SUB
            | EXPR_I16X8_SUB_SAT_S
            | EXPR_I16X8_SUB_SAT_U
            | EXPR_F64X2_NEAREST_INT
            | EXPR_I16X8_MUL
            | EXPR_I16X8_MIN_S
            | EXPR_I16X8_MIN_U
            | EXPR_I16X8_MAX_S
            | EXPR_I16X8_MAX_U
            | EXPR_I16X8_ROUNDING_AVERAGE_U
            | EXPR_I16X8_EXT_MUL_LOW_I8X16_S
            | EXPR_I16X8_EXT_MUL_HIGH_I8X16_S
            | EXPR_I16X8_EXT_MUL_LOW_I8X16_U
            | EXPR_I16X8_EXT_MUL_HIGH_I8X16_U
            | EXPR_I32X4_ABS
            | EXPR_I32X4_NEG
            | EXPR_I32X4_ALL_TRUE
            | EXPR_I32X4_BIT_MASK
            | EXPR_I32X4_S_CONVERT_I16X8_LOW
            | EXPR_I32X4_S_CONVERT_I16X8_HIGH
            | EXPR_I32X4_U_CONVERT_I16X8_LOW
            | EXPR_I32X4_U_CONVERT_I16X8_HIGH
            | EXPR_I32X4_SHL
            | EXPR_I32X4_SHR_S
            | EXPR_I32X4_SHR_U
            | EXPR_I32X4_ADD
            | EXPR_I32X4_SUB
            | EXPR_I32X4_MUL
            | EXPR_I32X4_MIN_S
            | EXPR_I32X4_MIN_U
            | EXPR_I32X4_MAX_S
            | EXPR_I32X4_MAX_U
            | EXPR_I32X4_DOT_I16X8_S
            | EXPR_I32X4_EXT_MUL_LOW_I16X8_S
            | EXPR_I32X4_EXT_MUL_HIGH_I16X8_S
            | EXPR_I32X4_EXT_MUL_LOW_I16X8_U
            | EXPR_I32X4_EXT_MUL_HIGH_I16X8_U
            | EXPR_I64X2_ABS
            | EXPR_I64X2_NEG
            | EXPR_I64X2_ALL_TRUE
            | EXPR_I64X2_BIT_MASK
            | EXPR_I64X2_S_CONVERT_I32X4_LOW
            | EXPR_I64X2_S_CONVERT_I32X4_HIGH
            | EXPR_I64X2_U_CONVERT_I32X4_LOW
            | EXPR_I64X2_U_CONVERT_I32X4_HIGH
            | EXPR_I64X2_SHL
            | EXPR_I64X2_SHR_S
            | EXPR_I64X2_SHR_U
            | EXPR_I64X2_ADD
            | EXPR_I64X2_SUB
            | EXPR_I64X2_MUL
            | EXPR_I64X2_EQ
            | EXPR_I64X2_NE
            | EXPR_I64X2_LT_S
            | EXPR_I64X2_GT_S
            | EXPR_I64X2_LE_S
            | EXPR_I64X2_GE_S
            | EXPR_I64X2_EXT_MUL_LOW_I32X4_S
            | EXPR_I64X2_EXT_MUL_HIGH_I32X4_S
            | EXPR_I64X2_EXT_MUL_LOW_I32X4_U
            | EXPR_I64X2_EXT_MUL_HIGH_I32X4_U
            | EXPR_F32X4_ABS
            | EXPR_F32X4_NEG
            | EXPR_F32X4_SQRT
            | EXPR_F32X4_ADD
            | EXPR_F32X4_SUB
            | EXPR_F32X4_MUL
            | EXPR_F32X4_DIV
            | EXPR_F32X4_MIN
            | EXPR_F32X4_MAX
            | EXPR_F32X4_PMIN
            | EXPR_F32X4_PMAX
            | EXPR_F64X2_ABS
            | EXPR_F64X2_NEG
            | EXPR_F64X2_SQRT
            | EXPR_F64X2_ADD
            | EXPR_F64X2_SUB
            | EXPR_F64X2_MUL
            | EXPR_F64X2_DIV
            | EXPR_F64X2_MIN
            | EXPR_F64X2_MAX
            | EXPR_F64X2_PMIN
            | EXPR_F64X2_PMAX
            | EXPR_I32X4_S_CONVERT_F32X4
            | EXPR_I32X4_U_CONVERT_F32X4
            | EXPR_F32X4_S_CONVERT_I32X4
            | EXPR_F32X4_U_CONVERT_I32X4
            | EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO
            | EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO
            | EXPR_F64X2_CONVERT_LOW_I32X4_S
            | EXPR_F64X2_CONVERT_LOW_I32X4_U
            | EXPR_I8X16_RELAXED_SWIZZLE
            | EXPR_I32X4_RELAXED_TRUNC_F32X4_S
            | EXPR_I32X4_RELAXED_TRUNC_F32X4_U
            | EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO
            | EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO
            | EXPR_F32X4_QFMA
            | EXPR_F32X4_QFMS
            | EXPR_F64X2_QFMA
            | EXPR_F64X2_QFMS
            | EXPR_I8X16_RELAXED_LANE_SELECT
            | EXPR_I16X8_RELAXED_LANE_SELECT
            | EXPR_I32X4_RELAXED_LANE_SELECT
            | EXPR_I64X2_RELAXED_LANE_SELECT
            | EXPR_F32X4_RELAXED_MIN
            | EXPR_F32X4_RELAXED_MAX
            | EXPR_F64X2_RELAXED_MIN
            | EXPR_F64X2_RELAXED_MAX
            | EXPR_I16X8_RELAXED_Q15_MUL_RS
            | EXPR_I16X8_DOT_I8X16_I7X16_S
            | EXPR_I32X4_DOT_I8X16_I7X16_ADD_S
            | EXPR_F16X8_SPLAT
            | EXPR_F16X8_ABS
            | EXPR_F16X8_NEG
            | EXPR_F16X8_SQRT
            | EXPR_F16X8_CEIL
            | EXPR_F16X8_FLOOR
            | EXPR_F16X8_TRUNC
            | EXPR_F16X8_NEAREST_INT
            | EXPR_F16X8_EQ
            | EXPR_F16X8_NE
            | EXPR_F16X8_LT
            | EXPR_F16X8_GT
            | EXPR_F16X8_LE
            | EXPR_F16X8_GE
            | EXPR_F16X8_ADD
            | EXPR_F16X8_SUB
            | EXPR_F16X8_MUL
            | EXPR_F16X8_DIV
            | EXPR_F16X8_MIN
            | EXPR_F16X8_MAX
            | EXPR_F16X8_PMIN
            | EXPR_F16X8_PMAX
            | EXPR_I16X8_S_CONVERT_F16X8
            | EXPR_I16X8_U_CONVERT_F16X8
            | EXPR_F16X8_S_CONVERT_I16X8
            | EXPR_F16X8_U_CONVERT_I16X8
            | EXPR_F16X8_DEMOTE_F32X4_ZERO
            | EXPR_F16X8_DEMOTE_F64X2_ZERO
            | EXPR_F32X4_PROMOTE_LOW_F16X8
            | EXPR_F16X8_QFMA
            | EXPR_F16X8_QFMS
            | EXPR_I8X16_EXTRACT_LANE_S
            | EXPR_I8X16_EXTRACT_LANE_U
            | EXPR_I16X8_EXTRACT_LANE_S
            | EXPR_I16X8_EXTRACT_LANE_U
            | EXPR_I32X4_EXTRACT_LANE
            | EXPR_I64X2_EXTRACT_LANE
            | EXPR_F32X4_EXTRACT_LANE
            | EXPR_F64X2_EXTRACT_LANE
            | EXPR_F16X8_EXTRACT_LANE
            | EXPR_I8X16_REPLACE_LANE
            | EXPR_I16X8_REPLACE_LANE
            | EXPR_I32X4_REPLACE_LANE
            | EXPR_I64X2_REPLACE_LANE
            | EXPR_F32X4_REPLACE_LANE
            | EXPR_F64X2_REPLACE_LANE
            | EXPR_F16X8_REPLACE_LANE
            | EXPR_I8X16_SHUFFLE
            | EXPR_S128_LOAD_MEM
            | EXPR_S128_LOAD8X8_S
            | EXPR_S128_LOAD8X8_U
            | EXPR_S128_LOAD16X4_S
            | EXPR_S128_LOAD16X4_U
            | EXPR_S128_LOAD32X2_S
            | EXPR_S128_LOAD32X2_U
            | EXPR_S128_LOAD8_SPLAT
            | EXPR_S128_LOAD16_SPLAT
            | EXPR_S128_LOAD32_SPLAT
            | EXPR_S128_LOAD64_SPLAT
            | EXPR_S128_STORE_MEM
            | EXPR_S128_LOAD32_ZERO
            | EXPR_S128_LOAD64_ZERO
            | EXPR_S128_LOAD8_LANE
            | EXPR_S128_LOAD16_LANE
            | EXPR_S128_LOAD32_LANE
            | EXPR_S128_LOAD64_LANE
            | EXPR_S128_STORE8_LANE
            | EXPR_S128_STORE16_LANE
            | EXPR_S128_STORE32_LANE
            | EXPR_S128_STORE64_LANE
            | EXPR_S128_CONST
            | EXPR_I32_S_CONVERT_SAT_F32
            | EXPR_I32_U_CONVERT_SAT_F32
            | EXPR_I32_S_CONVERT_SAT_F64
            | EXPR_I32_U_CONVERT_SAT_F64
            | EXPR_I64_S_CONVERT_SAT_F32
            | EXPR_I64_U_CONVERT_SAT_F32
            | EXPR_I64_S_CONVERT_SAT_F64
            | EXPR_I64_U_CONVERT_SAT_F64
            | EXPR_DATA_DROP
            | EXPR_TABLE_INIT
            | EXPR_ELEM_DROP
            | EXPR_TABLE_COPY
            | EXPR_TABLE_SIZE
            | EXPR_I64_ADD128
            | EXPR_I64_SUB128
            | EXPR_I64_MUL_WIDE_S
            | EXPR_I64_MUL_WIDE_U
            | EXPR_MEMORY_INIT
            | EXPR_MEMORY_COPY
            | EXPR_MEMORY_FILL
            | EXPR_TABLE_GROW
            | EXPR_TABLE_FILL
            | EXPR_ATOMIC_NOTIFY
            | EXPR_I32_ATOMIC_WAIT
            | EXPR_I64_ATOMIC_WAIT
            | EXPR_I32_ATOMIC_LOAD
            | EXPR_I64_ATOMIC_LOAD
            | EXPR_I32_ATOMIC_LOAD8_U
            | EXPR_I32_ATOMIC_LOAD16_U
            | EXPR_I64_ATOMIC_LOAD8_U
            | EXPR_I64_ATOMIC_LOAD16_U
            | EXPR_I64_ATOMIC_LOAD32_U
            | EXPR_I32_ATOMIC_STORE
            | EXPR_I64_ATOMIC_STORE
            | EXPR_I32_ATOMIC_STORE8_U
            | EXPR_I32_ATOMIC_STORE16_U
            | EXPR_I64_ATOMIC_STORE8_U
            | EXPR_I64_ATOMIC_STORE16_U
            | EXPR_I64_ATOMIC_STORE32_U
            | EXPR_I32_ATOMIC_ADD
            | EXPR_I64_ATOMIC_ADD
            | EXPR_I32_ATOMIC_ADD8_U
            | EXPR_I32_ATOMIC_ADD16_U
            | EXPR_I64_ATOMIC_ADD8_U
            | EXPR_I64_ATOMIC_ADD16_U
            | EXPR_I64_ATOMIC_ADD32_U
            | EXPR_I32_ATOMIC_SUB
            | EXPR_I64_ATOMIC_SUB
            | EXPR_I32_ATOMIC_SUB8_U
            | EXPR_I32_ATOMIC_SUB16_U
            | EXPR_I64_ATOMIC_SUB8_U
            | EXPR_I64_ATOMIC_SUB16_U
            | EXPR_I64_ATOMIC_SUB32_U
            | EXPR_I32_ATOMIC_AND
            | EXPR_I64_ATOMIC_AND
            | EXPR_I32_ATOMIC_AND8_U
            | EXPR_I32_ATOMIC_AND16_U
            | EXPR_I64_ATOMIC_AND8_U
            | EXPR_I64_ATOMIC_AND16_U
            | EXPR_I64_ATOMIC_AND32_U
            | EXPR_I32_ATOMIC_OR
            | EXPR_I64_ATOMIC_OR
            | EXPR_I32_ATOMIC_OR8_U
            | EXPR_I32_ATOMIC_OR16_U
            | EXPR_I64_ATOMIC_OR8_U
            | EXPR_I64_ATOMIC_OR16_U
            | EXPR_I64_ATOMIC_OR32_U
            | EXPR_I32_ATOMIC_XOR
            | EXPR_I64_ATOMIC_XOR
            | EXPR_I32_ATOMIC_XOR8_U
            | EXPR_I32_ATOMIC_XOR16_U
            | EXPR_I64_ATOMIC_XOR8_U
            | EXPR_I64_ATOMIC_XOR16_U
            | EXPR_I64_ATOMIC_XOR32_U
            | EXPR_I32_ATOMIC_EXCHANGE
            | EXPR_I64_ATOMIC_EXCHANGE
            | EXPR_I32_ATOMIC_EXCHANGE8_U
            | EXPR_I32_ATOMIC_EXCHANGE16_U
            | EXPR_I64_ATOMIC_EXCHANGE8_U
            | EXPR_I64_ATOMIC_EXCHANGE16_U
            | EXPR_I64_ATOMIC_EXCHANGE32_U
            | EXPR_I32_ATOMIC_COMPARE_EXCHANGE
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE
            | EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U
            | EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U
            | EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U
            | EXPR_ATOMIC_FENCE
            | EXPR_STRUCT_NEW
            | EXPR_STRUCT_NEW_DEFAULT
            | EXPR_STRUCT_GET
            | EXPR_STRUCT_GET_S
            | EXPR_STRUCT_GET_U
            | EXPR_STRUCT_SET
            | EXPR_ARRAY_NEW
            | EXPR_ARRAY_NEW_DEFAULT
            | EXPR_ARRAY_NEW_FIXED
            | EXPR_ARRAY_NEW_DATA
            | EXPR_ARRAY_NEW_ELEM
            | EXPR_ARRAY_GET
            | EXPR_ARRAY_GET_S
            | EXPR_ARRAY_GET_U
            | EXPR_ARRAY_SET
            | EXPR_ARRAY_LEN
            | EXPR_ARRAY_FILL
            | EXPR_ARRAY_COPY
            | EXPR_ARRAY_INIT_DATA
            | EXPR_ARRAY_INIT_ELEM
            | EXPR_REF_TEST
            | EXPR_REF_TEST_NULL
            | EXPR_REF_CAST
            | EXPR_REF_CAST_NULL
            | EXPR_BR_ON_CAST
            | EXPR_BR_ON_CAST_FAIL
            | EXPR_ANY_CONVERT_EXTERN
            | EXPR_EXTERN_CONVERT_ANY
            | EXPR_REF_I31
            | EXPR_I31_GET_S
            | EXPR_I31_GET_U
            | EXPR_REF_I31_SHARED
            | EXPR_STRUCT_NEW_DESC
            | EXPR_STRUCT_NEW_DEFAULT_DESC
            | EXPR_REF_GET_DESC
            | EXPR_REF_CAST_DESC_EQ
            | EXPR_REF_CAST_DESC_EQ_NULL
            | EXPR_BR_ON_CAST_DESC_EQ
            | EXPR_BR_ON_CAST_DESC_EQ_FAIL
            | EXPR_REF_CAST_NOP
            | EXPR_STRING_NEW_UTF8
            | EXPR_STRING_NEW_WTF16
            | EXPR_STRING_CONST
            | EXPR_STRING_MEASURE_UTF8
            | EXPR_STRING_MEASURE_WTF8
            | EXPR_STRING_MEASURE_WTF16
            | EXPR_STRING_ENCODE_UTF8
            | EXPR_STRING_ENCODE_WTF16
            | EXPR_STRING_CONCAT
            | EXPR_STRING_EQ
            | EXPR_STRING_IS_USV_SEQUENCE
            | EXPR_STRING_NEW_LOSSY_UTF8
            | EXPR_STRING_NEW_WTF8
            | EXPR_STRING_ENCODE_LOSSY_UTF8
            | EXPR_STRING_ENCODE_WTF8
            | EXPR_STRING_NEW_UTF8_TRY
            | EXPR_STRING_AS_WTF8
            | EXPR_STRING_VIEW_WTF8_ADVANCE
            | EXPR_STRING_VIEW_WTF8_ENCODE_UTF8
            | EXPR_STRING_VIEW_WTF8_SLICE
            | EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8
            | EXPR_STRING_VIEW_WTF8_ENCODE_WTF8
            | EXPR_STRING_AS_WTF16
            | EXPR_STRING_VIEW_WTF16_LENGTH
            | EXPR_STRING_VIEW_WTF16_GET_CODEUNIT
            | EXPR_STRING_VIEW_WTF16_ENCODE
            | EXPR_STRING_VIEW_WTF16_SLICE
            | EXPR_STRING_AS_ITER
            | EXPR_STRING_VIEW_ITER_NEXT
            | EXPR_STRING_VIEW_ITER_ADVANCE
            | EXPR_STRING_VIEW_ITER_REWIND
            | EXPR_STRING_VIEW_ITER_SLICE
            | EXPR_STRING_COMPARE
            | EXPR_STRING_FROM_CODE_POINT
            | EXPR_STRING_HASH
            | EXPR_STRING_NEW_UTF8_ARRAY
            | EXPR_STRING_NEW_WTF16_ARRAY
            | EXPR_STRING_ENCODE_UTF8_ARRAY
            | EXPR_STRING_ENCODE_WTF16_ARRAY
            | EXPR_STRING_NEW_LOSSY_UTF8_ARRAY
            | EXPR_STRING_NEW_WTF8_ARRAY
            | EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY
            | EXPR_STRING_ENCODE_WTF8_ARRAY
            | EXPR_STRING_NEW_UTF8_ARRAY_TRY
            | EXPR_PAUSE
            | EXPR_STRUCT_WAIT
            | EXPR_WAITQUEUE_NOTIFY
            | EXPR_WAITQUEUE_NEW
            | EXPR_ARRAY_WAIT
            | EXPR_PUBLISH
            | EXPR_STRUCT_ATOMIC_GET
            | EXPR_STRUCT_ATOMIC_GET_S
            | EXPR_STRUCT_ATOMIC_GET_U
            | EXPR_STRUCT_ATOMIC_SET
            | EXPR_STRUCT_ATOMIC_ADD
            | EXPR_STRUCT_ATOMIC_SUB
            | EXPR_STRUCT_ATOMIC_AND
            | EXPR_STRUCT_ATOMIC_OR
            | EXPR_STRUCT_ATOMIC_XOR
            | EXPR_STRUCT_ATOMIC_EXCHANGE
            | EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE
            | EXPR_ARRAY_ATOMIC_GET
            | EXPR_ARRAY_ATOMIC_GET_S
            | EXPR_ARRAY_ATOMIC_GET_U
            | EXPR_ARRAY_ATOMIC_SET
            | EXPR_ARRAY_ATOMIC_ADD
            | EXPR_ARRAY_ATOMIC_SUB
            | EXPR_ARRAY_ATOMIC_AND
            | EXPR_ARRAY_ATOMIC_OR
            | EXPR_ARRAY_ATOMIC_XOR
            | EXPR_ARRAY_ATOMIC_EXCHANGE
            | EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => {
                unreachable!();
            }
            _ => {}
        }
        // Invalid modules will reach this point.
        if FullValidationTag::VALIDATE {
            Self::decode_error_str_str_2(decoder, pc, c"invalid opcode".as_ptr());
        }
        1
    }
}
