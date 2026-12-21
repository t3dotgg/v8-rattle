// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/wasm/mjsunit-module-disassembler-impl.h

use std::ptr;
use crate::imports::{localtime_r, time, tzset};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::vector::{Vector, array_vector};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig};
use crate::src::common::globals::MAX_UINT32_STATIC;
use crate::src::numbers::conversions::double_to_string_view;
use crate::src::wasm::{string_builder, wasm_disassembler_impl};
use crate::src::wasm::constant_expression::{ConstantExpression, ConstantExpressionKind};
use crate::src::wasm::decoder::{Decoder, FullValidationTag, NO_TRACE};
use crate::src::wasm::function_body_decoder_impl::{
    BlockTypeImmediate, BrOnCastImmediate, BranchDepthImmediate, BranchTableImmediate, CallIndirectImmediate,
    DecodingMode, EffectHandlerTableImmediate, FieldImmediate, HeapTypeImmediate, ImmF32Immediate, ImmF64Immediate,
    ImmI32Immediate, ImmI64Immediate, IndexImmediate, MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate,
    MemoryInitImmediate, MemoryOrderImmediate, SelectTypeImmediate, Simd128Immediate, SimdLaneImmediate,
    StringConstImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate, TagIndexImmediate,
    TypeIndexImmediate, WasmDecoder,
};
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl;
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::{StringBuilder, shl_i32, shl_i8, shl_string_view, shl_u32};
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::value_type::{
    HeapType, ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, ValueType, WASM_BOTTOM, WASM_I32, generic_kind, numeric_kind,
};
use crate::src::wasm::wasm_constants::{
    CATCH, CATCH_ALL, CATCH_ALL_REF, CATCH_REF, EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL,
    EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG, ImportExportKindCode, ON_SUSPEND,
};
use crate::src::wasm::wasm_disassembler::print_string_as_json;
use crate::src::wasm::wasm_disassembler_impl::{
    Indentation, OffsetsProvider, OffsetsProviderRecGroup, shl_module_type_index, shl_usize,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ElementType, ModuleWireBytes, WasmElemSegmentStatus, WasmModule, WireBytesRef};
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
    EXPR_V128_ANY_TRUE, EXPR_WAITQUEUE_NEW, EXPR_WAITQUEUE_NOTIFY, GC_PREFIX, NUMERIC_PREFIX, SIG_D_D, SIG_D_DD,
    SIG_I_I, SIG_I_II, SIG_I_III, SIG_I_V, SIG_L_L, SIG_L_LL, SIG_V_I, SIG_V_II, SIG_V_V, SIMD_PREFIX, WasmOpcode,
    WasmOpcodes,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

// Provides an implementation of a module disassembler that can produce
// test cases in "mjsunit format", i.e. using the WasmModuleBuilder from
// test/mjsunit/wasm/wasm-module-builder.js to define the module.
//
// The one relevant public method is MjsunitModuleDis::print_module().

pub static HEX_CHARS: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

#[inline]
pub unsafe fn shl(sb: Ptr<StringBuilder>, chars: Vector<i8>) -> Ptr<StringBuilder> {
    sb.write_2(chars.cbegin(), chars.size());
    sb
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputContext {
    /// Print "kAnyRefCode" and "kWasmRef, 1," etc (inside function bodies).
    EmitWireBytes = 1,
    /// Print "kWasmAnyRef" and "wasmRefType(1)" etc (in module builder functions).
    EmitObjects = 0,
}

/// Helper to surround a value by an optional ...wasmUnsignedLeb() call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLebScope {
    pub out: Ptr<StringBuilder>,
    pub index: u32,
}

impl MaybeLebScope {
    #[inline]
    pub unsafe fn new(out: Ptr<StringBuilder>, index: u32) -> Self {
        let this = Self { out, index };
        if index > 0x7F {
            string_builder::shl(out, c"...wasmUnsignedLeb(".p());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.index > 0x7F {
            shl_i8(self.out, b')' as i8);
        }
    }
}

impl rt::Destroy for MaybeLebScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeLebScope) { MaybeLebScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitNamesProvider {
    pub module: Ptr<WasmModule>,
    pub wire_bytes: ModuleWireBytes,
    pub function_variable_names: vector<WireBytesRef, allocator<WireBytesRef>>,
}

impl MjsunitNamesProvider {
    #[inline]
    pub unsafe fn destroy(&self) { self.function_variable_names.destroy(); }
}

pub static LOCAL_PREFIX: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"$var".as_ptr()));

impl MjsunitNamesProvider {
    #[inline]
    pub unsafe fn construct(&self, module: Ptr<WasmModule>, wire_bytes: ModuleWireBytes) {
        self.m().module = module;
        self.m().wire_bytes = wire_bytes;
        self.m().function_variable_names = vector::<WireBytesRef, allocator<WireBytesRef>>::new();
        self.function_variable_names.resize(module.functions.size());
        // Algorithm for selecting function names:
        // 1. If the name section defines a suitable name, use that.
        // 2. Else, if the function is imported and the import "field name" is
        //    a suitable name, use that.
        // 3. Else, if the function is exported and its export name is a
        //    suitable name, use that.
        // 4. Else, generate a name like "$func123".
        // The definition of "suitable" is:
        // - the name has at least one character
        // - and all characters are in the set [a-zA-Z0-9$_]
        // - and the name doesn't clash with common auto-generated names.
        let mut i: u32 = 0;
        while (i as usize) < module.functions.size() {
            let name = self.module.lazily_generated_names.lookup_function_name(wire_bytes, i);
            if self.is_suitable_function_variable_name(name) {
                *self.function_variable_names.index_mut(i as usize).m() = name;
            }
            i = i.wrapping_add(1);
        }
        for imp in rt::each(self.module.import_table.begin().__i, self.module.import_table.end().__i) {
            if imp.kind != EXTERNAL_FUNCTION && imp.kind != EXTERNAL_EXACT_FUNCTION {
                continue;
            }
            if self.function_variable_names.index_mut(imp.index as usize).is_set() {
                continue;
            }
            if self.is_suitable_function_variable_name(imp.field_name) {
                *self.function_variable_names.index_mut(imp.index as usize).m() = imp.field_name;
            }
        }
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            rt::dcheck!(ex.kind != EXTERNAL_EXACT_FUNCTION);
            if ex.kind != EXTERNAL_FUNCTION {
                continue;
            }
            if self.function_variable_names.index_mut(ex.index as usize).is_set() {
                continue;
            }
            if self.is_suitable_function_variable_name(ex.name) {
                *self.function_variable_names.index_mut(ex.index as usize).m() = ex.name;
            }
        }
    }

    #[inline]
    pub unsafe fn has_function_name(&self, function_index: u32) -> bool {
        let ref_ = self.module.lazily_generated_names.lookup_function_name(self.wire_bytes, function_index);
        ref_.is_set()
    }

    #[inline]
    pub unsafe fn function_name_equals(&self, function_index: u32, ref_: WireBytesRef) -> bool {
        let name_ref = self.module.lazily_generated_names.lookup_function_name(self.wire_bytes, function_index);
        if name_ref.length() != ref_.length() {
            return false;
        }
        if name_ref.offset() == ref_.offset() {
            return true;
        }
        let name = self.wire_bytes.get_name_or_null(name_ref);
        let question = self.wire_bytes.get_name_or_null(ref_);
        rt::memcmp(name.begin().cast::<rt::c_void>(), question.begin().cast::<rt::c_void>(), name.size()) == 0
    }

    #[inline]
    pub unsafe fn print_type_variable_name(&self, out: Ptr<StringBuilder>, index: ModuleTypeIndex) {
        // The name creation scheme must be in sync with {print_struct_type} etc.
        // below!
        if self.module.has_struct(index) {
            shl_module_type_index(string_builder::shl(out, c"$struct".p()), index);
        } else if self.module.has_array(index) {
            shl_module_type_index(string_builder::shl(out, c"$array".p()), index);
        } else {
            // This function is meant for dumping the type section, so we can assume
            // validity.
            rt::dcheck!(self.module.has_signature(index));
            shl_module_type_index(string_builder::shl(out, c"$sig".p()), index);
        }
    }

    #[inline]
    pub unsafe fn print_struct_type(&self, out: Ptr<StringBuilder>, index: ModuleTypeIndex, mode: OutputContext) {
        rt::dcheck!(self.module.has_struct(index));
        self.print_maybe_leb(out, c"$struct".p(), index, mode);
    }

    #[inline]
    pub unsafe fn print_array_type(&self, out: Ptr<StringBuilder>, index: ModuleTypeIndex, mode: OutputContext) {
        rt::dcheck!(self.module.has_array(index));
        self.print_maybe_leb(out, c"$array".p(), index, mode);
    }

    #[inline]
    pub unsafe fn print_sig_type(&self, out: Ptr<StringBuilder>, index: ModuleTypeIndex, mode: OutputContext) {
        rt::dcheck!(self.module.has_signature(index));
        self.print_maybe_leb(out, c"$sig".p(), index, mode);
    }

    #[inline]
    pub unsafe fn print_type_index(&self, out: Ptr<StringBuilder>, index: ModuleTypeIndex, mode: OutputContext) {
        if self.module.has_struct(index) {
            self.print_struct_type(out, index, mode);
        } else if self.module.has_array(index) {
            self.print_array_type(out, index, mode);
        } else if self.module.has_signature(index) {
            self.print_sig_type(out, index, mode);
        } else {
            // Support building invalid modules for testing.
            self.print_maybe_leb(out, c"/* invalid type */ ".p(), index, mode);
        }
    }

    /// For the name section.
    #[inline]
    pub unsafe fn print_function_name(&self, out: Ptr<StringBuilder>, index: u32) {
        let ref_ = self.module.lazily_generated_names.lookup_function_name(self.wire_bytes, index);
        rt::dcheck!(ref_.is_set()); // Callers should use `has_function_name` to check.
        out.write(self.wire_bytes.start().offset(ref_.offset() as isize), ref_.length() as usize);
    }

    /// For the JS variable referring to the function.
    #[inline]
    pub unsafe fn print_function_variable_name(&self, out: Ptr<StringBuilder>, index: u32) {
        if index as usize >= self.function_variable_names.size() {
            // Invalid module.
            shl_u32(string_builder::shl(out, c"$invalid".p()), index);
            return;
        }
        let name = self.wire_bytes.get_name_or_null(*self.function_variable_names.index_mut(index as usize));
        if name.size() > 0 {
            shl(out, name);
        } else {
            shl_u32(string_builder::shl(out, c"$func".p()), index);
        }
    }

    /// Prints "$func" or "$func.index" depending on whether $func is imported
    /// or defined by `builder.addFunction`.
    #[inline]
    pub unsafe fn print_function_reference(&self, out: Ptr<StringBuilder>, index: u32) {
        self.print_function_variable_name(out, index);
        if (index as usize) < self.module.functions.size() && !self.module.functions.index(index as usize).imported {
            string_builder::shl(out, c".index".p());
        }
    }

    #[inline]
    pub unsafe fn print_function_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_function_reference(out, index);
    }

    /// We only use this for comments, so it doesn't need to bother with LEBs.
    #[inline]
    pub unsafe fn print_local_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, *LOCAL_PREFIX.p()), index);
    }

    #[inline]
    pub unsafe fn print_global_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$global".p()), index);
    }

    #[inline]
    pub unsafe fn print_global_reference(&self, out: Ptr<StringBuilder>, index: u32) {
        self.print_global_name(out, index);
        if (index as usize) < self.module.globals.size() && !self.module.globals.index(index as usize).imported {
            string_builder::shl(out, c".index".p());
        }
    }

    #[inline]
    pub unsafe fn print_global_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_global_reference(out, index);
    }

    #[inline]
    pub unsafe fn print_table_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$table".p()), index);
    }

    #[inline]
    pub unsafe fn print_table_reference(&self, out: Ptr<StringBuilder>, index: u32) {
        self.print_table_name(out, index);
        if (index as usize) < self.module.tables.size() && !self.module.tables.index(index as usize).imported {
            string_builder::shl(out, c".index".p());
        }
    }

    #[inline]
    pub unsafe fn print_table_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_table_reference(out, index);
    }

    #[inline]
    pub unsafe fn print_memory_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$mem".p()), index);
    }

    #[inline]
    pub unsafe fn print_memory_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_memory_name(out, index);
    }

    #[inline]
    pub unsafe fn print_tag_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$tag".p()), index);
    }

    #[inline]
    pub unsafe fn print_tag_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_tag_name(out, index);
    }

    #[inline]
    pub unsafe fn print_data_segment_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$data".p()), index);
    }

    #[inline]
    pub unsafe fn print_data_segment_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_data_segment_name(out, index);
    }

    #[inline]
    pub unsafe fn print_element_segment_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$segment".p()), index);
    }

    #[inline]
    pub unsafe fn print_element_segment_reference_leb(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_element_segment_name(out, index);
    }

    #[inline]
    pub unsafe fn print_string_literal_name(&self, out: Ptr<StringBuilder>, index: u32) {
        shl_u32(string_builder::shl(out, c"$string".p()), index);
    }

    #[inline]
    pub unsafe fn print_string_literal_reference(&self, out: Ptr<StringBuilder>, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        self.print_string_literal_name(out, index);
    }

    /// Note: due to module builder peculiarities, this doesn't exactly match
    /// the way the spec slices concepts. For {mode == EmitObjects}, callers
    /// must take care of exactness and sharedness! Currently there is only one
    /// such caller: {print_value_type}.
    #[inline]
    pub unsafe fn print_heap_type(&self, out: Ptr<StringBuilder>, type_: HeapType, mode: OutputContext) {
        if type_.is_exact() && matches!(mode, OutputContext::EmitWireBytes) {
            string_builder::shl(out, c"kWasmExact, ".p());
        }
        if type_.has_index() {
            self.print_type_index(out, type_.ref_index(), mode);
            return;
        }
        if *type_.is_shared().to_ref() && matches!(mode, OutputContext::EmitWireBytes) {
            string_builder::shl(out, c"kWasmSharedTypeForm, ".p());
        }
        match type_.generic_kind() {
            generic_kind::ANY => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kAnyRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmAnyRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::ARRAY => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kArrayRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmArrayRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::CONT => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kContRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmContRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::EQ => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kEqRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmEqRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::EXN => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kExnRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmExnRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::EXTERN => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kExternRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmExternRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::FUNC => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kFuncRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmFuncRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::I31 => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kI31RefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmI31Ref\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::NO_CONT => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kNullContRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmNullContRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::NO_EXN => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kNullExnRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmNullExnRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::NO_EXTERN => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kNullExternRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmNullExternRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::NO_FUNC => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kNullFuncRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmNullFuncRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::NO_WAITQUEUE => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kNullWaitqueueRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmNullWaitqueueRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::NONE => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kNullRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmNullRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::STRING => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kStringRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmStringRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::STRUCT => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kStructRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmStructRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::WAITQUEUE => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kWaitqueueRefCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmWaitqueueRef\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::STRING_VIEW_WTF16 => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kStringViewWtf16Code\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmStringViewWtf16\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::STRING_VIEW_WTF8 => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kStringViewWtf8Code\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmStringViewWtf8\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::STRING_VIEW_ITER => {
                string_builder::shl(
                    out,
                    (if matches!(mode, OutputContext::EmitWireBytes) {
                        Ptr::new(rt::literal(b"kStringViewIterCode\0"))
                    } else {
                        Ptr::new(rt::literal(b"kWasmStringViewIter\0"))
                    })
                    .cast(),
                );
            }
            generic_kind::BOTTOM | generic_kind::TOP | generic_kind::VOID | generic_kind::EXTERN_STRING => {
                unreachable!();
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn can_use_shorthand(&self, type_: ValueType) -> bool {
        rt::dcheck!(type_.base.is_ref());
        if type_.has_index() {
            return false;
        }
        if *type_.is_shared().to_ref() {
            return false;
        }
        if type_.is_exact() {
            return false;
        }
        match type_.generic_kind() {
            generic_kind::ANY
            | generic_kind::ARRAY
            | generic_kind::CONT
            | generic_kind::EQ
            | generic_kind::EXN
            | generic_kind::EXTERN
            | generic_kind::FUNC
            | generic_kind::I31
            | generic_kind::NO_CONT
            | generic_kind::NO_EXN
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NO_WAITQUEUE
            | generic_kind::NONE
            | generic_kind::STRING
            | generic_kind::STRUCT
            | generic_kind::WAITQUEUE => return type_.is_nullable(),
            generic_kind::STRING_VIEW_WTF16 | generic_kind::STRING_VIEW_WTF8 | generic_kind::STRING_VIEW_ITER => {
                return !type_.is_nullable();
            }
            generic_kind::VOID | generic_kind::TOP | generic_kind::BOTTOM | generic_kind::EXTERN_STRING => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn print_value_type(&self, out: Ptr<StringBuilder>, type_: ValueType, mode: OutputContext) {
        if type_.is_numeric() {
            match type_.numeric_kind() {
                // clang-format off
                numeric_kind::I8 => {
                    string_builder::shl(out, c"kWasmI8".p());
                    return;
                }
                numeric_kind::I16 => {
                    string_builder::shl(out, c"kWasmI16".p());
                    return;
                }
                numeric_kind::I32 => {
                    string_builder::shl(out, c"kWasmI32".p());
                    return;
                }
                numeric_kind::I64 => {
                    string_builder::shl(out, c"kWasmI64".p());
                    return;
                }
                numeric_kind::F16 => {
                    string_builder::shl(out, c"kWasmF16".p());
                    return;
                }
                numeric_kind::F32 => {
                    string_builder::shl(out, c"kWasmF32".p());
                    return;
                }
                numeric_kind::F64 => {
                    string_builder::shl(out, c"kWasmF64".p());
                    return;
                }
                numeric_kind::S128 => {
                    string_builder::shl(out, c"kWasmS128".p());
                    return;
                }
                _ => {}
            }
        }
        if WASM_BOTTOM.eq(type_) {
            string_builder::shl(out, c"/*<bot>*/".p());
            return;
        }
        if self.can_use_shorthand(type_) {
            self.print_heap_type(out, type_.heap_type(), mode);
            return;
        }
        if type_.is_nullable() {
            if matches!(mode, OutputContext::EmitObjects) {
                string_builder::shl(out, c"wasmRefNullType(".p());
            } else {
                string_builder::shl(out, c"kWasmRefNull, ".p());
            }
        } else if matches!(mode, OutputContext::EmitObjects) {
            string_builder::shl(out, c"wasmRefType(".p());
        } else {
            string_builder::shl(out, c"kWasmRef, ".p());
        }
        self.print_heap_type(out, type_.heap_type(), mode);
        if matches!(mode, OutputContext::EmitObjects) {
            string_builder::shl(out, c")".p());
            if type_.is_exact() {
                string_builder::shl(out, c".exact()".p());
            }
            if *type_.is_shared().to_ref() {
                string_builder::shl(out, c".shared()".p());
            }
        }
    }

    #[inline]
    pub unsafe fn print_make_signature(&self, out: Ptr<StringBuilder>, sig: Ptr<FunctionSig>) {
        if (*sig).eq(SIG_D_D.p()) {
            string_builder::shl(out, c"kSig_d_d".p());
            return;
        }
        if (*sig).eq(SIG_D_DD.p()) {
            string_builder::shl(out, c"kSig_d_dd".p());
            return;
        }
        if (*sig).eq(SIG_I_I.p()) {
            string_builder::shl(out, c"kSig_i_i".p());
            return;
        }
        if (*sig).eq(SIG_I_II.p()) {
            string_builder::shl(out, c"kSig_i_ii".p());
            return;
        }
        if (*sig).eq(SIG_I_III.p()) {
            string_builder::shl(out, c"kSig_i_iii".p());
            return;
        }
        if (*sig).eq(SIG_I_V.p()) {
            string_builder::shl(out, c"kSig_i_v".p());
            return;
        }
        if (*sig).eq(SIG_L_L.p()) {
            string_builder::shl(out, c"kSig_l_l".p());
            return;
        }
        if (*sig).eq(SIG_L_LL.p()) {
            string_builder::shl(out, c"kSig_l_ll".p());
            return;
        }
        if (*sig).eq(SIG_V_I.p()) {
            string_builder::shl(out, c"kSig_v_i".p());
            return;
        }
        if (*sig).eq(SIG_V_II.p()) {
            string_builder::shl(out, c"kSig_v_ii".p());
            return;
        }
        if (*sig).eq(SIG_V_V.p()) {
            string_builder::shl(out, c"kSig_v_v".p());
            return;
        }
        // No hit among predefined signatures we checked for; define our own.
        string_builder::shl(out, c"makeSig([".p());
        let mut i: usize = 0;
        while i < sig.parameter_count() {
            if i > 0 {
                string_builder::shl(out, c", ".p());
            }
            self.print_value_type(out, sig.get_param(i), OutputContext::EmitObjects);
            i += 1;
        }
        string_builder::shl(out, c"], [".p());
        let mut i: usize = 0;
        while i < sig.return_count() {
            if i > 0 {
                string_builder::shl(out, c", ".p());
            }
            self.print_value_type(out, sig.get_return(i), OutputContext::EmitObjects);
            i += 1;
        }
        string_builder::shl(out, c"])".p());
    }

    #[inline]
    pub unsafe fn print_signature_comment(&self, out: Ptr<StringBuilder>, sig: Ptr<FunctionSig>) {
        string_builder::shl(out, c": [".p());
        let mut i: u32 = 0;
        while (i as usize) < sig.parameter_count() {
            if i > 0 {
                string_builder::shl(out, c", ".p());
            }
            if sig.parameter_count() > 3 {
                string_builder::shl(shl_u32(string_builder::shl(out, *LOCAL_PREFIX.p()), i), c":".p());
            }
            self.print_value_type(out, sig.get_param(i as usize), OutputContext::EmitObjects);
            i = i.wrapping_add(1);
        }
        string_builder::shl(out, c"] -> [".p());
        let mut i: u32 = 0;
        while (i as usize) < sig.return_count() {
            if i > 0 {
                string_builder::shl(out, c", ".p());
            }
            self.print_value_type(out, sig.get_return(i as usize), OutputContext::EmitObjects);
            i = i.wrapping_add(1);
        }
        string_builder::shl(out, c"]".p());
    }

    #[inline]
    pub unsafe fn is_suitable_function_variable_name(&self, ref_: WireBytesRef) -> bool {
        if !ref_.is_set() {
            return false;
        }
        if ref_.length() == 0 {
            return false;
        }
        let name = self.wire_bytes.get_name_or_null(ref_);
        // Check for invalid characters.
        for i in 0..ref_.length() {
            let c = *name.index(i as usize);
            let uc = c | 0x20;
            if uc >= b'a' as i8 && uc <= b'z' as i8 {
                continue;
            }
            if c as u8 == b'$' || c as u8 == b'_' {
                continue;
            }
            if i > 0 && c >= b'0' as i8 && c <= b'9' as i8 {
                continue;
            }
            return false;
        }
        // Check for clashes with auto-generated names and reserved words.
        // This isn't perfect: any collision with a function (e.g. "makeSig")
        // or constant (e.g. "kFooRefCode") would also break the generated test,
        // but it doesn't seem feasible to accurately guard against all of those.
        if name.size() >= 8 {
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$segment".p().cast::<rt::c_void>(), 8usize) == 0 {
                return false;
            }
        }
        if name.size() >= 7 {
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$global".p().cast::<rt::c_void>(), 7usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$struct".p().cast::<rt::c_void>(), 7usize) == 0 {
                return false;
            }
        }
        if name.size() >= 6 {
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$array".p().cast::<rt::c_void>(), 6usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$table".p().cast::<rt::c_void>(), 6usize) == 0 {
                return false;
            }
        }
        if name.size() >= 5 {
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$data".p().cast::<rt::c_void>(), 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$func".p().cast::<rt::c_void>(), 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"kExpr".p().cast::<rt::c_void>(), 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"kSig_".p().cast::<rt::c_void>(), 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"kWasm".p().cast::<rt::c_void>(), 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"throw".p().cast::<rt::c_void>(), 5usize) == 0 {
                return false;
            }
        }
        if name.size() >= 4 {
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$mem".p().cast::<rt::c_void>(), 4usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$sig".p().cast::<rt::c_void>(), 4usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin().cast::<rt::c_void>(), c"$tag".p().cast::<rt::c_void>(), 4usize) == 0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn print_maybe_leb(
        &self,
        out: Ptr<StringBuilder>,
        prefix: Ptr<i8>,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        if index.index <= 0x3F || matches!(mode, OutputContext::EmitObjects) {
            shl_module_type_index(string_builder::shl(out, prefix), index);
        } else {
            string_builder::shl(
                shl_module_type_index(
                    string_builder::shl(string_builder::shl(out, c"...wasmSignedLeb(".p()), prefix),
                    index,
                ),
                c")".p(),
            );
        }
    }
}

#[inline]
pub unsafe fn raw_opcode_name(opcode: WasmOpcode) -> Ptr<i8> {
    match opcode {
        EXPR_UNREACHABLE => return c"kExprUnreachable".p(),
        EXPR_NOP => return c"kExprNop".p(),
        EXPR_BLOCK => return c"kExprBlock".p(),
        EXPR_LOOP => return c"kExprLoop".p(),
        EXPR_IF => return c"kExprIf".p(),
        EXPR_ELSE => return c"kExprElse".p(),
        EXPR_TRY => return c"kExprTry".p(),
        EXPR_CATCH => return c"kExprCatch".p(),
        EXPR_THROW => return c"kExprThrow".p(),
        EXPR_RETHROW => return c"kExprRethrow".p(),
        EXPR_TRY_TABLE => return c"kExprTryTable".p(),
        EXPR_THROW_REF => return c"kExprThrowRef".p(),
        EXPR_END => return c"kExprEnd".p(),
        EXPR_BR => return c"kExprBr".p(),
        EXPR_BR_IF => return c"kExprBrIf".p(),
        EXPR_BR_TABLE => return c"kExprBrTable".p(),
        EXPR_RETURN => return c"kExprReturn".p(),
        EXPR_DELEGATE => return c"kExprDelegate".p(),
        EXPR_CATCH_ALL => return c"kExprCatchAll".p(),
        EXPR_BR_ON_NULL => return c"kExprBrOnNull".p(),
        EXPR_BR_ON_NON_NULL => return c"kExprBrOnNonNull".p(),
        EXPR_NOP_FOR_TESTING_UNSUPPORTED_IN_LIFTOFF => return c"kExprNopForTestingUnsupportedInLiftoff".p(),
        EXPR_CALL_FUNCTION => return c"kExprCallFunction".p(),
        EXPR_CALL_INDIRECT => return c"kExprCallIndirect".p(),
        EXPR_RETURN_CALL => return c"kExprReturnCall".p(),
        EXPR_RETURN_CALL_INDIRECT => return c"kExprReturnCallIndirect".p(),
        EXPR_CALL_REF => return c"kExprCallRef".p(),
        EXPR_RETURN_CALL_REF => return c"kExprReturnCallRef".p(),
        EXPR_DROP => return c"kExprDrop".p(),
        EXPR_SELECT => return c"kExprSelect".p(),
        EXPR_SELECT_WITH_TYPE => return c"kExprSelectWithType".p(),
        EXPR_LOCAL_GET => return c"kExprLocalGet".p(),
        EXPR_LOCAL_SET => return c"kExprLocalSet".p(),
        EXPR_LOCAL_TEE => return c"kExprLocalTee".p(),
        EXPR_GLOBAL_GET => return c"kExprGlobalGet".p(),
        EXPR_GLOBAL_SET => return c"kExprGlobalSet".p(),
        EXPR_TABLE_GET => return c"kExprTableGet".p(),
        EXPR_TABLE_SET => return c"kExprTableSet".p(),
        EXPR_I32_CONST => return c"kExprI32Const".p(),
        EXPR_I64_CONST => return c"kExprI64Const".p(),
        EXPR_F32_CONST => return c"kExprF32Const".p(),
        EXPR_F64_CONST => return c"kExprF64Const".p(),
        EXPR_REF_NULL => return c"kExprRefNull".p(),
        EXPR_REF_IS_NULL => return c"kExprRefIsNull".p(),
        EXPR_REF_FUNC => return c"kExprRefFunc".p(),
        EXPR_REF_AS_NON_NULL => return c"kExprRefAsNonNull".p(),
        EXPR_REF_EQ => return c"kExprRefEq".p(),
        EXPR_I32_ADD => return c"kExprI32Add".p(),
        EXPR_I32_SUB => return c"kExprI32Sub".p(),
        EXPR_I32_MUL => return c"kExprI32Mul".p(),
        EXPR_I64_ADD => return c"kExprI64Add".p(),
        EXPR_I64_SUB => return c"kExprI64Sub".p(),
        EXPR_I64_MUL => return c"kExprI64Mul".p(),
        EXPR_I32_EQZ => return c"kExprI32Eqz".p(),
        EXPR_I32_EQ => return c"kExprI32Eq".p(),
        EXPR_I32_NE => return c"kExprI32Ne".p(),
        EXPR_I32_LT_S => return c"kExprI32LtS".p(),
        EXPR_I32_LT_U => return c"kExprI32LtU".p(),
        EXPR_I32_GT_S => return c"kExprI32GtS".p(),
        EXPR_I32_GT_U => return c"kExprI32GtU".p(),
        EXPR_I32_LE_S => return c"kExprI32LeS".p(),
        EXPR_I32_LE_U => return c"kExprI32LeU".p(),
        EXPR_I32_GE_S => return c"kExprI32GeS".p(),
        EXPR_I32_GE_U => return c"kExprI32GeU".p(),
        EXPR_I64_EQZ => return c"kExprI64Eqz".p(),
        EXPR_I64_EQ => return c"kExprI64Eq".p(),
        EXPR_I64_NE => return c"kExprI64Ne".p(),
        EXPR_I64_LT_S => return c"kExprI64LtS".p(),
        EXPR_I64_LT_U => return c"kExprI64LtU".p(),
        EXPR_I64_GT_S => return c"kExprI64GtS".p(),
        EXPR_I64_GT_U => return c"kExprI64GtU".p(),
        EXPR_I64_LE_S => return c"kExprI64LeS".p(),
        EXPR_I64_LE_U => return c"kExprI64LeU".p(),
        EXPR_I64_GE_S => return c"kExprI64GeS".p(),
        EXPR_I64_GE_U => return c"kExprI64GeU".p(),
        EXPR_F32_EQ => return c"kExprF32Eq".p(),
        EXPR_F32_NE => return c"kExprF32Ne".p(),
        EXPR_F32_LT => return c"kExprF32Lt".p(),
        EXPR_F32_GT => return c"kExprF32Gt".p(),
        EXPR_F32_LE => return c"kExprF32Le".p(),
        EXPR_F32_GE => return c"kExprF32Ge".p(),
        EXPR_F64_EQ => return c"kExprF64Eq".p(),
        EXPR_F64_NE => return c"kExprF64Ne".p(),
        EXPR_F64_LT => return c"kExprF64Lt".p(),
        EXPR_F64_GT => return c"kExprF64Gt".p(),
        EXPR_F64_LE => return c"kExprF64Le".p(),
        EXPR_F64_GE => return c"kExprF64Ge".p(),
        EXPR_I32_CLZ => return c"kExprI32Clz".p(),
        EXPR_I32_CTZ => return c"kExprI32Ctz".p(),
        EXPR_I32_POPCNT => return c"kExprI32Popcnt".p(),
        EXPR_I32_DIV_S => return c"kExprI32DivS".p(),
        EXPR_I32_DIV_U => return c"kExprI32DivU".p(),
        EXPR_I32_REM_S => return c"kExprI32RemS".p(),
        EXPR_I32_REM_U => return c"kExprI32RemU".p(),
        EXPR_I32_AND => return c"kExprI32And".p(),
        EXPR_I32_IOR => return c"kExprI32Ior".p(),
        EXPR_I32_XOR => return c"kExprI32Xor".p(),
        EXPR_I32_SHL => return c"kExprI32Shl".p(),
        EXPR_I32_SHR_S => return c"kExprI32ShrS".p(),
        EXPR_I32_SHR_U => return c"kExprI32ShrU".p(),
        EXPR_I32_ROL => return c"kExprI32Rol".p(),
        EXPR_I32_ROR => return c"kExprI32Ror".p(),
        EXPR_I64_CLZ => return c"kExprI64Clz".p(),
        EXPR_I64_CTZ => return c"kExprI64Ctz".p(),
        EXPR_I64_POPCNT => return c"kExprI64Popcnt".p(),
        EXPR_I64_DIV_S => return c"kExprI64DivS".p(),
        EXPR_I64_DIV_U => return c"kExprI64DivU".p(),
        EXPR_I64_REM_S => return c"kExprI64RemS".p(),
        EXPR_I64_REM_U => return c"kExprI64RemU".p(),
        EXPR_I64_AND => return c"kExprI64And".p(),
        EXPR_I64_IOR => return c"kExprI64Ior".p(),
        EXPR_I64_XOR => return c"kExprI64Xor".p(),
        EXPR_I64_SHL => return c"kExprI64Shl".p(),
        EXPR_I64_SHR_S => return c"kExprI64ShrS".p(),
        EXPR_I64_SHR_U => return c"kExprI64ShrU".p(),
        EXPR_I64_ROL => return c"kExprI64Rol".p(),
        EXPR_I64_ROR => return c"kExprI64Ror".p(),
        EXPR_F32_ABS => return c"kExprF32Abs".p(),
        EXPR_F32_NEG => return c"kExprF32Neg".p(),
        EXPR_F32_CEIL => return c"kExprF32Ceil".p(),
        EXPR_F32_FLOOR => return c"kExprF32Floor".p(),
        EXPR_F32_TRUNC => return c"kExprF32Trunc".p(),
        EXPR_F32_NEAREST_INT => return c"kExprF32NearestInt".p(),
        EXPR_F32_SQRT => return c"kExprF32Sqrt".p(),
        EXPR_F32_ADD => return c"kExprF32Add".p(),
        EXPR_F32_SUB => return c"kExprF32Sub".p(),
        EXPR_F32_MUL => return c"kExprF32Mul".p(),
        EXPR_F32_DIV => return c"kExprF32Div".p(),
        EXPR_F32_MIN => return c"kExprF32Min".p(),
        EXPR_F32_MAX => return c"kExprF32Max".p(),
        EXPR_F32_COPY_SIGN => return c"kExprF32CopySign".p(),
        EXPR_F64_ABS => return c"kExprF64Abs".p(),
        EXPR_F64_NEG => return c"kExprF64Neg".p(),
        EXPR_F64_CEIL => return c"kExprF64Ceil".p(),
        EXPR_F64_FLOOR => return c"kExprF64Floor".p(),
        EXPR_F64_TRUNC => return c"kExprF64Trunc".p(),
        EXPR_F64_NEAREST_INT => return c"kExprF64NearestInt".p(),
        EXPR_F64_SQRT => return c"kExprF64Sqrt".p(),
        EXPR_F64_ADD => return c"kExprF64Add".p(),
        EXPR_F64_SUB => return c"kExprF64Sub".p(),
        EXPR_F64_MUL => return c"kExprF64Mul".p(),
        EXPR_F64_DIV => return c"kExprF64Div".p(),
        EXPR_F64_MIN => return c"kExprF64Min".p(),
        EXPR_F64_MAX => return c"kExprF64Max".p(),
        EXPR_F64_COPY_SIGN => return c"kExprF64CopySign".p(),
        EXPR_I32_CONVERT_I64 => return c"kExprI32ConvertI64".p(),
        EXPR_I32_S_CONVERT_F32 => return c"kExprI32SConvertF32".p(),
        EXPR_I32_U_CONVERT_F32 => return c"kExprI32UConvertF32".p(),
        EXPR_I32_S_CONVERT_F64 => return c"kExprI32SConvertF64".p(),
        EXPR_I32_U_CONVERT_F64 => return c"kExprI32UConvertF64".p(),
        EXPR_I64_S_CONVERT_I32 => return c"kExprI64SConvertI32".p(),
        EXPR_I64_U_CONVERT_I32 => return c"kExprI64UConvertI32".p(),
        EXPR_I64_S_CONVERT_F32 => return c"kExprI64SConvertF32".p(),
        EXPR_I64_U_CONVERT_F32 => return c"kExprI64UConvertF32".p(),
        EXPR_I64_S_CONVERT_F64 => return c"kExprI64SConvertF64".p(),
        EXPR_I64_U_CONVERT_F64 => return c"kExprI64UConvertF64".p(),
        EXPR_F32_S_CONVERT_I32 => return c"kExprF32SConvertI32".p(),
        EXPR_F32_U_CONVERT_I32 => return c"kExprF32UConvertI32".p(),
        EXPR_F32_S_CONVERT_I64 => return c"kExprF32SConvertI64".p(),
        EXPR_F32_U_CONVERT_I64 => return c"kExprF32UConvertI64".p(),
        EXPR_F32_CONVERT_F64 => return c"kExprF32ConvertF64".p(),
        EXPR_F64_S_CONVERT_I32 => return c"kExprF64SConvertI32".p(),
        EXPR_F64_U_CONVERT_I32 => return c"kExprF64UConvertI32".p(),
        EXPR_F64_S_CONVERT_I64 => return c"kExprF64SConvertI64".p(),
        EXPR_F64_U_CONVERT_I64 => return c"kExprF64UConvertI64".p(),
        EXPR_F64_CONVERT_F32 => return c"kExprF64ConvertF32".p(),
        EXPR_I32_REINTERPRET_F32 => return c"kExprI32ReinterpretF32".p(),
        EXPR_I64_REINTERPRET_F64 => return c"kExprI64ReinterpretF64".p(),
        EXPR_F32_REINTERPRET_I32 => return c"kExprF32ReinterpretI32".p(),
        EXPR_F64_REINTERPRET_I64 => return c"kExprF64ReinterpretI64".p(),
        EXPR_I32_STORE_MEM => return c"kExprI32StoreMem".p(),
        EXPR_I64_STORE_MEM => return c"kExprI64StoreMem".p(),
        EXPR_F32_STORE_MEM => return c"kExprF32StoreMem".p(),
        EXPR_F64_STORE_MEM => return c"kExprF64StoreMem".p(),
        EXPR_I32_STORE_MEM8 => return c"kExprI32StoreMem8".p(),
        EXPR_I32_STORE_MEM16 => return c"kExprI32StoreMem16".p(),
        EXPR_I64_STORE_MEM8 => return c"kExprI64StoreMem8".p(),
        EXPR_I64_STORE_MEM16 => return c"kExprI64StoreMem16".p(),
        EXPR_I64_STORE_MEM32 => return c"kExprI64StoreMem32".p(),
        EXPR_F32_STORE_MEM_F16 => return c"kExprF32StoreMemF16".p(),
        EXPR_I32_LOAD_MEM => return c"kExprI32LoadMem".p(),
        EXPR_I64_LOAD_MEM => return c"kExprI64LoadMem".p(),
        EXPR_F32_LOAD_MEM => return c"kExprF32LoadMem".p(),
        EXPR_F64_LOAD_MEM => return c"kExprF64LoadMem".p(),
        EXPR_I32_LOAD_MEM8_S => return c"kExprI32LoadMem8S".p(),
        EXPR_I32_LOAD_MEM8_U => return c"kExprI32LoadMem8U".p(),
        EXPR_I32_LOAD_MEM16_S => return c"kExprI32LoadMem16S".p(),
        EXPR_I32_LOAD_MEM16_U => return c"kExprI32LoadMem16U".p(),
        EXPR_I64_LOAD_MEM8_S => return c"kExprI64LoadMem8S".p(),
        EXPR_I64_LOAD_MEM8_U => return c"kExprI64LoadMem8U".p(),
        EXPR_I64_LOAD_MEM16_S => return c"kExprI64LoadMem16S".p(),
        EXPR_I64_LOAD_MEM16_U => return c"kExprI64LoadMem16U".p(),
        EXPR_I64_LOAD_MEM32_S => return c"kExprI64LoadMem32S".p(),
        EXPR_I64_LOAD_MEM32_U => return c"kExprI64LoadMem32U".p(),
        EXPR_F32_LOAD_MEM_F16 => return c"kExprF32LoadMemF16".p(),
        EXPR_MEMORY_SIZE => return c"kExprMemorySize".p(),
        EXPR_MEMORY_GROW => return c"kExprMemoryGrow".p(),
        EXPR_I8X16_SWIZZLE => return c"kExprI8x16Swizzle".p(),
        EXPR_I8X16_SPLAT => return c"kExprI8x16Splat".p(),
        EXPR_I16X8_SPLAT => return c"kExprI16x8Splat".p(),
        EXPR_I32X4_SPLAT => return c"kExprI32x4Splat".p(),
        EXPR_I64X2_SPLAT => return c"kExprI64x2Splat".p(),
        EXPR_F32X4_SPLAT => return c"kExprF32x4Splat".p(),
        EXPR_F64X2_SPLAT => return c"kExprF64x2Splat".p(),
        EXPR_I8X16_EQ => return c"kExprI8x16Eq".p(),
        EXPR_I8X16_NE => return c"kExprI8x16Ne".p(),
        EXPR_I8X16_LT_S => return c"kExprI8x16LtS".p(),
        EXPR_I8X16_LT_U => return c"kExprI8x16LtU".p(),
        EXPR_I8X16_GT_S => return c"kExprI8x16GtS".p(),
        EXPR_I8X16_GT_U => return c"kExprI8x16GtU".p(),
        EXPR_I8X16_LE_S => return c"kExprI8x16LeS".p(),
        EXPR_I8X16_LE_U => return c"kExprI8x16LeU".p(),
        EXPR_I8X16_GE_S => return c"kExprI8x16GeS".p(),
        EXPR_I8X16_GE_U => return c"kExprI8x16GeU".p(),
        EXPR_I16X8_EQ => return c"kExprI16x8Eq".p(),
        EXPR_I16X8_NE => return c"kExprI16x8Ne".p(),
        EXPR_I16X8_LT_S => return c"kExprI16x8LtS".p(),
        EXPR_I16X8_LT_U => return c"kExprI16x8LtU".p(),
        EXPR_I16X8_GT_S => return c"kExprI16x8GtS".p(),
        EXPR_I16X8_GT_U => return c"kExprI16x8GtU".p(),
        EXPR_I16X8_LE_S => return c"kExprI16x8LeS".p(),
        EXPR_I16X8_LE_U => return c"kExprI16x8LeU".p(),
        EXPR_I16X8_GE_S => return c"kExprI16x8GeS".p(),
        EXPR_I16X8_GE_U => return c"kExprI16x8GeU".p(),
        EXPR_I32X4_EQ => return c"kExprI32x4Eq".p(),
        EXPR_I32X4_NE => return c"kExprI32x4Ne".p(),
        EXPR_I32X4_LT_S => return c"kExprI32x4LtS".p(),
        EXPR_I32X4_LT_U => return c"kExprI32x4LtU".p(),
        EXPR_I32X4_GT_S => return c"kExprI32x4GtS".p(),
        EXPR_I32X4_GT_U => return c"kExprI32x4GtU".p(),
        EXPR_I32X4_LE_S => return c"kExprI32x4LeS".p(),
        EXPR_I32X4_LE_U => return c"kExprI32x4LeU".p(),
        EXPR_I32X4_GE_S => return c"kExprI32x4GeS".p(),
        EXPR_I32X4_GE_U => return c"kExprI32x4GeU".p(),
        EXPR_F32X4_EQ => return c"kExprF32x4Eq".p(),
        EXPR_F32X4_NE => return c"kExprF32x4Ne".p(),
        EXPR_F32X4_LT => return c"kExprF32x4Lt".p(),
        EXPR_F32X4_GT => return c"kExprF32x4Gt".p(),
        EXPR_F32X4_LE => return c"kExprF32x4Le".p(),
        EXPR_F32X4_GE => return c"kExprF32x4Ge".p(),
        EXPR_F64X2_EQ => return c"kExprF64x2Eq".p(),
        EXPR_F64X2_NE => return c"kExprF64x2Ne".p(),
        EXPR_F64X2_LT => return c"kExprF64x2Lt".p(),
        EXPR_F64X2_GT => return c"kExprF64x2Gt".p(),
        EXPR_F64X2_LE => return c"kExprF64x2Le".p(),
        EXPR_F64X2_GE => return c"kExprF64x2Ge".p(),
        EXPR_S128_NOT => return c"kExprS128Not".p(),
        EXPR_S128_AND => return c"kExprS128And".p(),
        EXPR_S128_AND_NOT => return c"kExprS128AndNot".p(),
        EXPR_S128_OR => return c"kExprS128Or".p(),
        EXPR_S128_XOR => return c"kExprS128Xor".p(),
        EXPR_S128_SELECT => return c"kExprS128Select".p(),
        EXPR_V128_ANY_TRUE => return c"kExprV128AnyTrue".p(),
        EXPR_F32X4_DEMOTE_F64X2_ZERO => return c"kExprF32x4DemoteF64x2Zero".p(),
        EXPR_F64X2_PROMOTE_LOW_F32X4 => return c"kExprF64x2PromoteLowF32x4".p(),
        EXPR_I8X16_ABS => return c"kExprI8x16Abs".p(),
        EXPR_I8X16_NEG => return c"kExprI8x16Neg".p(),
        EXPR_I8X16_POPCNT => return c"kExprI8x16Popcnt".p(),
        EXPR_I8X16_ALL_TRUE => return c"kExprI8x16AllTrue".p(),
        EXPR_I8X16_BIT_MASK => return c"kExprI8x16BitMask".p(),
        EXPR_I8X16_S_CONVERT_I16X8 => return c"kExprI8x16SConvertI16x8".p(),
        EXPR_I8X16_U_CONVERT_I16X8 => return c"kExprI8x16UConvertI16x8".p(),
        EXPR_F32X4_CEIL => return c"kExprF32x4Ceil".p(),
        EXPR_F32X4_FLOOR => return c"kExprF32x4Floor".p(),
        EXPR_F32X4_TRUNC => return c"kExprF32x4Trunc".p(),
        EXPR_F32X4_NEAREST_INT => return c"kExprF32x4NearestInt".p(),
        EXPR_I8X16_SHL => return c"kExprI8x16Shl".p(),
        EXPR_I8X16_SHR_S => return c"kExprI8x16ShrS".p(),
        EXPR_I8X16_SHR_U => return c"kExprI8x16ShrU".p(),
        EXPR_I8X16_ADD => return c"kExprI8x16Add".p(),
        EXPR_I8X16_ADD_SAT_S => return c"kExprI8x16AddSatS".p(),
        EXPR_I8X16_ADD_SAT_U => return c"kExprI8x16AddSatU".p(),
        EXPR_I8X16_SUB => return c"kExprI8x16Sub".p(),
        EXPR_I8X16_SUB_SAT_S => return c"kExprI8x16SubSatS".p(),
        EXPR_I8X16_SUB_SAT_U => return c"kExprI8x16SubSatU".p(),
        EXPR_F64X2_CEIL => return c"kExprF64x2Ceil".p(),
        EXPR_F64X2_FLOOR => return c"kExprF64x2Floor".p(),
        EXPR_I8X16_MIN_S => return c"kExprI8x16MinS".p(),
        EXPR_I8X16_MIN_U => return c"kExprI8x16MinU".p(),
        EXPR_I8X16_MAX_S => return c"kExprI8x16MaxS".p(),
        EXPR_I8X16_MAX_U => return c"kExprI8x16MaxU".p(),
        EXPR_F64X2_TRUNC => return c"kExprF64x2Trunc".p(),
        EXPR_I8X16_ROUNDING_AVERAGE_U => return c"kExprI8x16RoundingAverageU".p(),
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S => return c"kExprI16x8ExtAddPairwiseI8x16S".p(),
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U => return c"kExprI16x8ExtAddPairwiseI8x16U".p(),
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S => return c"kExprI32x4ExtAddPairwiseI16x8S".p(),
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U => return c"kExprI32x4ExtAddPairwiseI16x8U".p(),
        EXPR_I16X8_ABS => return c"kExprI16x8Abs".p(),
        EXPR_I16X8_NEG => return c"kExprI16x8Neg".p(),
        EXPR_I16X8_Q15_MUL_R_SAT_S => return c"kExprI16x8Q15MulRSatS".p(),
        EXPR_I16X8_ALL_TRUE => return c"kExprI16x8AllTrue".p(),
        EXPR_I16X8_BIT_MASK => return c"kExprI16x8BitMask".p(),
        EXPR_I16X8_S_CONVERT_I32X4 => return c"kExprI16x8SConvertI32x4".p(),
        EXPR_I16X8_U_CONVERT_I32X4 => return c"kExprI16x8UConvertI32x4".p(),
        EXPR_I16X8_S_CONVERT_I8X16_LOW => return c"kExprI16x8SConvertI8x16Low".p(),
        EXPR_I16X8_S_CONVERT_I8X16_HIGH => return c"kExprI16x8SConvertI8x16High".p(),
        EXPR_I16X8_U_CONVERT_I8X16_LOW => return c"kExprI16x8UConvertI8x16Low".p(),
        EXPR_I16X8_U_CONVERT_I8X16_HIGH => return c"kExprI16x8UConvertI8x16High".p(),
        EXPR_I16X8_SHL => return c"kExprI16x8Shl".p(),
        EXPR_I16X8_SHR_S => return c"kExprI16x8ShrS".p(),
        EXPR_I16X8_SHR_U => return c"kExprI16x8ShrU".p(),
        EXPR_I16X8_ADD => return c"kExprI16x8Add".p(),
        EXPR_I16X8_ADD_SAT_S => return c"kExprI16x8AddSatS".p(),
        EXPR_I16X8_ADD_SAT_U => return c"kExprI16x8AddSatU".p(),
        EXPR_I16X8_SUB => return c"kExprI16x8Sub".p(),
        EXPR_I16X8_SUB_SAT_S => return c"kExprI16x8SubSatS".p(),
        EXPR_I16X8_SUB_SAT_U => return c"kExprI16x8SubSatU".p(),
        EXPR_F64X2_NEAREST_INT => return c"kExprF64x2NearestInt".p(),
        EXPR_I16X8_MUL => return c"kExprI16x8Mul".p(),
        EXPR_I16X8_MIN_S => return c"kExprI16x8MinS".p(),
        EXPR_I16X8_MIN_U => return c"kExprI16x8MinU".p(),
        EXPR_I16X8_MAX_S => return c"kExprI16x8MaxS".p(),
        EXPR_I16X8_MAX_U => return c"kExprI16x8MaxU".p(),
        EXPR_I16X8_ROUNDING_AVERAGE_U => return c"kExprI16x8RoundingAverageU".p(),
        EXPR_I16X8_EXT_MUL_LOW_I8X16_S => return c"kExprI16x8ExtMulLowI8x16S".p(),
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_S => return c"kExprI16x8ExtMulHighI8x16S".p(),
        EXPR_I16X8_EXT_MUL_LOW_I8X16_U => return c"kExprI16x8ExtMulLowI8x16U".p(),
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_U => return c"kExprI16x8ExtMulHighI8x16U".p(),
        EXPR_I32X4_ABS => return c"kExprI32x4Abs".p(),
        EXPR_I32X4_NEG => return c"kExprI32x4Neg".p(),
        EXPR_I32X4_ALL_TRUE => return c"kExprI32x4AllTrue".p(),
        EXPR_I32X4_BIT_MASK => return c"kExprI32x4BitMask".p(),
        EXPR_I32X4_S_CONVERT_I16X8_LOW => return c"kExprI32x4SConvertI16x8Low".p(),
        EXPR_I32X4_S_CONVERT_I16X8_HIGH => return c"kExprI32x4SConvertI16x8High".p(),
        EXPR_I32X4_U_CONVERT_I16X8_LOW => return c"kExprI32x4UConvertI16x8Low".p(),
        EXPR_I32X4_U_CONVERT_I16X8_HIGH => return c"kExprI32x4UConvertI16x8High".p(),
        EXPR_I32X4_SHL => return c"kExprI32x4Shl".p(),
        EXPR_I32X4_SHR_S => return c"kExprI32x4ShrS".p(),
        EXPR_I32X4_SHR_U => return c"kExprI32x4ShrU".p(),
        EXPR_I32X4_ADD => return c"kExprI32x4Add".p(),
        EXPR_I32X4_SUB => return c"kExprI32x4Sub".p(),
        EXPR_I32X4_MUL => return c"kExprI32x4Mul".p(),
        EXPR_I32X4_MIN_S => return c"kExprI32x4MinS".p(),
        EXPR_I32X4_MIN_U => return c"kExprI32x4MinU".p(),
        EXPR_I32X4_MAX_S => return c"kExprI32x4MaxS".p(),
        EXPR_I32X4_MAX_U => return c"kExprI32x4MaxU".p(),
        EXPR_I32X4_DOT_I16X8_S => return c"kExprI32x4DotI16x8S".p(),
        EXPR_I32X4_EXT_MUL_LOW_I16X8_S => return c"kExprI32x4ExtMulLowI16x8S".p(),
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_S => return c"kExprI32x4ExtMulHighI16x8S".p(),
        EXPR_I32X4_EXT_MUL_LOW_I16X8_U => return c"kExprI32x4ExtMulLowI16x8U".p(),
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_U => return c"kExprI32x4ExtMulHighI16x8U".p(),
        EXPR_I64X2_ABS => return c"kExprI64x2Abs".p(),
        EXPR_I64X2_NEG => return c"kExprI64x2Neg".p(),
        EXPR_I64X2_ALL_TRUE => return c"kExprI64x2AllTrue".p(),
        EXPR_I64X2_BIT_MASK => return c"kExprI64x2BitMask".p(),
        EXPR_I64X2_S_CONVERT_I32X4_LOW => return c"kExprI64x2SConvertI32x4Low".p(),
        EXPR_I64X2_S_CONVERT_I32X4_HIGH => return c"kExprI64x2SConvertI32x4High".p(),
        EXPR_I64X2_U_CONVERT_I32X4_LOW => return c"kExprI64x2UConvertI32x4Low".p(),
        EXPR_I64X2_U_CONVERT_I32X4_HIGH => return c"kExprI64x2UConvertI32x4High".p(),
        EXPR_I64X2_SHL => return c"kExprI64x2Shl".p(),
        EXPR_I64X2_SHR_S => return c"kExprI64x2ShrS".p(),
        EXPR_I64X2_SHR_U => return c"kExprI64x2ShrU".p(),
        EXPR_I64X2_ADD => return c"kExprI64x2Add".p(),
        EXPR_I64X2_SUB => return c"kExprI64x2Sub".p(),
        EXPR_I64X2_MUL => return c"kExprI64x2Mul".p(),
        EXPR_I64X2_EQ => return c"kExprI64x2Eq".p(),
        EXPR_I64X2_NE => return c"kExprI64x2Ne".p(),
        EXPR_I64X2_LT_S => return c"kExprI64x2LtS".p(),
        EXPR_I64X2_GT_S => return c"kExprI64x2GtS".p(),
        EXPR_I64X2_LE_S => return c"kExprI64x2LeS".p(),
        EXPR_I64X2_GE_S => return c"kExprI64x2GeS".p(),
        EXPR_I64X2_EXT_MUL_LOW_I32X4_S => return c"kExprI64x2ExtMulLowI32x4S".p(),
        EXPR_I64X2_EXT_MUL_HIGH_I32X4_S => return c"kExprI64x2ExtMulHighI32x4S".p(),
        EXPR_I64X2_EXT_MUL_LOW_I32X4_U => return c"kExprI64x2ExtMulLowI32x4U".p(),
        EXPR_I64X2_EXT_MUL_HIGH_I32X4_U => return c"kExprI64x2ExtMulHighI32x4U".p(),
        EXPR_F32X4_ABS => return c"kExprF32x4Abs".p(),
        EXPR_F32X4_NEG => return c"kExprF32x4Neg".p(),
        EXPR_F32X4_SQRT => return c"kExprF32x4Sqrt".p(),
        EXPR_F32X4_ADD => return c"kExprF32x4Add".p(),
        EXPR_F32X4_SUB => return c"kExprF32x4Sub".p(),
        EXPR_F32X4_MUL => return c"kExprF32x4Mul".p(),
        EXPR_F32X4_DIV => return c"kExprF32x4Div".p(),
        EXPR_F32X4_MIN => return c"kExprF32x4Min".p(),
        EXPR_F32X4_MAX => return c"kExprF32x4Max".p(),
        EXPR_F32X4_PMIN => return c"kExprF32x4Pmin".p(),
        EXPR_F32X4_PMAX => return c"kExprF32x4Pmax".p(),
        EXPR_F64X2_ABS => return c"kExprF64x2Abs".p(),
        EXPR_F64X2_NEG => return c"kExprF64x2Neg".p(),
        EXPR_F64X2_SQRT => return c"kExprF64x2Sqrt".p(),
        EXPR_F64X2_ADD => return c"kExprF64x2Add".p(),
        EXPR_F64X2_SUB => return c"kExprF64x2Sub".p(),
        EXPR_F64X2_MUL => return c"kExprF64x2Mul".p(),
        EXPR_F64X2_DIV => return c"kExprF64x2Div".p(),
        EXPR_F64X2_MIN => return c"kExprF64x2Min".p(),
        EXPR_F64X2_MAX => return c"kExprF64x2Max".p(),
        EXPR_F64X2_PMIN => return c"kExprF64x2Pmin".p(),
        EXPR_F64X2_PMAX => return c"kExprF64x2Pmax".p(),
        EXPR_I32X4_S_CONVERT_F32X4 => return c"kExprI32x4SConvertF32x4".p(),
        EXPR_I32X4_U_CONVERT_F32X4 => return c"kExprI32x4UConvertF32x4".p(),
        EXPR_F32X4_S_CONVERT_I32X4 => return c"kExprF32x4SConvertI32x4".p(),
        EXPR_F32X4_U_CONVERT_I32X4 => return c"kExprF32x4UConvertI32x4".p(),
        EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO => return c"kExprI32x4TruncSatF64x2SZero".p(),
        EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO => return c"kExprI32x4TruncSatF64x2UZero".p(),
        EXPR_F64X2_CONVERT_LOW_I32X4_S => return c"kExprF64x2ConvertLowI32x4S".p(),
        EXPR_F64X2_CONVERT_LOW_I32X4_U => return c"kExprF64x2ConvertLowI32x4U".p(),
        EXPR_I8X16_RELAXED_SWIZZLE => return c"kExprI8x16RelaxedSwizzle".p(),
        EXPR_I32X4_RELAXED_TRUNC_F32X4_S => return c"kExprI32x4RelaxedTruncF32x4S".p(),
        EXPR_I32X4_RELAXED_TRUNC_F32X4_U => return c"kExprI32x4RelaxedTruncF32x4U".p(),
        EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO => return c"kExprI32x4RelaxedTruncF64x2SZero".p(),
        EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO => return c"kExprI32x4RelaxedTruncF64x2UZero".p(),
        EXPR_F32X4_QFMA => return c"kExprF32x4Qfma".p(),
        EXPR_F32X4_QFMS => return c"kExprF32x4Qfms".p(),
        EXPR_F64X2_QFMA => return c"kExprF64x2Qfma".p(),
        EXPR_F64X2_QFMS => return c"kExprF64x2Qfms".p(),
        EXPR_I8X16_RELAXED_LANE_SELECT => return c"kExprI8x16RelaxedLaneSelect".p(),
        EXPR_I16X8_RELAXED_LANE_SELECT => return c"kExprI16x8RelaxedLaneSelect".p(),
        EXPR_I32X4_RELAXED_LANE_SELECT => return c"kExprI32x4RelaxedLaneSelect".p(),
        EXPR_I64X2_RELAXED_LANE_SELECT => return c"kExprI64x2RelaxedLaneSelect".p(),
        EXPR_F32X4_RELAXED_MIN => return c"kExprF32x4RelaxedMin".p(),
        EXPR_F32X4_RELAXED_MAX => return c"kExprF32x4RelaxedMax".p(),
        EXPR_F64X2_RELAXED_MIN => return c"kExprF64x2RelaxedMin".p(),
        EXPR_F64X2_RELAXED_MAX => return c"kExprF64x2RelaxedMax".p(),
        EXPR_I16X8_RELAXED_Q15_MUL_RS => return c"kExprI16x8RelaxedQ15MulRS".p(),
        EXPR_I16X8_DOT_I8X16_I7X16_S => return c"kExprI16x8DotI8x16I7x16S".p(),
        EXPR_I32X4_DOT_I8X16_I7X16_ADD_S => return c"kExprI32x4DotI8x16I7x16AddS".p(),
        EXPR_F16X8_SPLAT => return c"kExprF16x8Splat".p(),
        EXPR_F16X8_ABS => return c"kExprF16x8Abs".p(),
        EXPR_F16X8_NEG => return c"kExprF16x8Neg".p(),
        EXPR_F16X8_SQRT => return c"kExprF16x8Sqrt".p(),
        EXPR_F16X8_CEIL => return c"kExprF16x8Ceil".p(),
        EXPR_F16X8_FLOOR => return c"kExprF16x8Floor".p(),
        EXPR_F16X8_TRUNC => return c"kExprF16x8Trunc".p(),
        EXPR_F16X8_NEAREST_INT => return c"kExprF16x8NearestInt".p(),
        EXPR_F16X8_EQ => return c"kExprF16x8Eq".p(),
        EXPR_F16X8_NE => return c"kExprF16x8Ne".p(),
        EXPR_F16X8_LT => return c"kExprF16x8Lt".p(),
        EXPR_F16X8_GT => return c"kExprF16x8Gt".p(),
        EXPR_F16X8_LE => return c"kExprF16x8Le".p(),
        EXPR_F16X8_GE => return c"kExprF16x8Ge".p(),
        EXPR_F16X8_ADD => return c"kExprF16x8Add".p(),
        EXPR_F16X8_SUB => return c"kExprF16x8Sub".p(),
        EXPR_F16X8_MUL => return c"kExprF16x8Mul".p(),
        EXPR_F16X8_DIV => return c"kExprF16x8Div".p(),
        EXPR_F16X8_MIN => return c"kExprF16x8Min".p(),
        EXPR_F16X8_MAX => return c"kExprF16x8Max".p(),
        EXPR_F16X8_PMIN => return c"kExprF16x8Pmin".p(),
        EXPR_F16X8_PMAX => return c"kExprF16x8Pmax".p(),
        EXPR_I16X8_S_CONVERT_F16X8 => return c"kExprI16x8SConvertF16x8".p(),
        EXPR_I16X8_U_CONVERT_F16X8 => return c"kExprI16x8UConvertF16x8".p(),
        EXPR_F16X8_S_CONVERT_I16X8 => return c"kExprF16x8SConvertI16x8".p(),
        EXPR_F16X8_U_CONVERT_I16X8 => return c"kExprF16x8UConvertI16x8".p(),
        EXPR_F16X8_DEMOTE_F32X4_ZERO => return c"kExprF16x8DemoteF32x4Zero".p(),
        EXPR_F16X8_DEMOTE_F64X2_ZERO => return c"kExprF16x8DemoteF64x2Zero".p(),
        EXPR_F32X4_PROMOTE_LOW_F16X8 => return c"kExprF32x4PromoteLowF16x8".p(),
        EXPR_F16X8_QFMA => return c"kExprF16x8Qfma".p(),
        EXPR_F16X8_QFMS => return c"kExprF16x8Qfms".p(),
        EXPR_I8X16_EXTRACT_LANE_S => return c"kExprI8x16ExtractLaneS".p(),
        EXPR_I8X16_EXTRACT_LANE_U => return c"kExprI8x16ExtractLaneU".p(),
        EXPR_I16X8_EXTRACT_LANE_S => return c"kExprI16x8ExtractLaneS".p(),
        EXPR_I16X8_EXTRACT_LANE_U => return c"kExprI16x8ExtractLaneU".p(),
        EXPR_I32X4_EXTRACT_LANE => return c"kExprI32x4ExtractLane".p(),
        EXPR_I64X2_EXTRACT_LANE => return c"kExprI64x2ExtractLane".p(),
        EXPR_F32X4_EXTRACT_LANE => return c"kExprF32x4ExtractLane".p(),
        EXPR_F64X2_EXTRACT_LANE => return c"kExprF64x2ExtractLane".p(),
        EXPR_F16X8_EXTRACT_LANE => return c"kExprF16x8ExtractLane".p(),
        EXPR_I8X16_REPLACE_LANE => return c"kExprI8x16ReplaceLane".p(),
        EXPR_I16X8_REPLACE_LANE => return c"kExprI16x8ReplaceLane".p(),
        EXPR_I32X4_REPLACE_LANE => return c"kExprI32x4ReplaceLane".p(),
        EXPR_I64X2_REPLACE_LANE => return c"kExprI64x2ReplaceLane".p(),
        EXPR_F32X4_REPLACE_LANE => return c"kExprF32x4ReplaceLane".p(),
        EXPR_F64X2_REPLACE_LANE => return c"kExprF64x2ReplaceLane".p(),
        EXPR_F16X8_REPLACE_LANE => return c"kExprF16x8ReplaceLane".p(),
        EXPR_I8X16_SHUFFLE => return c"kExprI8x16Shuffle".p(),
        EXPR_S128_LOAD_MEM => return c"kExprS128LoadMem".p(),
        EXPR_S128_LOAD8X8_S => return c"kExprS128Load8x8S".p(),
        EXPR_S128_LOAD8X8_U => return c"kExprS128Load8x8U".p(),
        EXPR_S128_LOAD16X4_S => return c"kExprS128Load16x4S".p(),
        EXPR_S128_LOAD16X4_U => return c"kExprS128Load16x4U".p(),
        EXPR_S128_LOAD32X2_S => return c"kExprS128Load32x2S".p(),
        EXPR_S128_LOAD32X2_U => return c"kExprS128Load32x2U".p(),
        EXPR_S128_LOAD8_SPLAT => return c"kExprS128Load8Splat".p(),
        EXPR_S128_LOAD16_SPLAT => return c"kExprS128Load16Splat".p(),
        EXPR_S128_LOAD32_SPLAT => return c"kExprS128Load32Splat".p(),
        EXPR_S128_LOAD64_SPLAT => return c"kExprS128Load64Splat".p(),
        EXPR_S128_STORE_MEM => return c"kExprS128StoreMem".p(),
        EXPR_S128_LOAD32_ZERO => return c"kExprS128Load32Zero".p(),
        EXPR_S128_LOAD64_ZERO => return c"kExprS128Load64Zero".p(),
        EXPR_S128_LOAD8_LANE => return c"kExprS128Load8Lane".p(),
        EXPR_S128_LOAD16_LANE => return c"kExprS128Load16Lane".p(),
        EXPR_S128_LOAD32_LANE => return c"kExprS128Load32Lane".p(),
        EXPR_S128_LOAD64_LANE => return c"kExprS128Load64Lane".p(),
        EXPR_S128_STORE8_LANE => return c"kExprS128Store8Lane".p(),
        EXPR_S128_STORE16_LANE => return c"kExprS128Store16Lane".p(),
        EXPR_S128_STORE32_LANE => return c"kExprS128Store32Lane".p(),
        EXPR_S128_STORE64_LANE => return c"kExprS128Store64Lane".p(),
        EXPR_S128_CONST => return c"kExprS128Const".p(),
        EXPR_ATOMIC_NOTIFY => return c"kExprAtomicNotify".p(),
        EXPR_I32_ATOMIC_WAIT => return c"kExprI32AtomicWait".p(),
        EXPR_I64_ATOMIC_WAIT => return c"kExprI64AtomicWait".p(),
        EXPR_I32_ATOMIC_LOAD => return c"kExprI32AtomicLoad".p(),
        EXPR_I64_ATOMIC_LOAD => return c"kExprI64AtomicLoad".p(),
        EXPR_I32_ATOMIC_LOAD8_U => return c"kExprI32AtomicLoad8U".p(),
        EXPR_I32_ATOMIC_LOAD16_U => return c"kExprI32AtomicLoad16U".p(),
        EXPR_I64_ATOMIC_LOAD8_U => return c"kExprI64AtomicLoad8U".p(),
        EXPR_I64_ATOMIC_LOAD16_U => return c"kExprI64AtomicLoad16U".p(),
        EXPR_I64_ATOMIC_LOAD32_U => return c"kExprI64AtomicLoad32U".p(),
        EXPR_I32_ATOMIC_STORE => return c"kExprI32AtomicStore".p(),
        EXPR_I64_ATOMIC_STORE => return c"kExprI64AtomicStore".p(),
        EXPR_I32_ATOMIC_STORE8_U => return c"kExprI32AtomicStore8U".p(),
        EXPR_I32_ATOMIC_STORE16_U => return c"kExprI32AtomicStore16U".p(),
        EXPR_I64_ATOMIC_STORE8_U => return c"kExprI64AtomicStore8U".p(),
        EXPR_I64_ATOMIC_STORE16_U => return c"kExprI64AtomicStore16U".p(),
        EXPR_I64_ATOMIC_STORE32_U => return c"kExprI64AtomicStore32U".p(),
        EXPR_I32_ATOMIC_ADD => return c"kExprI32AtomicAdd".p(),
        EXPR_I64_ATOMIC_ADD => return c"kExprI64AtomicAdd".p(),
        EXPR_I32_ATOMIC_ADD8_U => return c"kExprI32AtomicAdd8U".p(),
        EXPR_I32_ATOMIC_ADD16_U => return c"kExprI32AtomicAdd16U".p(),
        EXPR_I64_ATOMIC_ADD8_U => return c"kExprI64AtomicAdd8U".p(),
        EXPR_I64_ATOMIC_ADD16_U => return c"kExprI64AtomicAdd16U".p(),
        EXPR_I64_ATOMIC_ADD32_U => return c"kExprI64AtomicAdd32U".p(),
        EXPR_I32_ATOMIC_SUB => return c"kExprI32AtomicSub".p(),
        EXPR_I64_ATOMIC_SUB => return c"kExprI64AtomicSub".p(),
        EXPR_I32_ATOMIC_SUB8_U => return c"kExprI32AtomicSub8U".p(),
        EXPR_I32_ATOMIC_SUB16_U => return c"kExprI32AtomicSub16U".p(),
        EXPR_I64_ATOMIC_SUB8_U => return c"kExprI64AtomicSub8U".p(),
        EXPR_I64_ATOMIC_SUB16_U => return c"kExprI64AtomicSub16U".p(),
        EXPR_I64_ATOMIC_SUB32_U => return c"kExprI64AtomicSub32U".p(),
        EXPR_I32_ATOMIC_AND => return c"kExprI32AtomicAnd".p(),
        EXPR_I64_ATOMIC_AND => return c"kExprI64AtomicAnd".p(),
        EXPR_I32_ATOMIC_AND8_U => return c"kExprI32AtomicAnd8U".p(),
        EXPR_I32_ATOMIC_AND16_U => return c"kExprI32AtomicAnd16U".p(),
        EXPR_I64_ATOMIC_AND8_U => return c"kExprI64AtomicAnd8U".p(),
        EXPR_I64_ATOMIC_AND16_U => return c"kExprI64AtomicAnd16U".p(),
        EXPR_I64_ATOMIC_AND32_U => return c"kExprI64AtomicAnd32U".p(),
        EXPR_I32_ATOMIC_OR => return c"kExprI32AtomicOr".p(),
        EXPR_I64_ATOMIC_OR => return c"kExprI64AtomicOr".p(),
        EXPR_I32_ATOMIC_OR8_U => return c"kExprI32AtomicOr8U".p(),
        EXPR_I32_ATOMIC_OR16_U => return c"kExprI32AtomicOr16U".p(),
        EXPR_I64_ATOMIC_OR8_U => return c"kExprI64AtomicOr8U".p(),
        EXPR_I64_ATOMIC_OR16_U => return c"kExprI64AtomicOr16U".p(),
        EXPR_I64_ATOMIC_OR32_U => return c"kExprI64AtomicOr32U".p(),
        EXPR_I32_ATOMIC_XOR => return c"kExprI32AtomicXor".p(),
        EXPR_I64_ATOMIC_XOR => return c"kExprI64AtomicXor".p(),
        EXPR_I32_ATOMIC_XOR8_U => return c"kExprI32AtomicXor8U".p(),
        EXPR_I32_ATOMIC_XOR16_U => return c"kExprI32AtomicXor16U".p(),
        EXPR_I64_ATOMIC_XOR8_U => return c"kExprI64AtomicXor8U".p(),
        EXPR_I64_ATOMIC_XOR16_U => return c"kExprI64AtomicXor16U".p(),
        EXPR_I64_ATOMIC_XOR32_U => return c"kExprI64AtomicXor32U".p(),
        EXPR_I32_ATOMIC_EXCHANGE => return c"kExprI32AtomicExchange".p(),
        EXPR_I64_ATOMIC_EXCHANGE => return c"kExprI64AtomicExchange".p(),
        EXPR_I32_ATOMIC_EXCHANGE8_U => return c"kExprI32AtomicExchange8U".p(),
        EXPR_I32_ATOMIC_EXCHANGE16_U => return c"kExprI32AtomicExchange16U".p(),
        EXPR_I64_ATOMIC_EXCHANGE8_U => return c"kExprI64AtomicExchange8U".p(),
        EXPR_I64_ATOMIC_EXCHANGE16_U => return c"kExprI64AtomicExchange16U".p(),
        EXPR_I64_ATOMIC_EXCHANGE32_U => return c"kExprI64AtomicExchange32U".p(),
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE => return c"kExprI32AtomicCompareExchange".p(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE => return c"kExprI64AtomicCompareExchange".p(),
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => return c"kExprI32AtomicCompareExchange8U".p(),
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => return c"kExprI32AtomicCompareExchange16U".p(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => return c"kExprI64AtomicCompareExchange8U".p(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => return c"kExprI64AtomicCompareExchange16U".p(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => return c"kExprI64AtomicCompareExchange32U".p(),
        EXPR_ATOMIC_FENCE => return c"kExprAtomicFence".p(),
        EXPR_I32_S_CONVERT_SAT_F32 => return c"kExprI32SConvertSatF32".p(),
        EXPR_I32_U_CONVERT_SAT_F32 => return c"kExprI32UConvertSatF32".p(),
        EXPR_I32_S_CONVERT_SAT_F64 => return c"kExprI32SConvertSatF64".p(),
        EXPR_I32_U_CONVERT_SAT_F64 => return c"kExprI32UConvertSatF64".p(),
        EXPR_I64_S_CONVERT_SAT_F32 => return c"kExprI64SConvertSatF32".p(),
        EXPR_I64_U_CONVERT_SAT_F32 => return c"kExprI64UConvertSatF32".p(),
        EXPR_I64_S_CONVERT_SAT_F64 => return c"kExprI64SConvertSatF64".p(),
        EXPR_I64_U_CONVERT_SAT_F64 => return c"kExprI64UConvertSatF64".p(),
        EXPR_DATA_DROP => return c"kExprDataDrop".p(),
        EXPR_TABLE_INIT => return c"kExprTableInit".p(),
        EXPR_ELEM_DROP => return c"kExprElemDrop".p(),
        EXPR_TABLE_COPY => return c"kExprTableCopy".p(),
        EXPR_TABLE_SIZE => return c"kExprTableSize".p(),
        EXPR_I64_ADD128 => return c"kExprI64Add128".p(),
        EXPR_I64_SUB128 => return c"kExprI64Sub128".p(),
        EXPR_I64_MUL_WIDE_S => return c"kExprI64MulWideS".p(),
        EXPR_I64_MUL_WIDE_U => return c"kExprI64MulWideU".p(),
        EXPR_MEMORY_INIT => return c"kExprMemoryInit".p(),
        EXPR_MEMORY_COPY => return c"kExprMemoryCopy".p(),
        EXPR_MEMORY_FILL => return c"kExprMemoryFill".p(),
        EXPR_TABLE_GROW => return c"kExprTableGrow".p(),
        EXPR_TABLE_FILL => return c"kExprTableFill".p(),
        EXPR_STRUCT_NEW => return c"kExprStructNew".p(),
        EXPR_STRUCT_NEW_DEFAULT => return c"kExprStructNewDefault".p(),
        EXPR_STRUCT_GET => return c"kExprStructGet".p(),
        EXPR_STRUCT_GET_S => return c"kExprStructGetS".p(),
        EXPR_STRUCT_GET_U => return c"kExprStructGetU".p(),
        EXPR_STRUCT_SET => return c"kExprStructSet".p(),
        EXPR_ARRAY_NEW => return c"kExprArrayNew".p(),
        EXPR_ARRAY_NEW_DEFAULT => return c"kExprArrayNewDefault".p(),
        EXPR_ARRAY_NEW_FIXED => return c"kExprArrayNewFixed".p(),
        EXPR_ARRAY_NEW_DATA => return c"kExprArrayNewData".p(),
        EXPR_ARRAY_NEW_ELEM => return c"kExprArrayNewElem".p(),
        EXPR_ARRAY_GET => return c"kExprArrayGet".p(),
        EXPR_ARRAY_GET_S => return c"kExprArrayGetS".p(),
        EXPR_ARRAY_GET_U => return c"kExprArrayGetU".p(),
        EXPR_ARRAY_SET => return c"kExprArraySet".p(),
        EXPR_ARRAY_LEN => return c"kExprArrayLen".p(),
        EXPR_ARRAY_FILL => return c"kExprArrayFill".p(),
        EXPR_ARRAY_COPY => return c"kExprArrayCopy".p(),
        EXPR_ARRAY_INIT_DATA => return c"kExprArrayInitData".p(),
        EXPR_ARRAY_INIT_ELEM => return c"kExprArrayInitElem".p(),
        EXPR_REF_TEST => return c"kExprRefTest".p(),
        EXPR_REF_TEST_NULL => return c"kExprRefTestNull".p(),
        EXPR_REF_CAST => return c"kExprRefCast".p(),
        EXPR_REF_CAST_NULL => return c"kExprRefCastNull".p(),
        EXPR_BR_ON_CAST => return c"kExprBrOnCast".p(),
        EXPR_BR_ON_CAST_FAIL => return c"kExprBrOnCastFail".p(),
        EXPR_ANY_CONVERT_EXTERN => return c"kExprAnyConvertExtern".p(),
        EXPR_EXTERN_CONVERT_ANY => return c"kExprExternConvertAny".p(),
        EXPR_REF_I31 => return c"kExprRefI31".p(),
        EXPR_I31_GET_S => return c"kExprI31GetS".p(),
        EXPR_I31_GET_U => return c"kExprI31GetU".p(),
        EXPR_REF_I31_SHARED => return c"kExprRefI31Shared".p(),
        EXPR_STRUCT_NEW_DESC => return c"kExprStructNewDesc".p(),
        EXPR_STRUCT_NEW_DEFAULT_DESC => return c"kExprStructNewDefaultDesc".p(),
        EXPR_REF_GET_DESC => return c"kExprRefGetDesc".p(),
        EXPR_REF_CAST_DESC_EQ => return c"kExprRefCastDescEq".p(),
        EXPR_REF_CAST_DESC_EQ_NULL => return c"kExprRefCastDescEqNull".p(),
        EXPR_BR_ON_CAST_DESC_EQ => return c"kExprBrOnCastDescEq".p(),
        EXPR_BR_ON_CAST_DESC_EQ_FAIL => return c"kExprBrOnCastDescEqFail".p(),
        EXPR_REF_CAST_NOP => return c"kExprRefCastNop".p(),
        EXPR_STRING_NEW_UTF8 => return c"kExprStringNewUtf8".p(),
        EXPR_STRING_NEW_WTF16 => return c"kExprStringNewWtf16".p(),
        EXPR_STRING_CONST => return c"kExprStringConst".p(),
        EXPR_STRING_MEASURE_UTF8 => return c"kExprStringMeasureUtf8".p(),
        EXPR_STRING_MEASURE_WTF8 => return c"kExprStringMeasureWtf8".p(),
        EXPR_STRING_MEASURE_WTF16 => return c"kExprStringMeasureWtf16".p(),
        EXPR_STRING_ENCODE_UTF8 => return c"kExprStringEncodeUtf8".p(),
        EXPR_STRING_ENCODE_WTF16 => return c"kExprStringEncodeWtf16".p(),
        EXPR_STRING_CONCAT => return c"kExprStringConcat".p(),
        EXPR_STRING_EQ => return c"kExprStringEq".p(),
        EXPR_STRING_IS_USV_SEQUENCE => return c"kExprStringIsUSVSequence".p(),
        EXPR_STRING_NEW_LOSSY_UTF8 => return c"kExprStringNewLossyUtf8".p(),
        EXPR_STRING_NEW_WTF8 => return c"kExprStringNewWtf8".p(),
        EXPR_STRING_ENCODE_LOSSY_UTF8 => return c"kExprStringEncodeLossyUtf8".p(),
        EXPR_STRING_ENCODE_WTF8 => return c"kExprStringEncodeWtf8".p(),
        EXPR_STRING_NEW_UTF8_TRY => return c"kExprStringNewUtf8Try".p(),
        EXPR_STRING_AS_WTF8 => return c"kExprStringAsWtf8".p(),
        EXPR_STRING_VIEW_WTF8_ADVANCE => return c"kExprStringViewWtf8Advance".p(),
        EXPR_STRING_VIEW_WTF8_ENCODE_UTF8 => return c"kExprStringViewWtf8EncodeUtf8".p(),
        EXPR_STRING_VIEW_WTF8_SLICE => return c"kExprStringViewWtf8Slice".p(),
        EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8 => return c"kExprStringViewWtf8EncodeLossyUtf8".p(),
        EXPR_STRING_VIEW_WTF8_ENCODE_WTF8 => return c"kExprStringViewWtf8EncodeWtf8".p(),
        EXPR_STRING_AS_WTF16 => return c"kExprStringAsWtf16".p(),
        EXPR_STRING_VIEW_WTF16_LENGTH => return c"kExprStringViewWtf16Length".p(),
        EXPR_STRING_VIEW_WTF16_GET_CODEUNIT => return c"kExprStringViewWtf16GetCodeunit".p(),
        EXPR_STRING_VIEW_WTF16_ENCODE => return c"kExprStringViewWtf16Encode".p(),
        EXPR_STRING_VIEW_WTF16_SLICE => return c"kExprStringViewWtf16Slice".p(),
        EXPR_STRING_AS_ITER => return c"kExprStringAsIter".p(),
        EXPR_STRING_VIEW_ITER_NEXT => return c"kExprStringViewIterNext".p(),
        EXPR_STRING_VIEW_ITER_ADVANCE => return c"kExprStringViewIterAdvance".p(),
        EXPR_STRING_VIEW_ITER_REWIND => return c"kExprStringViewIterRewind".p(),
        EXPR_STRING_VIEW_ITER_SLICE => return c"kExprStringViewIterSlice".p(),
        EXPR_STRING_COMPARE => return c"kExprStringCompare".p(),
        EXPR_STRING_FROM_CODE_POINT => return c"kExprStringFromCodePoint".p(),
        EXPR_STRING_HASH => return c"kExprStringHash".p(),
        EXPR_STRING_NEW_UTF8_ARRAY => return c"kExprStringNewUtf8Array".p(),
        EXPR_STRING_NEW_WTF16_ARRAY => return c"kExprStringNewWtf16Array".p(),
        EXPR_STRING_ENCODE_UTF8_ARRAY => return c"kExprStringEncodeUtf8Array".p(),
        EXPR_STRING_ENCODE_WTF16_ARRAY => return c"kExprStringEncodeWtf16Array".p(),
        EXPR_STRING_NEW_LOSSY_UTF8_ARRAY => return c"kExprStringNewLossyUtf8Array".p(),
        EXPR_STRING_NEW_WTF8_ARRAY => return c"kExprStringNewWtf8Array".p(),
        EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY => return c"kExprStringEncodeLossyUtf8Array".p(),
        EXPR_STRING_ENCODE_WTF8_ARRAY => return c"kExprStringEncodeWtf8Array".p(),
        EXPR_STRING_NEW_UTF8_ARRAY_TRY => return c"kExprStringNewUtf8ArrayTry".p(),
        EXPR_PAUSE => return c"kExprPause".p(),
        EXPR_STRUCT_WAIT => return c"kExprStructWait".p(),
        EXPR_WAITQUEUE_NOTIFY => return c"kExprWaitqueueNotify".p(),
        EXPR_WAITQUEUE_NEW => return c"kExprWaitqueueNew".p(),
        EXPR_ARRAY_WAIT => return c"kExprArrayWait".p(),
        EXPR_PUBLISH => return c"kExprPublish".p(),
        EXPR_STRUCT_ATOMIC_GET => return c"kExprStructAtomicGet".p(),
        EXPR_STRUCT_ATOMIC_GET_S => return c"kExprStructAtomicGetS".p(),
        EXPR_STRUCT_ATOMIC_GET_U => return c"kExprStructAtomicGetU".p(),
        EXPR_STRUCT_ATOMIC_SET => return c"kExprStructAtomicSet".p(),
        EXPR_STRUCT_ATOMIC_ADD => return c"kExprStructAtomicAdd".p(),
        EXPR_STRUCT_ATOMIC_SUB => return c"kExprStructAtomicSub".p(),
        EXPR_STRUCT_ATOMIC_AND => return c"kExprStructAtomicAnd".p(),
        EXPR_STRUCT_ATOMIC_OR => return c"kExprStructAtomicOr".p(),
        EXPR_STRUCT_ATOMIC_XOR => return c"kExprStructAtomicXor".p(),
        EXPR_STRUCT_ATOMIC_EXCHANGE => return c"kExprStructAtomicExchange".p(),
        EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE => return c"kExprStructAtomicCompareExchange".p(),
        EXPR_ARRAY_ATOMIC_GET => return c"kExprArrayAtomicGet".p(),
        EXPR_ARRAY_ATOMIC_GET_S => return c"kExprArrayAtomicGetS".p(),
        EXPR_ARRAY_ATOMIC_GET_U => return c"kExprArrayAtomicGetU".p(),
        EXPR_ARRAY_ATOMIC_SET => return c"kExprArrayAtomicSet".p(),
        EXPR_ARRAY_ATOMIC_ADD => return c"kExprArrayAtomicAdd".p(),
        EXPR_ARRAY_ATOMIC_SUB => return c"kExprArrayAtomicSub".p(),
        EXPR_ARRAY_ATOMIC_AND => return c"kExprArrayAtomicAnd".p(),
        EXPR_ARRAY_ATOMIC_OR => return c"kExprArrayAtomicOr".p(),
        EXPR_ARRAY_ATOMIC_XOR => return c"kExprArrayAtomicXor".p(),
        EXPR_ARRAY_ATOMIC_EXCHANGE => return c"kExprArrayAtomicExchange".p(),
        EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => return c"kExprArrayAtomicCompareExchange".p(),
        EXPR_I32_S_EXTEND_I8 => return c"kExprI32SExtendI8".p(),
        EXPR_I32_S_EXTEND_I16 => return c"kExprI32SExtendI16".p(),
        EXPR_I64_S_EXTEND_I8 => return c"kExprI64SExtendI8".p(),
        EXPR_I64_S_EXTEND_I16 => return c"kExprI64SExtendI16".p(),
        EXPR_I64_S_EXTEND_I32 => return c"kExprI64SExtendI32".p(),
        EXPR_CONT_NEW => return c"kExprContNew".p(),
        EXPR_CONT_BIND => return c"kExprContBind".p(),
        EXPR_SUSPEND => return c"kExprSuspend".p(),
        EXPR_RESUME => return c"kExprResume".p(),
        EXPR_RESUME_THROW => return c"kExprResumeThrow".p(),
        EXPR_RESUME_THROW_REF => return c"kExprResumeThrowRef".p(),
        EXPR_SWITCH => return c"kExprSwitch".p(),
        _ => {}
    }
    c"Unknown".p()
}

#[inline]
pub unsafe fn prefix_name(prefix_opcode: WasmOpcode) -> Ptr<i8> {
    match prefix_opcode {
        GC_PREFIX => c"kGCPrefix".p(),
        NUMERIC_PREFIX => c"kNumericPrefix".p(),
        SIMD_PREFIX => c"kSimdPrefix".p(),
        ATOMIC_PREFIX => c"kAtomicPrefix".p(),
        _ => c"Unknown prefix".p(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitFunctionDis {
    pub base: WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
    pub names: Ptr<MjsunitNamesProvider>,
    pub indentation: Indentation,
    pub current_opcode: WasmOpcode,
}

rt::derives!(MjsunitFunctionDis, base: WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>);

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn destroy(&self) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        func_index: u32,
        detected: Ptr<WasmDetectedFeatures>,
        sig: Ptr<FunctionSig>,
        start: Ptr<u8>,
        end: Ptr<u8>,
        offset: u32,
        mjsunit_names: Ptr<MjsunitNamesProvider>,
        indentation: Indentation,
    ) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(self, zone, module, WasmEnabledFeatures::all(), detected, sig, start, end, offset);
        self.m().vptr = Ptr::new(rt::table!(MJSUNIT_FUNCTION_DIS_VTABLE));
        self.m().names = mjsunit_names;
        self.m().indentation = indentation;
    }

    #[inline]
    pub unsafe fn print_prefixed_opcode(&self, out: Ptr<StringBuilder>, prefix: WasmOpcode) -> WasmOpcode {
        let mut prefixed = self.read_u32v::<FullValidationTag, Ptr<i8>>(self.pc.add(1), c"LEB32".p()).first;
        if self.failed() {
            string_builder::shl(string_builder::shl(out, prefix_name(prefix)), c", ".p());
            return prefix;
        }
        let shift: i32 = if prefixed > 0xFF { 12 } else { 8 };
        let opcode: WasmOpcode = ((prefix as i32) << shift) as u32 | prefixed;
        if prefixed <= 0x7F {
            if opcode != EXPR_S128_CONST {
                string_builder::shl(string_builder::shl(out, prefix_name(prefix)), c", ".p());
                string_builder::shl(string_builder::shl(out, raw_opcode_name(opcode)), c",".p());
            }
            if opcode == EXPR_ATOMIC_FENCE {
                // Unused zero-byte.
                string_builder::shl(out, c" 0,".p());
            }
        } else if prefix == SIMD_PREFIX {
            if prefixed > 0xFF {
                string_builder::shl(
                    string_builder::shl(string_builder::shl(out, c"kSimdPrefix, ...".p()), raw_opcode_name(opcode)),
                    c",".p(),
                );
            } else {
                string_builder::shl(
                    string_builder::shl(string_builder::shl(out, c"...SimdInstr(".p()), raw_opcode_name(opcode)),
                    c"),".p(),
                );
            }
        } else if prefix == GC_PREFIX {
            string_builder::shl(
                string_builder::shl(string_builder::shl(out, c"...GCInstr(".p()), raw_opcode_name(opcode)),
                c"),".p(),
            );
        } else {
            // Invalid module.
            string_builder::shl(
                shl_i8(
                    shl_i8(
                        string_builder::shl(out, c"0x".p()),
                        *HEX_CHARS.p().cast::<i8>().offset((prefix as i32 >> 4) as isize),
                    ),
                    *HEX_CHARS.p().cast::<i8>().offset((prefix & 0xF) as i32 as isize),
                ),
                c", ".p(),
            );
            while prefixed > 0 {
                let mut chunk = prefixed & 0x7F;
                prefixed >>= 7;
                if prefixed != 0 {
                    chunk |= 0x80;
                }
                string_builder::shl(
                    shl_i8(
                        shl_i8(
                            string_builder::shl(out, c"0x".p()),
                            *HEX_CHARS.p().cast::<i8>().offset((chunk >> 4) as isize),
                        ),
                        *HEX_CHARS.p().cast::<i8>().offset((chunk & 0xF) as isize),
                    ),
                    c", ".p(),
                );
            }
        }
        opcode
    }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<MjsunitNamesProvider> { self.names }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitFunctionDisVtable {
    pub destroy: unsafe fn(*mut MjsunitFunctionDis),
    pub delete: unsafe fn(*mut MjsunitFunctionDis),
    pub on_first_error: unsafe fn(*mut MjsunitFunctionDis),
}

impl rt::Destroy for MjsunitFunctionDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut MjsunitFunctionDis) { MjsunitFunctionDis::destroy(&*this) }
}

pub static MJSUNIT_FUNCTION_DIS_VTABLE: rt::Const<(rt::VTable<MjsunitFunctionDisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MjsunitFunctionDisVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
        },
    },));

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn write_mjsunit(&self, out: Ptr<MultiLineStringBuilder>) {
        if !self.more() {
            string_builder::shl(out.cast(), c".addBodyWithEnd([]);  // Invalid: missing kExprEnd.".p());
            return;
        }
        if self.end == self.pc.add(1) && *self.pc == EXPR_END as u8 {
            string_builder::shl(out.cast(), c".addBody([]);".p());
            return;
        }
        // Emit the locals.
        let locals_length = self.decode_locals(self.pc);
        if self.failed() {
            string_builder::shl(out.cast(), c"// Failed to decode locals\n".p());
            return;
        }
        let num_params = self.sig.parameter_count() as u32;
        if self.num_locals > num_params {
            let mut pos = num_params;
            let mut count: u32 = 1;
            while pos < self.num_locals {
                let type_ = *self.local_types.offset(pos as isize);
                while pos.wrapping_add(count) < self.num_locals
                    && (*self.local_types.offset(pos.wrapping_add(count) as isize)).eq(type_)
                {
                    count = count.wrapping_add(1);
                }
                if pos > num_params {
                    wasm_disassembler_impl::shl(out.cast(), self.indentation);
                }
                string_builder::shl(out.cast(), c".addLocals(".p());
                self.names().print_value_type(out.cast(), type_, OutputContext::EmitObjects);
                string_builder::shl(shl_u32(string_builder::shl(out.cast(), c", ".p()), count), c")  // ".p());
                self.names().print_local_name(out.cast(), pos);
                if count > 1 {
                    string_builder::shl(out.cast(), c" - ".p());
                    self.names().print_local_name(out.cast(), pos.wrapping_add(count).wrapping_sub(1));
                }
                out.next_line(0);
                pos = pos.wrapping_add(count);
                count = 1;
            }
            wasm_disassembler_impl::shl(out.cast(), self.indentation);
        }
        self.consume_bytes(locals_length, c"skip".p());
        // Emit the function body.
        string_builder::shl(out.cast(), c".addBody([".p());
        out.next_line(0);
        self.indentation.increase();
        let base_indentation = self.indentation.current();
        while self.pc < self.end && self.ok() {
            let mut opcode = *self.pc as WasmOpcode;
            if WasmOpcodes::is_prefix_opcode(opcode) {
                wasm_disassembler_impl::shl(out.cast(), self.indentation);
                opcode = self.print_prefixed_opcode(out.cast(), opcode);
            } else {
                let mut decrease_indentation = false;
                let mut increase_indentation_after = false;
                let mut bailout = false;
                let mut print_instruction = true;
                match opcode {
                    EXPR_END => {
                        // Don't print the final "end", it's implicit in {addBody()}.
                        if self.pc.add(1) == self.end {
                            bailout = true;
                        } else {
                            decrease_indentation = true;
                        }
                    }
                    EXPR_DELEGATE => {
                        decrease_indentation = true;
                    }
                    EXPR_ELSE | EXPR_CATCH | EXPR_CATCH_ALL => {
                        decrease_indentation = true;
                        increase_indentation_after = true;
                    }
                    EXPR_BLOCK | EXPR_IF | EXPR_LOOP | EXPR_TRY | EXPR_TRY_TABLE => {
                        increase_indentation_after = true;
                    }
                    EXPR_I32_CONST | EXPR_I64_CONST | EXPR_F32_CONST | EXPR_F64_CONST => {
                        print_instruction = false;
                    }
                    _ => {
                        // The other instructions get no special treatment.
                    }
                }
                if decrease_indentation && self.indentation.current() > base_indentation {
                    self.indentation.decrease();
                }
                if bailout {
                    break;
                }
                wasm_disassembler_impl::shl(out.cast(), self.indentation);
                if print_instruction {
                    string_builder::shl(string_builder::shl(out.cast(), raw_opcode_name(opcode)), c",".p());
                }
                if increase_indentation_after {
                    self.indentation.increase();
                }
            }
            self.m().current_opcode = opcode;
            let v = self.print_mjsunit_immediates_and_get_length(out.cast());
            self.m().pc = self.pc.offset(v as isize);
            out.next_line(0);
        }
        self.indentation.decrease();
        string_builder::shl(wasm_disassembler_impl::shl(out.cast(), self.indentation), c"]);".p());
        out.next_line(0);
    }
}

#[inline]
pub unsafe fn printf32_const(out: Ptr<StringBuilder>, imm: Ptr<ImmF32Immediate>) {
    let mut bits = bit_cast::<u32, _>(imm.value.p());
    if bits == 0x80000000 {
        string_builder::shl(out, c"wasmF32Const(-0)".p());
        return;
    }
    if isnan(imm.value) {
        string_builder::shl(out, c"[kExprF32Const".p());
        for _ in 0..4i32 {
            let chunk = bits & 0xFF;
            bits >>= 8;
            shl_i8(
                shl_i8(
                    string_builder::shl(out, c", 0x".p()),
                    *HEX_CHARS.p().cast::<i8>().offset((chunk >> 4) as isize),
                ),
                *HEX_CHARS.p().cast::<i8>().offset((chunk & 0xF) as isize),
            );
        }
        string_builder::shl(out, c"]".p());
        return;
    }
    rt::local!(buffer, [i8; 100]);
    let str_ = double_to_string_view(imm.value as f64, array_vector(buffer));
    string_builder::shl(shl_string_view(string_builder::shl(out, c"wasmF32Const(".p()), str_), c")".p());
}

#[inline]
pub unsafe fn printf64_const(out: Ptr<StringBuilder>, imm: Ptr<ImmF64Immediate>) {
    let mut bits = bit_cast::<usize, _>(imm.value.p());
    if bits == bit_cast::<usize, f64>(Ptr::to(&mut -0.0)) {
        string_builder::shl(out, c"wasmF64Const(-0)".p());
        return;
    }
    if isnan_f64(imm.value) {
        string_builder::shl(out, c"[kExprF64Const".p());
        for _ in 0..8i32 {
            let chunk = (bits & 0xFF) as u32;
            bits >>= 8;
            shl_i8(
                shl_i8(
                    string_builder::shl(out, c", 0x".p()),
                    *HEX_CHARS.p().cast::<i8>().offset((chunk >> 4) as isize),
                ),
                *HEX_CHARS.p().cast::<i8>().offset((chunk & 0xF) as isize),
            );
        }
        string_builder::shl(out, c"]".p());
        return;
    }
    rt::local!(buffer, [i8; 100]);
    let str_ = double_to_string_view(imm.value, array_vector(buffer));
    string_builder::shl(shl_string_view(string_builder::shl(out, c"wasmF64Const(".p()), str_), c")".p());
}

#[inline]
pub unsafe fn print_i64_const(out: Ptr<StringBuilder>, imm: Ptr<ImmI64Immediate>) {
    string_builder::shl(out, c"wasmI64Const(".p());
    if imm.value >= 0 {
        shl_usize(out, imm.value as usize);
    } else {
        shl_usize(string_builder::shl(out, c"-".p()), (!(imm.value as usize)).wrapping_add(1));
    }
    string_builder::shl(out, c"n)".p()); // `n` to make it a BigInt literal.
}

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn decode_global_initializer(&self, out: Ptr<StringBuilder>) {
        // Special: Pretty-print simple constants (that aren't handled by the
        // i32 special case at the caller).
        let length = rt::ptr_diff(self.end, self.pc) as u32;
        if *self.end.sub(1) as i32 == EXPR_END as i32 {
            if *self.pc as i32 == EXPR_F32_CONST as i32 && length == 6 {
                let mut imm = ImmF32Immediate::new_full_validation_tag(self.p().cast(), self.pc.add(1));
                printf32_const(out, imm.p());
                return;
            }
            if *self.pc as i32 == EXPR_F64_CONST as i32 && length == 10 {
                let mut imm = ImmF64Immediate::new_full_validation_tag(self.p().cast(), self.pc.add(1));
                printf64_const(out, imm.p());
                return;
            }
            if *self.pc as i32 == EXPR_I64_CONST as i32 {
                let mut imm = ImmI64Immediate::new_full_validation_tag(self.p().cast(), self.pc.add(1));
                if length == 2u32.wrapping_add(imm.length) {
                    print_i64_const(out, imm.p());
                    return;
                }
            }
        }
        // Regular path.
        string_builder::shl(out, c"[".p());
        let old_cursor = out.cursor();
        while self.pc < self.end && self.ok() {
            let mut opcode = *self.pc as WasmOpcode;
            if WasmOpcodes::is_prefix_opcode(opcode) {
                opcode = self.print_prefixed_opcode(out, opcode);
            } else {
                // Don't print the final "end".
                if opcode == EXPR_END && self.pc.add(1) == self.end {
                    break;
                }
                // Constants will decide whether to print the instruction.
                if opcode != EXPR_I32_CONST
                    && opcode != EXPR_I64_CONST
                    && opcode != EXPR_F32_CONST
                    && opcode != EXPR_F64_CONST
                {
                    string_builder::shl(string_builder::shl(out, raw_opcode_name(opcode)), c",".p());
                }
            }
            self.m().current_opcode = opcode;
            let v = self.print_mjsunit_immediates_and_get_length(out);
            self.m().pc = self.pc.offset(v as isize);
        }
        if out.cursor() != old_cursor {
            // If anything was written, then it ends with a comma. Erase that to
            // replace it with ']' for conciseness.
            rt::dcheck!(*out.cursor().sub(1) as u8 == b',');
            out.backspace();
        }
        string_builder::shl(out, c"]".p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitImmediatesPrinter {
    pub out: Ptr<StringBuilder>,
    pub owner: Ptr<MjsunitFunctionDis>,
}

impl MjsunitImmediatesPrinter {
    #[inline]
    pub unsafe fn new(out: Ptr<StringBuilder>, owner: Ptr<MjsunitFunctionDis>) -> Self { Self { out, owner } }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<MjsunitNamesProvider> { self.owner.names }

    #[inline]
    pub unsafe fn print_signature(&self, sig_index: ModuleTypeIndex) {
        string_builder::shl(self.out, c" ".p());
        if self.owner.module.has_signature(sig_index) {
            self.names().print_sig_type(self.out, sig_index, OutputContext::EmitWireBytes);
        } else {
            string_builder::shl(shl_module_type_index(self.out, sig_index), c" /* invalid signature */".p());
        }
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn block_type(&self, imm: Ptr<BlockTypeImmediate>) {
        if imm.sig.all().begin().is_null() {
            self.print_signature(imm.sig_index);
        } else if imm.sig.return_count() == 0 {
            string_builder::shl(self.out, c" kWasmVoid,".p());
        } else {
            string_builder::shl(self.out, c" ".p());
            self.names().print_value_type(self.out, imm.sig.get_return(0), OutputContext::EmitWireBytes);
            string_builder::shl(self.out, c",".p());
        }
    }

    #[inline]
    pub unsafe fn heap_type(&self, type_: HeapType) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_heap_type(self.out, type_, OutputContext::EmitWireBytes);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn heap_type_heap_type_immediate(&self, imm: HeapTypeImmediate) { self.heap_type(imm.type_); }

    #[inline]
    pub unsafe fn value_type(&self, type_: ValueType) {
        if self.owner.current_opcode == EXPR_BR_ON_CAST
            || self.owner.current_opcode == EXPR_BR_ON_CAST_FAIL
            || self.owner.current_opcode == EXPR_BR_ON_CAST_DESC_EQ
            || self.owner.current_opcode == EXPR_BR_ON_CAST_DESC_EQ_FAIL
        {
            // We somewhat incorrectly use the {ValueType} callback rather than
            // {HeapType()} for br_on_cast[_desc][_fail], because that's convenient
            // for disassembling to the text format. For module builder output,
            // fix that hack here, by dispatching back to {HeapType()}.
            self.heap_type(type_.heap_type());
            return;
        }
        string_builder::shl(self.out, c" ".p());
        self.names().print_value_type(self.out, type_, OutputContext::EmitWireBytes);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn br_on_cast_flags(&self, flags: Ptr<BrOnCastImmediate>) {
        string_builder::shl(self.out, c" 0b".p());
        string_builder::shl(
            self.out,
            (if (flags.raw_value & 2) != 0 { Ptr::new(rt::literal(b"1\0")) } else { Ptr::new(rt::literal(b"0\0")) })
                .cast(),
        );
        string_builder::shl(
            self.out,
            (if (flags.raw_value & 1) != 0 { Ptr::new(rt::literal(b"1\0")) } else { Ptr::new(rt::literal(b"0\0")) })
                .cast(),
        );
        string_builder::shl(
            string_builder::shl(
                string_builder::shl(
                    string_builder::shl(
                        string_builder::shl(self.out, c" /* ".p()),
                        if flags.flags.src_is_null { Ptr::new(rt::EMPTY.as_ptr()) } else { c"non-".p() },
                    ),
                    c"nullable -> ".p(),
                ),
                if flags.flags.res_is_null { Ptr::new(rt::EMPTY.as_ptr()) } else { c"non-".p() },
            ),
            c"nullable */,".p(),
        );
    }

    #[inline]
    pub unsafe fn branch_depth(&self, imm: BranchDepthImmediate) { self.write_unsigned_leb(imm.depth); }

    #[inline]
    pub unsafe fn branch_table(&self, imm: Ptr<BranchTableImmediate>) {
        self.write_unsigned_leb(imm.table_count);
        let mut pc = imm.table;
        // i == table_count is the default case.
        let mut i: u32 = 0;
        while i <= imm.table_count {
            let pair { first: target, second: length } =
                self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
            pc = pc.offset(length as isize);
            self.write_unsigned_leb(target);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn try_table(&self, imm: Ptr<BranchTableImmediate>) {
        self.write_unsigned_leb(imm.table_count);
        self.owner.indentation.increase();
        self.owner.indentation.increase();
        let mut pc = imm.table;
        let mut i: u32 = 0;
        while i < imm.table_count {
            wasm_disassembler_impl::shl(string_builder::shl(self.out, c"\n".p()), self.owner.indentation);
            let kind = self.owner.read_u8::<FullValidationTag, Ptr<i8>>(pc, c"expected 1 byte".p());
            pc = pc.add(1);
            match kind {
                CATCH => {
                    string_builder::shl(self.out, c"kCatchNoRef, ".p());
                }
                CATCH_REF => {
                    string_builder::shl(self.out, c"kCatchRef, ".p());
                }
                CATCH_ALL => {
                    string_builder::shl(self.out, c"kCatchAllNoRef, ".p());
                }
                CATCH_ALL_REF => {
                    string_builder::shl(self.out, c"kCatchAllRef, ".p());
                }
                _ => {
                    shl_i32(self.out, kind as i32);
                }
            }
            if kind == CATCH || kind == CATCH_REF {
                let pair { first: tag, second: length } =
                    self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
                pc = pc.offset(length as isize);
                self.names().print_tag_reference_leb(self.out, tag);
                string_builder::shl(self.out, c", ".p());
            }
            let pair { first: target, second: length } =
                self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
            pc = pc.offset(length as isize);
            string_builder::shl(shl_u32(self.out, target), c",".p());
            i += 1;
        }
        self.owner.indentation.decrease();
        self.owner.indentation.decrease();
    }

    #[inline]
    pub unsafe fn effect_handler_table(&self, imm: Ptr<EffectHandlerTableImmediate>) {
        let mut pc = imm.table;
        self.owner.indentation.increase();
        self.owner.indentation.increase();
        let mut i: u32 = 0;
        while i < imm.table_count {
            wasm_disassembler_impl::shl(string_builder::shl(self.out, c"\n".p()), self.owner.indentation);
            let kind = self.owner.read_u8::<FullValidationTag, Ptr<i8>>(pc, c"expected 1 byte".p());
            pc = pc.add(1);
            if kind == ON_SUSPEND {
                string_builder::shl(self.out, c"kOnSuspend, ".p());
                let pair { first: tag, second: taglength } =
                    self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
                pc = pc.offset(taglength as isize);
                self.names().print_tag_reference_leb(self.out, tag);
                string_builder::shl(self.out, c", ".p());
                let pair { first: target, second: label_length } =
                    self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
                pc = pc.offset(label_length as isize);
                string_builder::shl(shl_u32(self.out, target), c",".p());
            } else {
                string_builder::shl(self.out, c"kOnSwitch, ".p());
                let tag = self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p()).first;
                self.names().print_tag_reference_leb(self.out, tag);
                string_builder::shl(self.out, c", ".p());
            }
            i += 1;
        }
        self.owner.indentation.decrease();
        self.owner.indentation.decrease();
    }

    #[inline]
    pub unsafe fn call_indirect(&self, imm: Ptr<CallIndirectImmediate>) {
        self.print_signature(imm.sig_imm.index);
        self.table_index(imm.table_imm.p());
    }

    #[inline]
    pub unsafe fn select_type(&self, imm: Ptr<SelectTypeImmediate>) {
        string_builder::shl(self.out, c" 1, ".p()); // One type.
        self.names().print_value_type(self.out, imm.type_, OutputContext::EmitWireBytes);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn memory_access(&self, imm: Ptr<MemoryAccessImmediate>) {
        let is_prefixed = WasmOpcodes::extract_prefix(self.owner.current_opcode) != 0;
        let imm_pc = self.owner.pc().offset(if is_prefixed { 2i32 } else { 1i32 } as isize);
        let raw_flags = self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(imm_pc, c"LEB32".p()).first;
        self.write_unsigned_leb(raw_flags);
        if (raw_flags & 0x40) != 0 {
            self.write_unsigned_leb(imm.mem_index);
        }
        if (raw_flags & 0x20) != 0 {
            if imm.memory_order == atomic_memory_order::ACQ_REL {
                if WasmOpcodes::is_atomic_rmw_opcode(self.owner.current_opcode) {
                    string_builder::shl(self.out, c" kAtomicAcqRel + (kAtomicAcqRel << 4),".p());
                } else {
                    string_builder::shl(self.out, c" kAtomicAcqRel,".p());
                }
            } else if imm.memory_order == atomic_memory_order::SEQ_CST {
                if WasmOpcodes::is_atomic_rmw_opcode(self.owner.current_opcode) {
                    string_builder::shl(self.out, c" kAtomicSeqCst + (kAtomicSeqCst << 4),".p());
                } else {
                    string_builder::shl(self.out, c" kAtomicSeqCst,".p());
                }
            } else {
                string_builder::shl(
                    shl_i32(string_builder::shl(self.out, c" /* INVALID */ ".p()), imm.memory_order as i32),
                    c",".p(),
                );
            }
        }
        if (imm.mem_index as usize) < self.owner.module.memories.size()
            && self.owner.module.memories.index(imm.mem_index as usize).is_memory64()
        {
            self.write_leb64(imm.offset);
        } else {
            // DCHECK_LE(imm.offset, std::numeric_limits<uint32_t>::max());
            self.write_unsigned_leb(imm.offset as u32);
        }
    }

    #[inline]
    pub unsafe fn memory_order(&self, memory_order: Ptr<MemoryOrderImmediate>) {
        match memory_order.order {
            atomic_memory_order::ACQ_REL => {
                string_builder::shl(self.out, c" kAtomicAcqRel,".p());
                return;
            }
            atomic_memory_order::SEQ_CST => {
                string_builder::shl(self.out, c" kAtomicSeqCst,".p());
                return;
            }
            _ => {}
        }
        shl_i8(shl_i32(string_builder::shl(self.out, c" /* INVALID */ ".p()), memory_order.order as i32), b',' as i8);
    }

    #[inline]
    pub unsafe fn simd_lane(&self, imm: Ptr<SimdLaneImmediate>) {
        string_builder::shl(shl_i32(string_builder::shl(self.out, c" ".p()), imm.lane as i32), c",".p());
    }

    #[inline]
    pub unsafe fn field(&self, imm: Ptr<FieldImmediate>) {
        self.type_index(imm.struct_imm.base.p());
        self.write_unsigned_leb(imm.field_imm.index);
    }

    #[inline]
    pub unsafe fn length(&self, imm: IndexImmediate) { self.write_unsigned_leb(imm.index); }

    #[inline]
    pub unsafe fn tag_index(&self, imm: Ptr<TagIndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_tag_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn function_index(&self, imm: Ptr<IndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_function_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn type_index(&self, imm: Ptr<TypeIndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_type_index(self.out, imm.index, OutputContext::EmitWireBytes);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn local_index(&self, imm: Ptr<IndexImmediate>) {
        self.write_unsigned_leb(imm.index);
        string_builder::shl(self.out, c"  // ".p());
        self.names().print_local_name(self.out, imm.index);
    }

    #[inline]
    pub unsafe fn global_index(&self, imm: Ptr<IndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_global_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn table_index(&self, imm: Ptr<TableIndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_table_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn memory_index(&self, imm: Ptr<MemoryIndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_memory_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn data_segment_index(&self, imm: Ptr<IndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_data_segment_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn elem_segment_index(&self, imm: Ptr<IndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_element_segment_reference_leb(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn i32_const(&self, imm: Ptr<ImmI32Immediate>) {
        if imm.value >= 0 && imm.value <= 0x3F {
            string_builder::shl(shl_i32(string_builder::shl(self.out, c"kExprI32Const, ".p()), imm.value), c",".p());
        } else {
            string_builder::shl(shl_i32(string_builder::shl(self.out, c"...wasmI32Const(".p()), imm.value), c"),".p());
        }
    }

    #[inline]
    pub unsafe fn i64_const(&self, imm: Ptr<ImmI64Immediate>) {
        if imm.value >= 0 && imm.value <= 0x3F {
            shl_i8(shl_u32(string_builder::shl(self.out, c"kExprI64Const, ".p()), imm.value as u32), b',' as i8);
            return;
        }
        string_builder::shl(self.out, c"...".p());
        print_i64_const(self.out, imm);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn f32_const(&self, imm: Ptr<ImmF32Immediate>) {
        string_builder::shl(self.out, c"...".p());
        printf32_const(self.out, imm);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn f64_const(&self, imm: Ptr<ImmF64Immediate>) {
        string_builder::shl(self.out, c"...".p());
        printf64_const(self.out, imm);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn s128_const(&self, imm: Ptr<Simd128Immediate>) {
        if self.owner.current_opcode == EXPR_I8X16_SHUFFLE {
            for i in 0..16i32 {
                string_builder::shl(
                    shl_u32(
                        string_builder::shl(self.out, c" ".p()),
                        *imm.value.p().cast::<u8>().offset(i as isize) as u32,
                    ),
                    c",".p(),
                );
            }
        } else {
            // DCHECK_EQ(owner->current_opcode, EXPR_S128_CONST);
            string_builder::shl(self.out, c"...wasmS128Const([".p());
            for i in 0..16i32 {
                if i > 0 {
                    string_builder::shl(self.out, c", ".p());
                }
                shl_u32(self.out, *imm.value.p().cast::<u8>().offset(i as isize) as u32);
            }
            string_builder::shl(self.out, c"]),".p());
        }
    }

    #[inline]
    pub unsafe fn string_const(&self, imm: Ptr<StringConstImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_string_literal_reference(self.out, imm.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn memory_init(&self, imm: Ptr<MemoryInitImmediate>) {
        self.data_segment_index(imm.data_segment.p());
        self.write_unsigned_leb(imm.memory.index);
    }

    #[inline]
    pub unsafe fn memory_copy(&self, imm: Ptr<MemoryCopyImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_memory_reference_leb(self.out, imm.memory_dst.index);
        string_builder::shl(self.out, c", ".p());
        self.names().print_memory_reference_leb(self.out, imm.memory_src.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn table_init(&self, imm: Ptr<TableInitImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_element_segment_reference_leb(self.out, imm.element_segment.index);
        string_builder::shl(self.out, c", ".p());
        self.names().print_table_reference_leb(self.out, imm.table.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn table_copy(&self, imm: Ptr<TableCopyImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_table_reference_leb(self.out, imm.table_dst.index);
        string_builder::shl(self.out, c", ".p());
        self.names().print_table_reference_leb(self.out, imm.table_src.index);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn array_copy(&self, dst: Ptr<TypeIndexImmediate>, src: Ptr<TypeIndexImmediate>) {
        string_builder::shl(self.out, c" ".p());
        self.names().print_type_index(self.out, dst.index, OutputContext::EmitWireBytes);
        string_builder::shl(self.out, c", ".p());
        self.names().print_type_index(self.out, src.index, OutputContext::EmitWireBytes);
        string_builder::shl(self.out, c",".p());
    }

    #[inline]
    pub unsafe fn write_unsigned_leb(&self, value: u32) {
        if value < 128 {
            string_builder::shl(shl_u32(string_builder::shl(self.out, c" ".p()), value), c",".p());
        } else {
            string_builder::shl(shl_u32(string_builder::shl(self.out, c" ...wasmUnsignedLeb(".p()), value), c"),".p());
        }
    }

    #[inline]
    pub unsafe fn write_leb64(&self, value: usize) {
        if value < 128 {
            string_builder::shl(shl_usize(string_builder::shl(self.out, c" ".p()), value), c",".p());
        } else {
            // TODO(jkummerow): Technically we should use an unsigned version,
            // but the module builder doesn't offer one yet.
            string_builder::shl(
                shl_usize(string_builder::shl(self.out, c" ...wasmSignedLeb64(".p()), value),
                c"n),".p(),
            );
        }
    }
}

impl MjsunitFunctionDis {
    /// For opcodes that produce constants (such as `EXPR_I32_CONST`), this prints
    /// more than just the immediate: it also decides whether to use
    /// "kExprI32Const, 0," or "...wasmI32Const(1234567)".
    #[inline]
    pub unsafe fn print_mjsunit_immediates_and_get_length(&self, out: Ptr<StringBuilder>) -> u32 {
        let mut imm_printer = MjsunitImmediatesPrinter::new(out, self.p());
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_full_validation_tag_mjsunit_immediates_printer(self.p().cast(), self.pc, imm_printer.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitModuleDis {
    pub out: Ptr<MultiLineStringBuilder>,
    pub module: Ptr<WasmModule>,
    pub names_provider: Ptr<NamesProvider>,
    pub mjsunit_names: MjsunitNamesProvider,
    pub offsets: OffsetsProvider,
    pub wire_bytes: ModuleWireBytes,
    pub zone: Zone,
    pub has_error: bool,
}

impl MjsunitModuleDis {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.zone.destroy();
        self.offsets.destroy();
        self.mjsunit_names.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        out: Ptr<MultiLineStringBuilder>,
        module: Ptr<WasmModule>,
        names: Ptr<NamesProvider>,
        wire_bytes: ModuleWireBytes,
        allocator: Ptr<AccountingAllocator>,
        has_error: bool,
    ) {
        self.m().out = out;
        self.m().module = module;
        self.m().names_provider = names;
        self.mjsunit_names.construct(module, wire_bytes);
        self.offsets.construct();
        self.m().wire_bytes = wire_bytes;
        self.zone.construct(allocator, c"disassembler".p());
        self.m().has_error = has_error;
        self.offsets.collect_offsets(module, wire_bytes.module_bytes());
    }

    #[inline]
    pub unsafe fn print_module(&self, extra_flags: string_view, emit_call_main: bool) {
        tzset();
        let mut current_time = time(ptr::null_mut());
        let mut current_localtime = rt::room!(tm);
        localtime_r(current_time.p().raw(), current_localtime.p().raw());
        let year: i32 = 1900i32.wrapping_add(current_localtime.tm_year);
        // TODO(jkummerow): It would be neat to dynamically detect additional
        // necessary --wasm-foo feature flags and add them.
        // That requires decoding/validating functions before getting here though.
        string_builder::shl(shl_string_view(string_builder::shl(shl_i32(string_builder::shl(self.out.cast(), c"// Copyright ".p()), year), c" the V8 project authors. All rights reserved.\n// Use of this source code is governed by a BSD-style license that can be\n// found in the LICENSE file.\n\n// Flags: --experimental-fuzzing --wasm-staging".p()), extra_flags), c"\n\nd8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');\n\nconst builder = new WasmModuleBuilder();".p());
        self.out.next_line(0);
        // Module name, if present.
        if self.module.name.is_set() {
            string_builder::shl(self.out.cast(), c"builder.setName('".p());
            self.print_name(self.module.name);
            string_builder::shl(self.out.cast(), c"');".p());
            self.out.next_line(0);
        }
        // Types.
        // TODO(14616): Support shared types.

        // Support self-referential and mutually-recursive types.
        rt::scoped!(NeededAt, needed_at = NeededAt::new(self.module.types.size()));
        let mut i: u32 = 0;
        while (i as usize) < self.module.types.size() {
            let type_ = self.module.types.index(i as usize);
            if type_.has_descriptor() {
                needed_at.record(type_.descriptor, i);
            }
            if type_.is_descriptor() {
                needed_at.record(type_.describes, i);
            }
            if !type_.supertype.eq(NO_SUPER_TYPE) {
                needed_at.record(type_.supertype, i);
            }
            if self.module.has_struct(ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let struct_type = *type_.struct_type();
                let mut fi: u32 = 0;
                while fi < struct_type.field_count() {
                    needed_at.record_value_type(struct_type.field(fi), i);
                    fi += 1;
                }
            } else if self.module.has_array(ModuleTypeIndex { base: TypeIndex { index: i } }) {
                needed_at.record_value_type((*type_.array_type()).element_type(), i);
            } else if self.module.has_signature(ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let sig = type_.function_sig;
                let mut pi: usize = 0;
                while pi < sig.parameter_count() {
                    needed_at.record_value_type(sig.get_param(pi), i);
                    pi += 1;
                }
                let mut ri: usize = 0;
                while ri < sig.return_count() {
                    needed_at.record_value_type(sig.get_return(ri), i);
                    ri += 1;
                }
            } else {
                rt::dcheck!(self.module.has_cont_type(ModuleTypeIndex { base: TypeIndex { index: i } }));
                needed_at.record((*type_.cont_type()).contfun_typeindex(), i);
            }
            i = i.wrapping_add(1);
        }
        let mut recgroup_index: u32 = 0;
        let mut recgroup = self.offsets.recgroup(recgroup_index);
        recgroup_index = recgroup_index.wrapping_add(1);
        let mut in_explicit_recgroup = false;
        let mut i: u32 = 0;
        while (i as usize) < self.module.types.size() {
            while i == recgroup.start_type_index {
                string_builder::shl(self.out.cast(), c"builder.startRecGroup();".p());
                self.out.next_line(0);
                if recgroup.end_type_index == i {
                    // Empty recgroup.
                    string_builder::shl(self.out.cast(), c"builder.endRecGroup();".p());
                    self.out.next_line(0);
                    rt::dcheck!(!in_explicit_recgroup);
                    recgroup = self.offsets.recgroup(recgroup_index);
                    recgroup_index = recgroup_index.wrapping_add(1);
                } else {
                    in_explicit_recgroup = true;
                    break;
                }
            }
            let end_index: u32 = if recgroup.end_type_index != OffsetsProviderRecGroup::INVALID {
                recgroup.end_type_index
            } else {
                i.wrapping_add(1)
            };
            for pre in i..end_index {
                if needed_at.index(pre) == i {
                    string_builder::shl(self.out.cast(), c"let ".p());
                    self.names()
                        .print_type_variable_name(self.out.cast(), ModuleTypeIndex { base: TypeIndex { index: pre } });
                    if pre == i {
                        string_builder::shl(self.out.cast(), c" = builder.nextTypeIndex();".p());
                    } else {
                        string_builder::shl(
                            shl_u32(
                                string_builder::shl(self.out.cast(), c" = builder.nextTypeIndex() + ".p()),
                                pre.wrapping_sub(i),
                            ),
                            c";".p(),
                        );
                    }
                    self.out.next_line(0);
                }
            }
            let type_ = self.module.types.index(i as usize);
            let supertype = type_.supertype;
            let is_final = type_.is_final;
            let is_shared = type_.is_shared;
            if needed_at.index(i) > i {
                string_builder::shl(self.out.cast(), c"let ".p());
                self.names()
                    .print_type_variable_name(self.out.cast(), ModuleTypeIndex { base: TypeIndex { index: i } });
                string_builder::shl(self.out.cast(), c" = ".p());
            } else {
                string_builder::shl(self.out.cast(), c"/* ".p());
                self.names()
                    .print_type_variable_name(self.out.cast(), ModuleTypeIndex { base: TypeIndex { index: i } });
                string_builder::shl(self.out.cast(), c" */ ".p());
            }
            if self.module.has_struct(ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let struct_type = *type_.struct_type();
                string_builder::shl(self.out.cast(), c"builder.addStruct({fields: [".p());
                let mut fi: u32 = 0;
                while fi < struct_type.field_count() {
                    if fi > 0 {
                        string_builder::shl(self.out.cast(), c", ".p());
                    }
                    string_builder::shl(self.out.cast(), c"makeField(".p());
                    self.names().print_value_type(self.out.cast(), struct_type.field(fi), OutputContext::EmitObjects);
                    string_builder::shl(
                        string_builder::shl(self.out.cast(), c", ".p()),
                        if struct_type.mutability(fi) { c"true".p() } else { c"false".p() },
                    );
                    string_builder::shl(self.out.cast(), c")".p());
                    fi += 1;
                }
                string_builder::shl(self.out.cast(), c"]".p());
                if !supertype.eq(NO_SUPER_TYPE) {
                    string_builder::shl(self.out.cast(), c", supertype: ".p());
                    self.names().print_type_variable_name(self.out.cast(), supertype);
                }
                if is_final {
                    string_builder::shl(self.out.cast(), c", final: true".p());
                }
                if *is_shared.to_ref() {
                    string_builder::shl(self.out.cast(), c", shared: true".p());
                }
                if type_.has_descriptor() {
                    string_builder::shl(self.out.cast(), c", descriptor: ".p());
                    self.names().print_type_variable_name(self.out.cast(), type_.descriptor);
                }
                if type_.is_descriptor() {
                    string_builder::shl(self.out.cast(), c", describes: ".p());
                    self.names().print_type_variable_name(self.out.cast(), type_.describes);
                }
                string_builder::shl(self.out.cast(), c"});".p());
                self.out.next_line(0);
            } else if self.module.has_array(ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let array_type = *self.module.types.index(i as usize).array_type();
                string_builder::shl(self.out.cast(), c"builder.addArray(".p());
                self.names().print_value_type(self.out.cast(), array_type.element_type(), OutputContext::EmitObjects);
                let immutable = !array_type.mutability();
                if immutable || !supertype.eq(NO_SUPER_TYPE) || is_final || *is_shared.to_ref() {
                    string_builder::shl(self.out.cast(), c", {".p());
                    let mut need_comma = false;
                    if immutable {
                        string_builder::shl(self.out.cast(), c"mutable: false".p());
                        need_comma = true;
                    }
                    if !supertype.eq(NO_SUPER_TYPE) {
                        if need_comma {
                            string_builder::shl(self.out.cast(), c", ".p());
                        }
                        string_builder::shl(self.out.cast(), c"supertype: ".p());
                        self.names().print_type_index(self.out.cast(), supertype, OutputContext::EmitObjects);
                        need_comma = true;
                    }
                    if is_final {
                        if need_comma {
                            string_builder::shl(self.out.cast(), c", ".p());
                        }
                        string_builder::shl(self.out.cast(), c"final: true".p());
                        need_comma = true;
                    }
                    if *is_shared.to_ref() {
                        if need_comma {
                            string_builder::shl(self.out.cast(), c", ".p());
                        }
                        string_builder::shl(self.out.cast(), c"shared: true".p());
                        need_comma = true;
                    }
                    string_builder::shl(self.out.cast(), c"}".p());
                }
                string_builder::shl(self.out.cast(), c");".p());
                self.out.next_line(0);
            } else {
                rt::dcheck!(self.module.has_signature(ModuleTypeIndex { base: TypeIndex { index: i } }));
                let sig = self.module.types.index(i as usize).function_sig;
                string_builder::shl(self.out.cast(), c"builder.addType(".p());
                self.names().print_make_signature(self.out.cast(), sig);
                if !is_final || !supertype.eq(NO_SUPER_TYPE) {
                    string_builder::shl(self.out.cast(), c", ".p());
                    if !supertype.eq(NO_SUPER_TYPE) {
                        self.names().print_type_index(self.out.cast(), supertype, OutputContext::EmitObjects);
                    } else {
                        string_builder::shl(self.out.cast(), c"kNoSuperType".p());
                    }
                    if !is_final || *is_shared.to_ref() {
                        string_builder::shl(self.out.cast(), if is_final { c", true".p() } else { c", false".p() });
                    }
                    if *is_shared.to_ref() {
                        string_builder::shl(self.out.cast(), c", true".p());
                    }
                }
                string_builder::shl(self.out.cast(), c");".p());
                self.out.next_line(0);
            }
            if in_explicit_recgroup && i == recgroup.end_type_index.wrapping_sub(1) {
                in_explicit_recgroup = false;
                string_builder::shl(self.out.cast(), c"builder.endRecGroup();".p());
                self.out.next_line(0);
                recgroup = self.offsets.recgroup(recgroup_index);
                recgroup_index = recgroup_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        while recgroup.valid() {
            // There could be empty recgroups at the end of the type section.
            // DCHECK_GE(recgroup.start_type_index, module->types.size());
            rt::dcheck!(recgroup.start_type_index == recgroup.end_type_index);
            string_builder::shl(self.out.cast(), c"builder.startRecgroup();\nbuilder.endRecGroup();".p());
            self.out.next_line(0);
            recgroup = self.offsets.recgroup(recgroup_index);
            recgroup_index = recgroup_index.wrapping_add(1);
        }
        // Imports.
        for imported in rt::each(self.module.import_table.begin().__i, self.module.import_table.end().__i) {
            string_builder::shl(self.out.cast(), c"let ".p());
            match imported.kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    self.names().print_function_variable_name(self.out.cast(), imported.index);
                    shl(
                        string_builder::shl(self.out.cast(), c" = builder.addImport('".p()),
                        self.v(imported.module_name),
                    );
                    string_builder::shl(
                        shl(string_builder::shl(self.out.cast(), c"', '".p()), self.v(imported.field_name)),
                        c"', ".p(),
                    );
                    self.names().print_type_index(
                        self.out.cast(),
                        self.module.functions.index(imported.index as usize).sig_index,
                        OutputContext::EmitObjects,
                    );
                    if imported.kind == EXTERNAL_EXACT_FUNCTION {
                        string_builder::shl(self.out.cast(), c", kExternalExactFunction".p());
                    }
                }
                EXTERNAL_TABLE => {
                    self.names().print_table_name(self.out.cast(), imported.index);
                    shl(
                        string_builder::shl(self.out.cast(), c" = builder.addImportedTable('".p()),
                        self.v(imported.module_name),
                    );
                    string_builder::shl(
                        shl(string_builder::shl(self.out.cast(), c"', '".p()), self.v(imported.field_name)),
                        c"', ".p(),
                    );
                    let table = self.module.tables.index(imported.index as usize);
                    string_builder::shl(shl_u32(self.out.cast(), table.initial_size), c", ".p());
                    if table.has_maximum_size {
                        string_builder::shl(shl_usize(self.out.cast(), table.maximum_size), c", ".p());
                    } else {
                        string_builder::shl(self.out.cast(), c"undefined, ".p());
                    }
                    self.names().print_value_type(self.out.cast(), table.type_, OutputContext::EmitObjects);
                    string_builder::shl(
                        string_builder::shl(self.out.cast(), c", /*shared*/ ".p()),
                        if *table.shared.to_ref() { c"true".p() } else { c"false".p() },
                    );
                    if table.is_table64() {
                        string_builder::shl(self.out.cast(), c", true".p());
                    }
                }
                EXTERNAL_GLOBAL => {
                    self.names().print_global_name(self.out.cast(), imported.index);
                    shl(
                        string_builder::shl(self.out.cast(), c" = builder.addImportedGlobal('".p()),
                        self.v(imported.module_name),
                    );
                    string_builder::shl(
                        shl(string_builder::shl(self.out.cast(), c"', '".p()), self.v(imported.field_name)),
                        c"', ".p(),
                    );
                    let global = self.module.globals.index(imported.index as usize);
                    self.names().print_value_type(self.out.cast(), global.type_, OutputContext::EmitObjects);
                    if global.mutability || *global.shared.to_ref() {
                        string_builder::shl(
                            string_builder::shl(self.out.cast(), c", ".p()),
                            if global.mutability { c"true".p() } else { c"false".p() },
                        );
                    }
                    if *global.shared.to_ref() {
                        string_builder::shl(self.out.cast(), c", true".p());
                    }
                }
                EXTERNAL_MEMORY => {
                    self.names().print_memory_name(self.out.cast(), imported.index);
                    shl(
                        string_builder::shl(self.out.cast(), c" = builder.addImportedMemory('".p()),
                        self.v(imported.module_name),
                    );
                    string_builder::shl(
                        shl(string_builder::shl(self.out.cast(), c"', '".p()), self.v(imported.field_name)),
                        c"', ".p(),
                    );
                    let memory = self.module.memories.index(imported.index as usize);
                    string_builder::shl(shl_u32(self.out.cast(), memory.initial_pages), c", ".p());
                    if memory.has_maximum_pages {
                        string_builder::shl(shl_usize(self.out.cast(), memory.maximum_pages), c", ".p());
                    } else {
                        string_builder::shl(self.out.cast(), c"undefined, ".p());
                    }
                    string_builder::shl(
                        self.out.cast(),
                        if *memory.is_shared.to_ref() { c"true".p() } else { c"false".p() },
                    );
                    if memory.is_memory64() {
                        string_builder::shl(self.out.cast(), c", true".p());
                    }
                }
                EXTERNAL_TAG => {
                    self.names().print_tag_name(self.out.cast(), imported.index);
                    shl(
                        string_builder::shl(self.out.cast(), c" = builder.addImportedTag('".p()),
                        self.v(imported.module_name),
                    );
                    string_builder::shl(
                        shl(string_builder::shl(self.out.cast(), c"', '".p()), self.v(imported.field_name)),
                        c"', ".p(),
                    );
                    self.names().print_type_index(
                        self.out.cast(),
                        self.module.tags.index(imported.index as usize).sig_index,
                        OutputContext::EmitObjects,
                    );
                }
                _ => {}
            }
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
        }
        // Declare functions (without bodies).
        //
        // TODO(jkummerow): We need function variables to be defined in case they
        // are used by init expressions, element segments, or in function bodies.
        // For now, we just declare all functions up front. We could do this
        // selectively (in the interest of conciseness), if we performed a pre-scan
        // of the module to find functions that are referenced by index anywhere.
        //
        // For testing, we ensure that the order of exports remains the same.
        // So when there are non-function imports, we don't annotate functions
        // as exported right away, but postpone that until the exports section.
        // This behavior is not required for correctness, it just helps with
        // differential testing (roundtripping a module through `wami --mjsunit`
        // and `d8 --dump-wasm-module`).
        let mut export_functions_late = false;
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            if ex.kind != EXTERNAL_FUNCTION || self.module.functions.index(ex.index as usize).imported {
                export_functions_late = true;
                break;
            }
        }
        for func in rt::each(self.module.functions.begin().__i, self.module.functions.end().__i) {
            if func.imported {
                continue;
            }
            let index = func.func_index;
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_function_variable_name(self.out.cast(), index);
            string_builder::shl(self.out.cast(), c" = builder.addFunction(".p());
            if self.names().has_function_name(index) {
                shl_i8(self.out.cast(), b'"' as i8);
                self.names().print_function_name(self.out.cast(), index);
                shl_i8(self.out.cast(), b'"' as i8);
            } else {
                string_builder::shl(self.out.cast(), c"undefined".p());
            }
            string_builder::shl(self.out.cast(), c", ".p());
            shl_u32(string_builder::shl(self.out.cast(), c"$sig".p()), func.sig_index.index);
            string_builder::shl(self.out.cast(), c")".p());
            if func.exported && !export_functions_late {
                for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
                    if ex.kind != EXTERNAL_FUNCTION || ex.index != index {
                        continue;
                    }
                    if self.names().function_name_equals(index, ex.name) {
                        string_builder::shl(self.out.cast(), c".exportFunc()".p());
                    } else {
                        string_builder::shl(self.out.cast(), c".exportAs('".p());
                        self.print_name(ex.name);
                        string_builder::shl(self.out.cast(), c"')".p());
                    }
                }
            }
            string_builder::shl(self.out.cast(), c";".p());
            self.out.next_line(0);
        }
        // Start function.
        if self.module.start_function_index >= 0 {
            string_builder::shl(self.out.cast(), c"builder.addStart(".p());
            self.names().print_function_reference(self.out.cast(), self.module.start_function_index as u32);
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
        }
        // Memories.
        for memory in rt::each(self.module.memories.begin().__i, self.module.memories.end().__i) {
            if memory.imported {
                continue;
            }
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_memory_name(self.out.cast(), memory.index);
            if memory.is_memory64() {
                string_builder::shl(self.out.cast(), c" = builder.addMemory64(".p());
            } else {
                string_builder::shl(self.out.cast(), c" = builder.addMemory(".p());
            }
            shl_u32(self.out.cast(), memory.initial_pages);
            if memory.has_maximum_pages {
                shl_usize(string_builder::shl(self.out.cast(), c", ".p()), memory.maximum_pages);
            } else {
                string_builder::shl(self.out.cast(), c", undefined".p());
            }
            if *memory.is_shared.to_ref() {
                string_builder::shl(self.out.cast(), c", true".p());
            }
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
        }
        // Data segments.
        let mut i: u32 = 0;
        while (i as usize) < self.module.data_segments.size() {
            let segment = self.module.data_segments.index(i as usize);
            let data = self
                .wire_bytes
                .module_bytes()
                .sub_vector(segment.source.offset() as usize, segment.source.end_offset() as usize);
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_data_segment_name(self.out.cast(), i);
            if segment.active {
                string_builder::shl(
                    shl_u32(
                        string_builder::shl(self.out.cast(), c" = builder.addActiveDataSegment(".p()),
                        segment.memory_index,
                    ),
                    c", ".p(),
                );
                self.decode_and_append_init_expr(segment.dest_addr, WASM_I32.to_value_type());
                string_builder::shl(self.out.cast(), c", ".p());
            } else {
                string_builder::shl(self.out.cast(), c" = builder.addPassiveDataSegment(".p());
            }
            string_builder::shl(self.out.cast(), c"[".p());
            let num_bytes = data.size() as u32;
            if num_bytes > 0 {
                shl_u32(self.out.cast(), *data.index(0) as u32);
            }
            for j in 1..num_bytes {
                shl_u32(string_builder::shl(self.out.cast(), c", ".p()), *data.index(j as usize) as u32);
            }
            string_builder::shl(self.out.cast(), c"]".p());
            if *segment.shared.to_ref() {
                string_builder::shl(self.out.cast(), c", true".p());
            }
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
            i = i.wrapping_add(1);
        }
        // Stringref literals.
        let mut i: u32 = 0;
        while (i as usize) < self.module.stringref_literals.size() {
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_string_literal_name(self.out.cast(), i);
            string_builder::shl(self.out.cast(), c" = builder.addLiteralStringRef(\"".p());
            let lit = *self.module.stringref_literals.index(i as usize);
            print_string_as_json(self.out.cast(), self.wire_bytes.start(), lit.source);
            string_builder::shl(self.out.cast(), c"\");".p());
            self.out.next_line(0);
            i = i.wrapping_add(1);
        }
        // Globals.
        let mut i = self.module.num_imported_globals;
        while (i as usize) < self.module.globals.size() {
            let global = self.module.globals.index(i as usize);
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_global_name(self.out.cast(), i);
            string_builder::shl(self.out.cast(), c" = builder.addGlobal(".p());
            self.names().print_value_type(self.out.cast(), global.type_, OutputContext::EmitObjects);
            string_builder::shl(
                string_builder::shl(
                    string_builder::shl(self.out.cast(), c", ".p()),
                    if global.mutability { c"true".p() } else { c"false".p() },
                ),
                c", ".p(),
            );
            string_builder::shl(
                string_builder::shl(self.out.cast(), if *global.shared.to_ref() { c"true".p() } else { c"false".p() }),
                c", ".p(),
            );
            self.decode_and_append_init_expr(global.init, global.type_);
            if !MAINTAIN_EXPORT_ORDER && global.exported {
                string_builder::shl(self.out.cast(), c").exportAs('".p());
                self.print_export_name(EXTERNAL_GLOBAL, i);
                string_builder::shl(self.out.cast(), c"'".p());
            }
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
            i = i.wrapping_add(1);
        }
        // Tables.
        let mut i = self.module.num_imported_tables;
        while (i as usize) < self.module.tables.size() {
            let table = self.module.tables.index(i as usize);
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_table_name(self.out.cast(), i);
            if table.is_table64() {
                string_builder::shl(self.out.cast(), c" = builder.addTable64(".p());
            } else {
                string_builder::shl(self.out.cast(), c" = builder.addTable(".p());
            }
            self.names().print_value_type(self.out.cast(), table.type_, OutputContext::EmitObjects);
            string_builder::shl(
                shl_u32(string_builder::shl(self.out.cast(), c", ".p()), table.initial_size),
                c", ".p(),
            );
            if table.has_maximum_size {
                shl_usize(self.out.cast(), table.maximum_size);
            } else {
                string_builder::shl(self.out.cast(), c"undefined".p());
            }
            if table.initial_value.is_set() {
                string_builder::shl(self.out.cast(), c", ".p());
                self.decode_and_append_init_expr(table.initial_value, table.type_);
            } else if *table.shared.to_ref() {
                string_builder::shl(self.out.cast(), c", undefined".p());
            }
            if *table.shared.to_ref() {
                string_builder::shl(self.out.cast(), c", true".p());
            }
            if !MAINTAIN_EXPORT_ORDER && table.exported {
                string_builder::shl(self.out.cast(), c").exportAs('".p());
                self.print_export_name(EXTERNAL_TABLE, i);
                string_builder::shl(self.out.cast(), c"'".p());
            }
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
            i = i.wrapping_add(1);
        }
        // Element segments.
        let mut i: u32 = 0;
        while (i as usize) < self.module.elem_segments.size() {
            {
                let segment = self.module.elem_segments.index(i as usize);
                string_builder::shl(self.out.cast(), c"let ".p());
                self.names().print_element_segment_name(self.out.cast(), i);
                if matches!(segment.status, WasmElemSegmentStatus::StatusActive) {
                    string_builder::shl(self.out.cast(), c" = builder.addActiveElementSegment(".p());
                    self.names().print_table_reference(self.out.cast(), segment.table_index);
                    string_builder::shl(self.out.cast(), c", ".p());
                    self.decode_and_append_init_expr(segment.offset, WASM_I32.to_value_type());
                    string_builder::shl(self.out.cast(), c", ".p());
                } else if matches!(segment.status, WasmElemSegmentStatus::StatusPassive) {
                    string_builder::shl(self.out.cast(), c" = builder.addPassiveElementSegment(".p());
                } else {
                    rt::dcheck!(matches!(segment.status, WasmElemSegmentStatus::StatusDeclarative));
                    string_builder::shl(self.out.cast(), c" = builder.addDeclarativeElementSegment(".p());
                }
                string_builder::shl(self.out.cast(), c"[".p());
                let mut unused_detected_features = WasmDetectedFeatures::new();
                rt::object!(
                    decoder = ModuleDecoderImpl::construct(
                        WasmEnabledFeatures::all(),
                        self.wire_bytes.module_bytes(),
                        unused_detected_features.p(),
                        *NO_TRACE.p()
                    )
                );
                // This implementation detail is load-bearing: if we simply let the
                // {decoder} start at this offset, it could produce WireBytesRefs that
                // start at offset 0, which violates DCHECK-guarded assumptions.
                decoder.consume_bytes(segment.elements_wire_bytes_offset, c"skip".p());
                let mut j: u32 = 0;
                while j < segment.element_count {
                    if j > 0 {
                        string_builder::shl(self.out.cast(), c", ".p());
                    }
                    let expr = decoder.consume_element_segment_entry(self.module, segment);
                    if matches!(segment.element_type, ElementType::ExpressionElements) {
                        self.decode_and_append_init_expr(expr, segment.type_);
                    } else {
                        self.names().print_function_reference(self.out.cast(), expr.index());
                    }
                    j += 1;
                }
                string_builder::shl(self.out.cast(), c"]".p());
                if matches!(segment.element_type, ElementType::ExpressionElements) {
                    string_builder::shl(self.out.cast(), c", ".p());
                    self.names().print_value_type(self.out.cast(), segment.type_, OutputContext::EmitObjects);
                }
                if *segment.shared.to_ref() {
                    string_builder::shl(self.out.cast(), c", true".p());
                }
                string_builder::shl(self.out.cast(), c");".p());
                self.out.next_line(0);
            }
            i = i.wrapping_add(1);
        }
        // Tags.
        let mut i = self.module.num_imported_tags;
        while (i as usize) < self.module.tags.size() {
            let tag = self.module.tags.index(i as usize);
            string_builder::shl(self.out.cast(), c"let ".p());
            self.names().print_tag_name(self.out.cast(), i);
            string_builder::shl(self.out.cast(), c" = builder.addTag(".p());
            // The signature was already emitted as one of the types.
            // TODO(jkummerow): For conciseness, consider pre-scanning signatures
            // that are only used by tags, and using {print_make_signature(
            // tag.to_function_sig())} here.
            self.names().print_sig_type(self.out.cast(), tag.sig_index, OutputContext::EmitObjects);
            string_builder::shl(self.out.cast(), c");".p());
            self.out.next_line(0);
            i = i.wrapping_add(1);
        }
        // Functions.
        for func in rt::each(self.module.functions.begin().__i, self.module.functions.end().__i) {
            if func.imported {
                continue;
            }
            let index = func.func_index;
            // Header and signature.
            self.out.next_line(0);
            string_builder::shl(self.out.cast(), c"// func ".p());
            self.names_provider.print_function_name(
                self.out.cast(),
                index,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            self.names().print_signature_comment(self.out.cast(), func.sig);
            self.out.next_line(0);
            self.names().print_function_variable_name(self.out.cast(), index);
            let func_code = self.wire_bytes.get_function_bytes(func);
            // Locals and body.
            let mut detected = WasmDetectedFeatures::new();
            rt::object!(
                d = MjsunitFunctionDis::construct(
                    self.zone.p(),
                    self.module,
                    index,
                    detected.p(),
                    func.sig,
                    func_code.begin(),
                    func_code.end(),
                    func.code.offset(),
                    self.mjsunit_names.p(),
                    Indentation::new(2, 2)
                )
            );
            d.write_mjsunit(self.out);
            if d.failed() {
                self.m().has_error = true;
            }
        }
        self.out.next_line(0);
        // Exports.
        let mut added_any_export = false;
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            match ex.kind {
                EXTERNAL_FUNCTION => {
                    if !export_functions_late && !self.module.functions.index(ex.index as usize).imported {
                        // Handled above.
                        continue;
                    }
                    string_builder::shl(self.out.cast(), c"builder.addExport('".p());
                    self.print_name(ex.name);
                    string_builder::shl(self.out.cast(), c"', ".p());
                    self.names().print_function_reference(self.out.cast(), ex.index);
                    string_builder::shl(self.out.cast(), c");".p());
                }
                EXTERNAL_MEMORY => {
                    string_builder::shl(self.out.cast(), c"builder.exportMemoryAs('".p());
                    self.print_name(ex.name);
                    string_builder::shl(self.out.cast(), c"', ".p());
                    self.names().print_memory_name(self.out.cast(), ex.index);
                    string_builder::shl(self.out.cast(), c");".p());
                }
                EXTERNAL_GLOBAL => {
                    if !MAINTAIN_EXPORT_ORDER && ex.index >= self.module.num_imported_globals {
                        continue;
                    }
                    string_builder::shl(self.out.cast(), c"builder.addExportOfKind('".p());
                    self.print_name(ex.name);
                    string_builder::shl(self.out.cast(), c"', kExternalGlobal, ".p());
                    self.names().print_global_reference(self.out.cast(), ex.index);
                    string_builder::shl(self.out.cast(), c");".p());
                }
                EXTERNAL_TABLE => {
                    if !MAINTAIN_EXPORT_ORDER && ex.index >= self.module.num_imported_tables {
                        continue;
                    }
                    string_builder::shl(self.out.cast(), c"builder.addExportOfKind('".p());
                    self.print_name(ex.name);
                    string_builder::shl(self.out.cast(), c"', kExternalTable, ".p());
                    self.names().print_table_reference(self.out.cast(), ex.index);
                    string_builder::shl(self.out.cast(), c");".p());
                }
                EXTERNAL_TAG => {
                    string_builder::shl(self.out.cast(), c"builder.addExportOfKind('".p());
                    self.print_name(ex.name);
                    string_builder::shl(self.out.cast(), c"', kExternalTag, ".p());
                    self.names().print_tag_name(self.out.cast(), ex.index);
                    string_builder::shl(self.out.cast(), c");".p());
                }
                EXTERNAL_EXACT_FUNCTION => {
                    // We could support this if we needed to, using {addExportOfKind()}.
                    string_builder::shl(self.out.cast(), c"ERROR: 'exact function' is illegal as an export kind".p());
                    unreachable!();
                }
                _ => {}
            }
            self.out.next_line(0);
            added_any_export = true;
        }
        // Instantiate and invoke.
        if added_any_export {
            self.out.next_line(0);
        }
        string_builder::shl(
            self.out.cast(),
            c"let kBuiltins = { builtins: ['js-string', 'text-decoder', 'text-encoder'] };\n".p(),
        );
        let compiles = !self.has_error;
        if compiles {
            string_builder::shl(self.out.cast(), c"const instance = builder.instantiate({}, kBuiltins);\n".p());
            if emit_call_main {
                string_builder::shl(self.out.cast(), c"try {\n  print(instance.exports.main(1, 2, 3));\n} catch (e) {\n  print('caught exception', e);\n}".p());
            }
            self.out.next_line(0);
        } else {
            string_builder::shl(
                self.out.cast(),
                c"assertThrows(() => builder.instantiate({}, kBuiltins), WebAssembly.CompileError);".p(),
            );
            self.out.next_line(0);
        }
    }
}

// Types.
// TODO(14616): Support shared types.

/// Support self-referential and mutually-recursive types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeededAt {
    pub needed_at: vector<u32, allocator<u32>>,
}

impl NeededAt {
    #[inline]
    pub unsafe fn destroy(&self) { self.needed_at.destroy(); }

    #[inline]
    pub unsafe fn new(num_types: usize) -> Self {
        Self { needed_at: vector::with_n_and_value_2(num_types, MAX_UINT32_STATIC.p()) }
    }

    #[inline]
    pub unsafe fn record(&self, needed: ModuleTypeIndex, here: u32) {
        if needed.index < here {
            return;
        }
        if *self.needed_at.index_mut(needed.index as usize) < here {
            return;
        }
        *self.needed_at.index_mut(needed.index as usize).m() = here;
    }

    #[inline]
    pub unsafe fn record_value_type(&self, vt: ValueType, here: u32) {
        if !vt.has_index() {
            return;
        }
        self.record(vt.ref_index(), here);
    }

    #[inline]
    pub unsafe fn index(&self, index: u32) -> u32 { *self.needed_at.index_mut(index as usize) }
}

impl rt::Destroy for NeededAt {
    #[inline(always)]
    unsafe fn destroy(this: *mut NeededAt) { NeededAt::destroy(&*this) }
}

/// Declare functions (without bodies).
///
/// TODO(jkummerow): We need function variables to be defined in case they
/// are used by init expressions, element segments, or in function bodies.
/// For now, we just declare all functions up front. We could do this
/// selectively (in the interest of conciseness), if we performed a pre-scan
/// of the module to find functions that are referenced by index anywhere.
///
/// For testing, we ensure that the order of exports remains the same.
/// So when there are non-function imports, we don't annotate functions
/// as exported right away, but postpone that until the exports section.
/// This behavior is not required for correctness, it just helps with
/// differential testing (roundtripping a module through `wami --mjsunit`
/// and `d8 --dump-wasm-module`).
pub const MAINTAIN_EXPORT_ORDER: bool = true;

impl MjsunitModuleDis {
    #[inline]
    pub unsafe fn v(&self, ref_: WireBytesRef) -> Vector<i8> {
        Vector::with_data(self.wire_bytes.start().cast::<i8>().offset(ref_.offset() as isize), ref_.length() as usize)
    }

    #[inline]
    pub unsafe fn print_name(&self, ref_: WireBytesRef) {
        self.out.write(self.wire_bytes.start().offset(ref_.offset() as isize), ref_.length() as usize);
    }

    #[inline]
    pub unsafe fn print_export_name(&self, kind: ImportExportKindCode, index: u32) {
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            if ex.kind != kind || ex.index != index {
                continue;
            }
            self.print_name(ex.name);
        }
    }

    #[inline]
    pub unsafe fn decode_and_append_init_expr(&self, init: ConstantExpression, expected: ValueType) {
        match init.kind() {
            ConstantExpressionKind::Empty => {
                unreachable!();
            }
            ConstantExpressionKind::I32Const => {
                string_builder::shl(
                    shl_i32(string_builder::shl(self.out.cast(), c"wasmI32Const(".p()), init.i32_value()),
                    c")".p(),
                );
            }
            ConstantExpressionKind::RefNull => {
                string_builder::shl(self.out.cast(), c"[kExprRefNull, ".p());
                self.names().print_heap_type(self.out.cast(), init.type_(), OutputContext::EmitWireBytes);
                string_builder::shl(self.out.cast(), c"]".p());
            }
            ConstantExpressionKind::RefFunc => {
                string_builder::shl(self.out.cast(), c"[kExprRefFunc, ".p());
                self.names().print_function_reference_leb(self.out.cast(), init.index());
                string_builder::shl(self.out.cast(), c"]".p());
            }
            ConstantExpressionKind::WireBytesRef => {
                let ref_ = init.wire_bytes_ref();
                let start = self.wire_bytes.start().offset(ref_.offset() as isize);
                let end = start.offset(ref_.length() as isize);
                rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut sig = FixedSizeSignature0::<ValueType>::returns(expected));
                let mut detected = WasmDetectedFeatures::new();
                rt::object!(
                    d = MjsunitFunctionDis::construct(
                        self.zone.p(),
                        self.module,
                        0,
                        detected.p(),
                        sig.p().cast(),
                        start,
                        end,
                        ref_.offset(),
                        self.mjsunit_names.p(),
                        Indentation::new(0, 0)
                    )
                );
                d.decode_global_initializer(self.out.cast());
                if d.failed() {
                    self.m().has_error = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<MjsunitNamesProvider> { self.mjsunit_names.p() }
}

impl rt::Destroy for MjsunitModuleDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut MjsunitModuleDis) { MjsunitModuleDis::destroy(&*this) }
}
