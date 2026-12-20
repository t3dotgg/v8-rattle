// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/wasm/mjsunit-module-disassembler-impl.h

use crate::imports::{localtime_r, time, tzset};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{ConstVector, array_vector};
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
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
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
use crate::src::wasm::wasm_module::{
    ElementType, LazilyGeneratedNames, ModuleWireBytes, TypeDefinition, WasmDataSegment, WasmElemSegment,
    WasmElemSegmentStatus, WasmExport, WasmFunction, WasmGlobal, WasmImport, WasmMemory, WasmModule,
    WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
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

// Provides an implementation of a module disassembler that can produce
// test cases in "mjsunit format", i.e. using the WasmModuleBuilder from
// test/mjsunit/wasm/wasm-module-builder.js to define the module.
//
// The one relevant public method is MjsunitModuleDis::print_module().

pub static HEX_CHARS: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

#[inline]
pub unsafe fn shl(sb: *mut StringBuilder, chars: ConstVector<i8>) -> *mut StringBuilder {
    StringBuilder::write_2(sb, chars.cbegin(), chars.size());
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
    pub out: *mut StringBuilder,
    pub index: u32,
}

impl MaybeLebScope {
    #[inline]
    pub unsafe fn new(out: *mut StringBuilder, index: u32) -> Self {
        let this = Self { out, index };
        if index > 0x7F {
            string_builder::shl(out, c"...wasmUnsignedLeb(".as_ptr());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).index > 0x7F {
            shl_i8((*this).out, b')' as i8);
        }
    }
}

impl rt::Destroy for MaybeLebScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeLebScope) { MaybeLebScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitNamesProvider {
    pub module: *const WasmModule,
    pub wire_bytes: ModuleWireBytes,
    pub function_variable_names: vector<WireBytesRef, allocator<WireBytesRef>>,
}

impl MjsunitNamesProvider {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<WireBytesRef, allocator<WireBytesRef>>::destroy(&raw mut (*this).function_variable_names);
    }
}

pub static LOCAL_PREFIX: rt::Const<*const i8> = rt::Const::new(c"$var".as_ptr());

impl MjsunitNamesProvider {
    #[inline]
    pub unsafe fn construct(this: *mut Self, module: *const WasmModule, wire_bytes: ModuleWireBytes) {
        (*this).module = module;
        (*this).wire_bytes = wire_bytes;
        (*this).function_variable_names = vector::<WireBytesRef, allocator<WireBytesRef>>::new();
        vector::<WireBytesRef, allocator<WireBytesRef>>::resize(
            &raw mut (*this).function_variable_names,
            vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*module).functions),
        );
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
        while (i as usize) < vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*module).functions) {
            let name = LazilyGeneratedNames::lookup_function_name(
                &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
                wire_bytes,
                i,
            );
            if Self::is_suitable_function_variable_name(this, name) {
                *vector::<WireBytesRef, allocator<WireBytesRef>>::index_mut(
                    &raw mut (*this).function_variable_names,
                    i as usize,
                ) = name;
            }
            i = i.wrapping_add(1);
        }
        for imp in rt::each(
            vector::<WasmImport, allocator<WasmImport>>::begin(&raw const (*(*this).module).import_table).__i,
            vector::<WasmImport, allocator<WasmImport>>::end(&raw const (*(*this).module).import_table).__i,
        ) {
            if (*imp).kind != EXTERNAL_FUNCTION && (*imp).kind != EXTERNAL_EXACT_FUNCTION {
                continue;
            }
            if (*vector::<WireBytesRef, allocator<WireBytesRef>>::index_mut(
                &raw mut (*this).function_variable_names,
                (*imp).index as usize,
            ))
            .is_set()
            {
                continue;
            }
            if Self::is_suitable_function_variable_name(this, (*imp).field_name) {
                *vector::<WireBytesRef, allocator<WireBytesRef>>::index_mut(
                    &raw mut (*this).function_variable_names,
                    (*imp).index as usize,
                ) = (*imp).field_name;
            }
        }
        for ex in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            if (*ex).kind != EXTERNAL_FUNCTION {
                continue;
            }
            if (*vector::<WireBytesRef, allocator<WireBytesRef>>::index_mut(
                &raw mut (*this).function_variable_names,
                (*ex).index as usize,
            ))
            .is_set()
            {
                continue;
            }
            if Self::is_suitable_function_variable_name(this, (*ex).name) {
                *vector::<WireBytesRef, allocator<WireBytesRef>>::index_mut(
                    &raw mut (*this).function_variable_names,
                    (*ex).index as usize,
                ) = (*ex).name;
            }
        }
    }

    #[inline]
    pub unsafe fn has_function_name(this: *mut Self, function_index: u32) -> bool {
        let ref_ = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
            (*this).wire_bytes,
            function_index,
        );
        ref_.is_set()
    }

    #[inline]
    pub unsafe fn function_name_equals(this: *mut Self, function_index: u32, ref_: WireBytesRef) -> bool {
        let name_ref = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
            (*this).wire_bytes,
            function_index,
        );
        if name_ref.length() != ref_.length() {
            return false;
        }
        if name_ref.offset() == ref_.offset() {
            return true;
        }
        let name = ModuleWireBytes::get_name_or_null(&raw const (*this).wire_bytes, name_ref);
        let question = ModuleWireBytes::get_name_or_null(&raw const (*this).wire_bytes, ref_);
        rt::memcmp(name.begin() as *const rt::c_void, question.begin() as *const rt::c_void, name.size()) == 0
    }

    #[inline]
    pub unsafe fn print_type_variable_name(this: *mut Self, out: *mut StringBuilder, index: ModuleTypeIndex) {
        // The name creation scheme must be in sync with {print_struct_type} etc.
        // below!
        if WasmModule::has_struct((*this).module, index) {
            shl_module_type_index(string_builder::shl(out, c"$struct".as_ptr()), index);
        } else if WasmModule::has_array((*this).module, index) {
            shl_module_type_index(string_builder::shl(out, c"$array".as_ptr()), index);
        } else {
            // This function is meant for dumping the type section, so we can assume
            // validity.
            shl_module_type_index(string_builder::shl(out, c"$sig".as_ptr()), index);
        }
    }

    #[inline]
    pub unsafe fn print_struct_type(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        Self::print_maybe_leb(this, out, c"$struct".as_ptr(), index, mode);
    }

    #[inline]
    pub unsafe fn print_array_type(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        Self::print_maybe_leb(this, out, c"$array".as_ptr(), index, mode);
    }

    #[inline]
    pub unsafe fn print_sig_type(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        Self::print_maybe_leb(this, out, c"$sig".as_ptr(), index, mode);
    }

    #[inline]
    pub unsafe fn print_type_index(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        if WasmModule::has_struct((*this).module, index) {
            Self::print_struct_type(this, out, index, mode);
        } else if WasmModule::has_array((*this).module, index) {
            Self::print_array_type(this, out, index, mode);
        } else if WasmModule::has_signature((*this).module, index) {
            Self::print_sig_type(this, out, index, mode);
        } else {
            // Support building invalid modules for testing.
            Self::print_maybe_leb(this, out, c"/* invalid type */ ".as_ptr(), index, mode);
        }
    }

    /// For the name section.
    #[inline]
    pub unsafe fn print_function_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let ref_ = LazilyGeneratedNames::lookup_function_name(
            &raw mut (*((*this).module as *mut WasmModule)).lazily_generated_names,
            (*this).wire_bytes,
            index,
        );
        StringBuilder::write(out, (*this).wire_bytes.start().offset(ref_.offset() as isize), ref_.length() as usize);
    }

    /// For the JS variable referring to the function.
    #[inline]
    pub unsafe fn print_function_variable_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        if index as usize
            >= vector::<WireBytesRef, allocator<WireBytesRef>>::size(&raw const (*this).function_variable_names)
        {
            // Invalid module.
            shl_u32(string_builder::shl(out, c"$invalid".as_ptr()), index);
            return;
        }
        let name = ModuleWireBytes::get_name_or_null(
            &raw const (*this).wire_bytes,
            *vector::<WireBytesRef, allocator<WireBytesRef>>::index_mut(
                &raw mut (*this).function_variable_names,
                index as usize,
            ),
        );
        if name.size() > 0 {
            shl(out, name);
        } else {
            shl_u32(string_builder::shl(out, c"$func".as_ptr()), index);
        }
    }

    /// Prints "$func" or "$func.index" depending on whether $func is imported
    /// or defined by `builder.addFunction`.
    #[inline]
    pub unsafe fn print_function_reference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        Self::print_function_variable_name(this, out, index);
        if (index as usize)
            < vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*(*this).module).functions)
            && !(*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*(*this).module).functions,
                index as usize,
            ))
            .imported
        {
            string_builder::shl(out, c".index".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn print_function_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_function_reference(this, out, index);
    }

    /// We only use this for comments, so it doesn't need to bother with LEBs.
    #[inline]
    pub unsafe fn print_local_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, *LOCAL_PREFIX.p()), index);
    }

    #[inline]
    pub unsafe fn print_global_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$global".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_global_reference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        Self::print_global_name(this, out, index);
        if (index as usize) < vector::<WasmGlobal, allocator<WasmGlobal>>::size(&raw const (*(*this).module).globals)
            && !(*vector::<WasmGlobal, allocator<WasmGlobal>>::index(
                &raw const (*(*this).module).globals,
                index as usize,
            ))
            .imported
        {
            string_builder::shl(out, c".index".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn print_global_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_global_reference(this, out, index);
    }

    #[inline]
    pub unsafe fn print_table_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$table".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_table_reference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        Self::print_table_name(this, out, index);
        if (index as usize) < vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables)
            && !(*vector::<WasmTable, allocator<WasmTable>>::index(&raw const (*(*this).module).tables, index as usize))
                .imported
        {
            string_builder::shl(out, c".index".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn print_table_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_table_reference(this, out, index);
    }

    #[inline]
    pub unsafe fn print_memory_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$mem".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_memory_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_memory_name(this, out, index);
    }

    #[inline]
    pub unsafe fn print_tag_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$tag".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_tag_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_tag_name(this, out, index);
    }

    #[inline]
    pub unsafe fn print_data_segment_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$data".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_data_segment_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_data_segment_name(this, out, index);
    }

    #[inline]
    pub unsafe fn print_element_segment_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$segment".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_element_segment_reference_leb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_element_segment_name(this, out, index);
    }

    #[inline]
    pub unsafe fn print_string_literal_name(this: *mut Self, out: *mut StringBuilder, index: u32) {
        shl_u32(string_builder::shl(out, c"$string".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn print_string_literal_reference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::print_string_literal_name(this, out, index);
    }

    /// Note: due to module builder peculiarities, this doesn't exactly match
    /// the way the spec slices concepts. For {mode == EmitObjects}, callers
    /// must take care of exactness and sharedness! Currently there is only one
    /// such caller: {print_value_type}.
    #[inline]
    pub unsafe fn print_heap_type(this: *mut Self, out: *mut StringBuilder, type_: HeapType, mode: OutputContext) {
        if type_.base.is_exact() && matches!(mode, OutputContext::EmitWireBytes) {
            string_builder::shl(out, c"kWasmExact, ".as_ptr());
        }
        if type_.base.has_index() {
            Self::print_type_index(this, out, type_.ref_index(), mode);
            return;
        }
        if *SharedFlag::to_bool(&type_.base.is_shared()) && matches!(mode, OutputContext::EmitWireBytes) {
            string_builder::shl(out, c"kWasmSharedTypeForm, ".as_ptr());
        }
        match type_.base.generic_kind() {
            generic_kind::ANY => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kAnyRefCode\0")
                    } else {
                        rt::literal(b"kWasmAnyRef\0")
                    } as *const i8,
                );
            }
            generic_kind::ARRAY => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kArrayRefCode\0")
                    } else {
                        rt::literal(b"kWasmArrayRef\0")
                    } as *const i8,
                );
            }
            generic_kind::CONT => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kContRefCode\0")
                    } else {
                        rt::literal(b"kWasmContRef\0")
                    } as *const i8,
                );
            }
            generic_kind::EQ => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kEqRefCode\0")
                    } else {
                        rt::literal(b"kWasmEqRef\0")
                    } as *const i8,
                );
            }
            generic_kind::EXN => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kExnRefCode\0")
                    } else {
                        rt::literal(b"kWasmExnRef\0")
                    } as *const i8,
                );
            }
            generic_kind::EXTERN => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kExternRefCode\0")
                    } else {
                        rt::literal(b"kWasmExternRef\0")
                    } as *const i8,
                );
            }
            generic_kind::FUNC => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kFuncRefCode\0")
                    } else {
                        rt::literal(b"kWasmFuncRef\0")
                    } as *const i8,
                );
            }
            generic_kind::I31 => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kI31RefCode\0")
                    } else {
                        rt::literal(b"kWasmI31Ref\0")
                    } as *const i8,
                );
            }
            generic_kind::NO_CONT => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kNullContRefCode\0")
                    } else {
                        rt::literal(b"kWasmNullContRef\0")
                    } as *const i8,
                );
            }
            generic_kind::NO_EXN => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kNullExnRefCode\0")
                    } else {
                        rt::literal(b"kWasmNullExnRef\0")
                    } as *const i8,
                );
            }
            generic_kind::NO_EXTERN => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kNullExternRefCode\0")
                    } else {
                        rt::literal(b"kWasmNullExternRef\0")
                    } as *const i8,
                );
            }
            generic_kind::NO_FUNC => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kNullFuncRefCode\0")
                    } else {
                        rt::literal(b"kWasmNullFuncRef\0")
                    } as *const i8,
                );
            }
            generic_kind::NO_WAITQUEUE => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kNullWaitqueueRefCode\0")
                    } else {
                        rt::literal(b"kWasmNullWaitqueueRef\0")
                    } as *const i8,
                );
            }
            generic_kind::NONE => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kNullRefCode\0")
                    } else {
                        rt::literal(b"kWasmNullRef\0")
                    } as *const i8,
                );
            }
            generic_kind::STRING => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kStringRefCode\0")
                    } else {
                        rt::literal(b"kWasmStringRef\0")
                    } as *const i8,
                );
            }
            generic_kind::STRUCT => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kStructRefCode\0")
                    } else {
                        rt::literal(b"kWasmStructRef\0")
                    } as *const i8,
                );
            }
            generic_kind::WAITQUEUE => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kWaitqueueRefCode\0")
                    } else {
                        rt::literal(b"kWasmWaitqueueRef\0")
                    } as *const i8,
                );
            }
            generic_kind::STRING_VIEW_WTF16 => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kStringViewWtf16Code\0")
                    } else {
                        rt::literal(b"kWasmStringViewWtf16\0")
                    } as *const i8,
                );
            }
            generic_kind::STRING_VIEW_WTF8 => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kStringViewWtf8Code\0")
                    } else {
                        rt::literal(b"kWasmStringViewWtf8\0")
                    } as *const i8,
                );
            }
            generic_kind::STRING_VIEW_ITER => {
                string_builder::shl(
                    out,
                    if matches!(mode, OutputContext::EmitWireBytes) {
                        rt::literal(b"kStringViewIterCode\0")
                    } else {
                        rt::literal(b"kWasmStringViewIter\0")
                    } as *const i8,
                );
            }
            generic_kind::BOTTOM | generic_kind::TOP | generic_kind::VOID | generic_kind::EXTERN_STRING => {
                unreachable!();
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn can_use_shorthand(this: *mut Self, type_: ValueType) -> bool {
        if type_.base.has_index() {
            return false;
        }
        if *SharedFlag::to_bool(&type_.base.is_shared()) {
            return false;
        }
        if type_.base.is_exact() {
            return false;
        }
        match type_.base.generic_kind() {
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
            | generic_kind::WAITQUEUE => return type_.base.is_nullable(),
            generic_kind::STRING_VIEW_WTF16 | generic_kind::STRING_VIEW_WTF8 | generic_kind::STRING_VIEW_ITER => {
                return !type_.base.is_nullable();
            }
            generic_kind::VOID | generic_kind::TOP | generic_kind::BOTTOM | generic_kind::EXTERN_STRING => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn print_value_type(this: *mut Self, out: *mut StringBuilder, type_: ValueType, mode: OutputContext) {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                // clang-format off
                numeric_kind::I8 => {
                    string_builder::shl(out, c"kWasmI8".as_ptr());
                    return;
                }
                numeric_kind::I16 => {
                    string_builder::shl(out, c"kWasmI16".as_ptr());
                    return;
                }
                numeric_kind::I32 => {
                    string_builder::shl(out, c"kWasmI32".as_ptr());
                    return;
                }
                numeric_kind::I64 => {
                    string_builder::shl(out, c"kWasmI64".as_ptr());
                    return;
                }
                numeric_kind::F16 => {
                    string_builder::shl(out, c"kWasmF16".as_ptr());
                    return;
                }
                numeric_kind::F32 => {
                    string_builder::shl(out, c"kWasmF32".as_ptr());
                    return;
                }
                numeric_kind::F64 => {
                    string_builder::shl(out, c"kWasmF64".as_ptr());
                    return;
                }
                numeric_kind::S128 => {
                    string_builder::shl(out, c"kWasmS128".as_ptr());
                    return;
                }
                _ => {}
            }
        }
        if WASM_BOTTOM.base.eq(type_) {
            string_builder::shl(out, c"/*<bot>*/".as_ptr());
            return;
        }
        if Self::can_use_shorthand(this, type_) {
            Self::print_heap_type(this, out, type_.heap_type(), mode);
            return;
        }
        if type_.base.is_nullable() {
            if matches!(mode, OutputContext::EmitObjects) {
                string_builder::shl(out, c"wasmRefNullType(".as_ptr());
            } else {
                string_builder::shl(out, c"kWasmRefNull, ".as_ptr());
            }
        } else if matches!(mode, OutputContext::EmitObjects) {
            string_builder::shl(out, c"wasmRefType(".as_ptr());
        } else {
            string_builder::shl(out, c"kWasmRef, ".as_ptr());
        }
        Self::print_heap_type(this, out, type_.heap_type(), mode);
        if matches!(mode, OutputContext::EmitObjects) {
            string_builder::shl(out, c")".as_ptr());
            if type_.base.is_exact() {
                string_builder::shl(out, c".exact()".as_ptr());
            }
            if *SharedFlag::to_bool(&type_.base.is_shared()) {
                string_builder::shl(out, c".shared()".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn print_make_signature(this: *mut Self, out: *mut StringBuilder, sig: *const FunctionSig) {
        if FunctionSig::eq(sig, SIG_D_D.p()) {
            string_builder::shl(out, c"kSig_d_d".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_D_DD.p()) {
            string_builder::shl(out, c"kSig_d_dd".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_I_I.p()) {
            string_builder::shl(out, c"kSig_i_i".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_I_II.p()) {
            string_builder::shl(out, c"kSig_i_ii".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_I_III.p()) {
            string_builder::shl(out, c"kSig_i_iii".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_I_V.p()) {
            string_builder::shl(out, c"kSig_i_v".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_L_L.p()) {
            string_builder::shl(out, c"kSig_l_l".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_L_LL.p()) {
            string_builder::shl(out, c"kSig_l_ll".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_V_I.p()) {
            string_builder::shl(out, c"kSig_v_i".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_V_II.p()) {
            string_builder::shl(out, c"kSig_v_ii".as_ptr());
            return;
        }
        if FunctionSig::eq(sig, SIG_V_V.p()) {
            string_builder::shl(out, c"kSig_v_v".as_ptr());
            return;
        }
        // No hit among predefined signatures we checked for; define our own.
        string_builder::shl(out, c"makeSig([".as_ptr());
        let mut i: usize = 0;
        while i < FunctionSig::parameter_count(sig) {
            if i > 0 {
                string_builder::shl(out, c", ".as_ptr());
            }
            Self::print_value_type(this, out, FunctionSig::get_param(sig, i), OutputContext::EmitObjects);
            i += 1;
        }
        string_builder::shl(out, c"], [".as_ptr());
        let mut i: usize = 0;
        while i < FunctionSig::return_count(sig) {
            if i > 0 {
                string_builder::shl(out, c", ".as_ptr());
            }
            Self::print_value_type(this, out, FunctionSig::get_return(sig, i), OutputContext::EmitObjects);
            i += 1;
        }
        string_builder::shl(out, c"])".as_ptr());
    }

    #[inline]
    pub unsafe fn print_signature_comment(this: *mut Self, out: *mut StringBuilder, sig: *const FunctionSig) {
        string_builder::shl(out, c": [".as_ptr());
        let mut i: u32 = 0;
        while (i as usize) < FunctionSig::parameter_count(sig) {
            if i > 0 {
                string_builder::shl(out, c", ".as_ptr());
            }
            if FunctionSig::parameter_count(sig) > 3 {
                string_builder::shl(shl_u32(string_builder::shl(out, *LOCAL_PREFIX.p()), i), c":".as_ptr());
            }
            Self::print_value_type(this, out, FunctionSig::get_param(sig, i as usize), OutputContext::EmitObjects);
            i = i.wrapping_add(1);
        }
        string_builder::shl(out, c"] -> [".as_ptr());
        let mut i: u32 = 0;
        while (i as usize) < FunctionSig::return_count(sig) {
            if i > 0 {
                string_builder::shl(out, c", ".as_ptr());
            }
            Self::print_value_type(this, out, FunctionSig::get_return(sig, i as usize), OutputContext::EmitObjects);
            i = i.wrapping_add(1);
        }
        string_builder::shl(out, c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn is_suitable_function_variable_name(this: *mut Self, ref_: WireBytesRef) -> bool {
        if !ref_.is_set() {
            return false;
        }
        if ref_.length() == 0 {
            return false;
        }
        let name = ModuleWireBytes::get_name_or_null(&raw const (*this).wire_bytes, ref_);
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
            if rt::memcmp(name.begin() as *const rt::c_void, c"$segment".as_ptr() as *const rt::c_void, 8usize) == 0 {
                return false;
            }
        }
        if name.size() >= 7 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$global".as_ptr() as *const rt::c_void, 7usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$struct".as_ptr() as *const rt::c_void, 7usize) == 0 {
                return false;
            }
        }
        if name.size() >= 6 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$array".as_ptr() as *const rt::c_void, 6usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$table".as_ptr() as *const rt::c_void, 6usize) == 0 {
                return false;
            }
        }
        if name.size() >= 5 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$data".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$func".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"kExpr".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"kSig_".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"kWasm".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"throw".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
        }
        if name.size() >= 4 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$mem".as_ptr() as *const rt::c_void, 4usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$sig".as_ptr() as *const rt::c_void, 4usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$tag".as_ptr() as *const rt::c_void, 4usize) == 0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn print_maybe_leb(
        this: *mut Self,
        out: *mut StringBuilder,
        prefix: *const i8,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        if index.base.index <= 0x3F || matches!(mode, OutputContext::EmitObjects) {
            shl_module_type_index(string_builder::shl(out, prefix), index);
        } else {
            string_builder::shl(
                shl_module_type_index(
                    string_builder::shl(string_builder::shl(out, c"...wasmSignedLeb(".as_ptr()), prefix),
                    index,
                ),
                c")".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn raw_opcode_name(opcode: WasmOpcode) -> *const i8 {
    match opcode {
        EXPR_UNREACHABLE => return c"kExprUnreachable".as_ptr(),
        EXPR_NOP => return c"kExprNop".as_ptr(),
        EXPR_BLOCK => return c"kExprBlock".as_ptr(),
        EXPR_LOOP => return c"kExprLoop".as_ptr(),
        EXPR_IF => return c"kExprIf".as_ptr(),
        EXPR_ELSE => return c"kExprElse".as_ptr(),
        EXPR_TRY => return c"kExprTry".as_ptr(),
        EXPR_CATCH => return c"kExprCatch".as_ptr(),
        EXPR_THROW => return c"kExprThrow".as_ptr(),
        EXPR_RETHROW => return c"kExprRethrow".as_ptr(),
        EXPR_TRY_TABLE => return c"kExprTryTable".as_ptr(),
        EXPR_THROW_REF => return c"kExprThrowRef".as_ptr(),
        EXPR_END => return c"kExprEnd".as_ptr(),
        EXPR_BR => return c"kExprBr".as_ptr(),
        EXPR_BR_IF => return c"kExprBrIf".as_ptr(),
        EXPR_BR_TABLE => return c"kExprBrTable".as_ptr(),
        EXPR_RETURN => return c"kExprReturn".as_ptr(),
        EXPR_DELEGATE => return c"kExprDelegate".as_ptr(),
        EXPR_CATCH_ALL => return c"kExprCatchAll".as_ptr(),
        EXPR_BR_ON_NULL => return c"kExprBrOnNull".as_ptr(),
        EXPR_BR_ON_NON_NULL => return c"kExprBrOnNonNull".as_ptr(),
        EXPR_NOP_FOR_TESTING_UNSUPPORTED_IN_LIFTOFF => return c"kExprNopForTestingUnsupportedInLiftoff".as_ptr(),
        EXPR_CALL_FUNCTION => return c"kExprCallFunction".as_ptr(),
        EXPR_CALL_INDIRECT => return c"kExprCallIndirect".as_ptr(),
        EXPR_RETURN_CALL => return c"kExprReturnCall".as_ptr(),
        EXPR_RETURN_CALL_INDIRECT => return c"kExprReturnCallIndirect".as_ptr(),
        EXPR_CALL_REF => return c"kExprCallRef".as_ptr(),
        EXPR_RETURN_CALL_REF => return c"kExprReturnCallRef".as_ptr(),
        EXPR_DROP => return c"kExprDrop".as_ptr(),
        EXPR_SELECT => return c"kExprSelect".as_ptr(),
        EXPR_SELECT_WITH_TYPE => return c"kExprSelectWithType".as_ptr(),
        EXPR_LOCAL_GET => return c"kExprLocalGet".as_ptr(),
        EXPR_LOCAL_SET => return c"kExprLocalSet".as_ptr(),
        EXPR_LOCAL_TEE => return c"kExprLocalTee".as_ptr(),
        EXPR_GLOBAL_GET => return c"kExprGlobalGet".as_ptr(),
        EXPR_GLOBAL_SET => return c"kExprGlobalSet".as_ptr(),
        EXPR_TABLE_GET => return c"kExprTableGet".as_ptr(),
        EXPR_TABLE_SET => return c"kExprTableSet".as_ptr(),
        EXPR_I32_CONST => return c"kExprI32Const".as_ptr(),
        EXPR_I64_CONST => return c"kExprI64Const".as_ptr(),
        EXPR_F32_CONST => return c"kExprF32Const".as_ptr(),
        EXPR_F64_CONST => return c"kExprF64Const".as_ptr(),
        EXPR_REF_NULL => return c"kExprRefNull".as_ptr(),
        EXPR_REF_IS_NULL => return c"kExprRefIsNull".as_ptr(),
        EXPR_REF_FUNC => return c"kExprRefFunc".as_ptr(),
        EXPR_REF_AS_NON_NULL => return c"kExprRefAsNonNull".as_ptr(),
        EXPR_REF_EQ => return c"kExprRefEq".as_ptr(),
        EXPR_I32_ADD => return c"kExprI32Add".as_ptr(),
        EXPR_I32_SUB => return c"kExprI32Sub".as_ptr(),
        EXPR_I32_MUL => return c"kExprI32Mul".as_ptr(),
        EXPR_I64_ADD => return c"kExprI64Add".as_ptr(),
        EXPR_I64_SUB => return c"kExprI64Sub".as_ptr(),
        EXPR_I64_MUL => return c"kExprI64Mul".as_ptr(),
        EXPR_I32_EQZ => return c"kExprI32Eqz".as_ptr(),
        EXPR_I32_EQ => return c"kExprI32Eq".as_ptr(),
        EXPR_I32_NE => return c"kExprI32Ne".as_ptr(),
        EXPR_I32_LT_S => return c"kExprI32LtS".as_ptr(),
        EXPR_I32_LT_U => return c"kExprI32LtU".as_ptr(),
        EXPR_I32_GT_S => return c"kExprI32GtS".as_ptr(),
        EXPR_I32_GT_U => return c"kExprI32GtU".as_ptr(),
        EXPR_I32_LE_S => return c"kExprI32LeS".as_ptr(),
        EXPR_I32_LE_U => return c"kExprI32LeU".as_ptr(),
        EXPR_I32_GE_S => return c"kExprI32GeS".as_ptr(),
        EXPR_I32_GE_U => return c"kExprI32GeU".as_ptr(),
        EXPR_I64_EQZ => return c"kExprI64Eqz".as_ptr(),
        EXPR_I64_EQ => return c"kExprI64Eq".as_ptr(),
        EXPR_I64_NE => return c"kExprI64Ne".as_ptr(),
        EXPR_I64_LT_S => return c"kExprI64LtS".as_ptr(),
        EXPR_I64_LT_U => return c"kExprI64LtU".as_ptr(),
        EXPR_I64_GT_S => return c"kExprI64GtS".as_ptr(),
        EXPR_I64_GT_U => return c"kExprI64GtU".as_ptr(),
        EXPR_I64_LE_S => return c"kExprI64LeS".as_ptr(),
        EXPR_I64_LE_U => return c"kExprI64LeU".as_ptr(),
        EXPR_I64_GE_S => return c"kExprI64GeS".as_ptr(),
        EXPR_I64_GE_U => return c"kExprI64GeU".as_ptr(),
        EXPR_F32_EQ => return c"kExprF32Eq".as_ptr(),
        EXPR_F32_NE => return c"kExprF32Ne".as_ptr(),
        EXPR_F32_LT => return c"kExprF32Lt".as_ptr(),
        EXPR_F32_GT => return c"kExprF32Gt".as_ptr(),
        EXPR_F32_LE => return c"kExprF32Le".as_ptr(),
        EXPR_F32_GE => return c"kExprF32Ge".as_ptr(),
        EXPR_F64_EQ => return c"kExprF64Eq".as_ptr(),
        EXPR_F64_NE => return c"kExprF64Ne".as_ptr(),
        EXPR_F64_LT => return c"kExprF64Lt".as_ptr(),
        EXPR_F64_GT => return c"kExprF64Gt".as_ptr(),
        EXPR_F64_LE => return c"kExprF64Le".as_ptr(),
        EXPR_F64_GE => return c"kExprF64Ge".as_ptr(),
        EXPR_I32_CLZ => return c"kExprI32Clz".as_ptr(),
        EXPR_I32_CTZ => return c"kExprI32Ctz".as_ptr(),
        EXPR_I32_POPCNT => return c"kExprI32Popcnt".as_ptr(),
        EXPR_I32_DIV_S => return c"kExprI32DivS".as_ptr(),
        EXPR_I32_DIV_U => return c"kExprI32DivU".as_ptr(),
        EXPR_I32_REM_S => return c"kExprI32RemS".as_ptr(),
        EXPR_I32_REM_U => return c"kExprI32RemU".as_ptr(),
        EXPR_I32_AND => return c"kExprI32And".as_ptr(),
        EXPR_I32_IOR => return c"kExprI32Ior".as_ptr(),
        EXPR_I32_XOR => return c"kExprI32Xor".as_ptr(),
        EXPR_I32_SHL => return c"kExprI32Shl".as_ptr(),
        EXPR_I32_SHR_S => return c"kExprI32ShrS".as_ptr(),
        EXPR_I32_SHR_U => return c"kExprI32ShrU".as_ptr(),
        EXPR_I32_ROL => return c"kExprI32Rol".as_ptr(),
        EXPR_I32_ROR => return c"kExprI32Ror".as_ptr(),
        EXPR_I64_CLZ => return c"kExprI64Clz".as_ptr(),
        EXPR_I64_CTZ => return c"kExprI64Ctz".as_ptr(),
        EXPR_I64_POPCNT => return c"kExprI64Popcnt".as_ptr(),
        EXPR_I64_DIV_S => return c"kExprI64DivS".as_ptr(),
        EXPR_I64_DIV_U => return c"kExprI64DivU".as_ptr(),
        EXPR_I64_REM_S => return c"kExprI64RemS".as_ptr(),
        EXPR_I64_REM_U => return c"kExprI64RemU".as_ptr(),
        EXPR_I64_AND => return c"kExprI64And".as_ptr(),
        EXPR_I64_IOR => return c"kExprI64Ior".as_ptr(),
        EXPR_I64_XOR => return c"kExprI64Xor".as_ptr(),
        EXPR_I64_SHL => return c"kExprI64Shl".as_ptr(),
        EXPR_I64_SHR_S => return c"kExprI64ShrS".as_ptr(),
        EXPR_I64_SHR_U => return c"kExprI64ShrU".as_ptr(),
        EXPR_I64_ROL => return c"kExprI64Rol".as_ptr(),
        EXPR_I64_ROR => return c"kExprI64Ror".as_ptr(),
        EXPR_F32_ABS => return c"kExprF32Abs".as_ptr(),
        EXPR_F32_NEG => return c"kExprF32Neg".as_ptr(),
        EXPR_F32_CEIL => return c"kExprF32Ceil".as_ptr(),
        EXPR_F32_FLOOR => return c"kExprF32Floor".as_ptr(),
        EXPR_F32_TRUNC => return c"kExprF32Trunc".as_ptr(),
        EXPR_F32_NEAREST_INT => return c"kExprF32NearestInt".as_ptr(),
        EXPR_F32_SQRT => return c"kExprF32Sqrt".as_ptr(),
        EXPR_F32_ADD => return c"kExprF32Add".as_ptr(),
        EXPR_F32_SUB => return c"kExprF32Sub".as_ptr(),
        EXPR_F32_MUL => return c"kExprF32Mul".as_ptr(),
        EXPR_F32_DIV => return c"kExprF32Div".as_ptr(),
        EXPR_F32_MIN => return c"kExprF32Min".as_ptr(),
        EXPR_F32_MAX => return c"kExprF32Max".as_ptr(),
        EXPR_F32_COPY_SIGN => return c"kExprF32CopySign".as_ptr(),
        EXPR_F64_ABS => return c"kExprF64Abs".as_ptr(),
        EXPR_F64_NEG => return c"kExprF64Neg".as_ptr(),
        EXPR_F64_CEIL => return c"kExprF64Ceil".as_ptr(),
        EXPR_F64_FLOOR => return c"kExprF64Floor".as_ptr(),
        EXPR_F64_TRUNC => return c"kExprF64Trunc".as_ptr(),
        EXPR_F64_NEAREST_INT => return c"kExprF64NearestInt".as_ptr(),
        EXPR_F64_SQRT => return c"kExprF64Sqrt".as_ptr(),
        EXPR_F64_ADD => return c"kExprF64Add".as_ptr(),
        EXPR_F64_SUB => return c"kExprF64Sub".as_ptr(),
        EXPR_F64_MUL => return c"kExprF64Mul".as_ptr(),
        EXPR_F64_DIV => return c"kExprF64Div".as_ptr(),
        EXPR_F64_MIN => return c"kExprF64Min".as_ptr(),
        EXPR_F64_MAX => return c"kExprF64Max".as_ptr(),
        EXPR_F64_COPY_SIGN => return c"kExprF64CopySign".as_ptr(),
        EXPR_I32_CONVERT_I64 => return c"kExprI32ConvertI64".as_ptr(),
        EXPR_I32_S_CONVERT_F32 => return c"kExprI32SConvertF32".as_ptr(),
        EXPR_I32_U_CONVERT_F32 => return c"kExprI32UConvertF32".as_ptr(),
        EXPR_I32_S_CONVERT_F64 => return c"kExprI32SConvertF64".as_ptr(),
        EXPR_I32_U_CONVERT_F64 => return c"kExprI32UConvertF64".as_ptr(),
        EXPR_I64_S_CONVERT_I32 => return c"kExprI64SConvertI32".as_ptr(),
        EXPR_I64_U_CONVERT_I32 => return c"kExprI64UConvertI32".as_ptr(),
        EXPR_I64_S_CONVERT_F32 => return c"kExprI64SConvertF32".as_ptr(),
        EXPR_I64_U_CONVERT_F32 => return c"kExprI64UConvertF32".as_ptr(),
        EXPR_I64_S_CONVERT_F64 => return c"kExprI64SConvertF64".as_ptr(),
        EXPR_I64_U_CONVERT_F64 => return c"kExprI64UConvertF64".as_ptr(),
        EXPR_F32_S_CONVERT_I32 => return c"kExprF32SConvertI32".as_ptr(),
        EXPR_F32_U_CONVERT_I32 => return c"kExprF32UConvertI32".as_ptr(),
        EXPR_F32_S_CONVERT_I64 => return c"kExprF32SConvertI64".as_ptr(),
        EXPR_F32_U_CONVERT_I64 => return c"kExprF32UConvertI64".as_ptr(),
        EXPR_F32_CONVERT_F64 => return c"kExprF32ConvertF64".as_ptr(),
        EXPR_F64_S_CONVERT_I32 => return c"kExprF64SConvertI32".as_ptr(),
        EXPR_F64_U_CONVERT_I32 => return c"kExprF64UConvertI32".as_ptr(),
        EXPR_F64_S_CONVERT_I64 => return c"kExprF64SConvertI64".as_ptr(),
        EXPR_F64_U_CONVERT_I64 => return c"kExprF64UConvertI64".as_ptr(),
        EXPR_F64_CONVERT_F32 => return c"kExprF64ConvertF32".as_ptr(),
        EXPR_I32_REINTERPRET_F32 => return c"kExprI32ReinterpretF32".as_ptr(),
        EXPR_I64_REINTERPRET_F64 => return c"kExprI64ReinterpretF64".as_ptr(),
        EXPR_F32_REINTERPRET_I32 => return c"kExprF32ReinterpretI32".as_ptr(),
        EXPR_F64_REINTERPRET_I64 => return c"kExprF64ReinterpretI64".as_ptr(),
        EXPR_I32_STORE_MEM => return c"kExprI32StoreMem".as_ptr(),
        EXPR_I64_STORE_MEM => return c"kExprI64StoreMem".as_ptr(),
        EXPR_F32_STORE_MEM => return c"kExprF32StoreMem".as_ptr(),
        EXPR_F64_STORE_MEM => return c"kExprF64StoreMem".as_ptr(),
        EXPR_I32_STORE_MEM8 => return c"kExprI32StoreMem8".as_ptr(),
        EXPR_I32_STORE_MEM16 => return c"kExprI32StoreMem16".as_ptr(),
        EXPR_I64_STORE_MEM8 => return c"kExprI64StoreMem8".as_ptr(),
        EXPR_I64_STORE_MEM16 => return c"kExprI64StoreMem16".as_ptr(),
        EXPR_I64_STORE_MEM32 => return c"kExprI64StoreMem32".as_ptr(),
        EXPR_F32_STORE_MEM_F16 => return c"kExprF32StoreMemF16".as_ptr(),
        EXPR_I32_LOAD_MEM => return c"kExprI32LoadMem".as_ptr(),
        EXPR_I64_LOAD_MEM => return c"kExprI64LoadMem".as_ptr(),
        EXPR_F32_LOAD_MEM => return c"kExprF32LoadMem".as_ptr(),
        EXPR_F64_LOAD_MEM => return c"kExprF64LoadMem".as_ptr(),
        EXPR_I32_LOAD_MEM8_S => return c"kExprI32LoadMem8S".as_ptr(),
        EXPR_I32_LOAD_MEM8_U => return c"kExprI32LoadMem8U".as_ptr(),
        EXPR_I32_LOAD_MEM16_S => return c"kExprI32LoadMem16S".as_ptr(),
        EXPR_I32_LOAD_MEM16_U => return c"kExprI32LoadMem16U".as_ptr(),
        EXPR_I64_LOAD_MEM8_S => return c"kExprI64LoadMem8S".as_ptr(),
        EXPR_I64_LOAD_MEM8_U => return c"kExprI64LoadMem8U".as_ptr(),
        EXPR_I64_LOAD_MEM16_S => return c"kExprI64LoadMem16S".as_ptr(),
        EXPR_I64_LOAD_MEM16_U => return c"kExprI64LoadMem16U".as_ptr(),
        EXPR_I64_LOAD_MEM32_S => return c"kExprI64LoadMem32S".as_ptr(),
        EXPR_I64_LOAD_MEM32_U => return c"kExprI64LoadMem32U".as_ptr(),
        EXPR_F32_LOAD_MEM_F16 => return c"kExprF32LoadMemF16".as_ptr(),
        EXPR_MEMORY_SIZE => return c"kExprMemorySize".as_ptr(),
        EXPR_MEMORY_GROW => return c"kExprMemoryGrow".as_ptr(),
        EXPR_I8X16_SWIZZLE => return c"kExprI8x16Swizzle".as_ptr(),
        EXPR_I8X16_SPLAT => return c"kExprI8x16Splat".as_ptr(),
        EXPR_I16X8_SPLAT => return c"kExprI16x8Splat".as_ptr(),
        EXPR_I32X4_SPLAT => return c"kExprI32x4Splat".as_ptr(),
        EXPR_I64X2_SPLAT => return c"kExprI64x2Splat".as_ptr(),
        EXPR_F32X4_SPLAT => return c"kExprF32x4Splat".as_ptr(),
        EXPR_F64X2_SPLAT => return c"kExprF64x2Splat".as_ptr(),
        EXPR_I8X16_EQ => return c"kExprI8x16Eq".as_ptr(),
        EXPR_I8X16_NE => return c"kExprI8x16Ne".as_ptr(),
        EXPR_I8X16_LT_S => return c"kExprI8x16LtS".as_ptr(),
        EXPR_I8X16_LT_U => return c"kExprI8x16LtU".as_ptr(),
        EXPR_I8X16_GT_S => return c"kExprI8x16GtS".as_ptr(),
        EXPR_I8X16_GT_U => return c"kExprI8x16GtU".as_ptr(),
        EXPR_I8X16_LE_S => return c"kExprI8x16LeS".as_ptr(),
        EXPR_I8X16_LE_U => return c"kExprI8x16LeU".as_ptr(),
        EXPR_I8X16_GE_S => return c"kExprI8x16GeS".as_ptr(),
        EXPR_I8X16_GE_U => return c"kExprI8x16GeU".as_ptr(),
        EXPR_I16X8_EQ => return c"kExprI16x8Eq".as_ptr(),
        EXPR_I16X8_NE => return c"kExprI16x8Ne".as_ptr(),
        EXPR_I16X8_LT_S => return c"kExprI16x8LtS".as_ptr(),
        EXPR_I16X8_LT_U => return c"kExprI16x8LtU".as_ptr(),
        EXPR_I16X8_GT_S => return c"kExprI16x8GtS".as_ptr(),
        EXPR_I16X8_GT_U => return c"kExprI16x8GtU".as_ptr(),
        EXPR_I16X8_LE_S => return c"kExprI16x8LeS".as_ptr(),
        EXPR_I16X8_LE_U => return c"kExprI16x8LeU".as_ptr(),
        EXPR_I16X8_GE_S => return c"kExprI16x8GeS".as_ptr(),
        EXPR_I16X8_GE_U => return c"kExprI16x8GeU".as_ptr(),
        EXPR_I32X4_EQ => return c"kExprI32x4Eq".as_ptr(),
        EXPR_I32X4_NE => return c"kExprI32x4Ne".as_ptr(),
        EXPR_I32X4_LT_S => return c"kExprI32x4LtS".as_ptr(),
        EXPR_I32X4_LT_U => return c"kExprI32x4LtU".as_ptr(),
        EXPR_I32X4_GT_S => return c"kExprI32x4GtS".as_ptr(),
        EXPR_I32X4_GT_U => return c"kExprI32x4GtU".as_ptr(),
        EXPR_I32X4_LE_S => return c"kExprI32x4LeS".as_ptr(),
        EXPR_I32X4_LE_U => return c"kExprI32x4LeU".as_ptr(),
        EXPR_I32X4_GE_S => return c"kExprI32x4GeS".as_ptr(),
        EXPR_I32X4_GE_U => return c"kExprI32x4GeU".as_ptr(),
        EXPR_F32X4_EQ => return c"kExprF32x4Eq".as_ptr(),
        EXPR_F32X4_NE => return c"kExprF32x4Ne".as_ptr(),
        EXPR_F32X4_LT => return c"kExprF32x4Lt".as_ptr(),
        EXPR_F32X4_GT => return c"kExprF32x4Gt".as_ptr(),
        EXPR_F32X4_LE => return c"kExprF32x4Le".as_ptr(),
        EXPR_F32X4_GE => return c"kExprF32x4Ge".as_ptr(),
        EXPR_F64X2_EQ => return c"kExprF64x2Eq".as_ptr(),
        EXPR_F64X2_NE => return c"kExprF64x2Ne".as_ptr(),
        EXPR_F64X2_LT => return c"kExprF64x2Lt".as_ptr(),
        EXPR_F64X2_GT => return c"kExprF64x2Gt".as_ptr(),
        EXPR_F64X2_LE => return c"kExprF64x2Le".as_ptr(),
        EXPR_F64X2_GE => return c"kExprF64x2Ge".as_ptr(),
        EXPR_S128_NOT => return c"kExprS128Not".as_ptr(),
        EXPR_S128_AND => return c"kExprS128And".as_ptr(),
        EXPR_S128_AND_NOT => return c"kExprS128AndNot".as_ptr(),
        EXPR_S128_OR => return c"kExprS128Or".as_ptr(),
        EXPR_S128_XOR => return c"kExprS128Xor".as_ptr(),
        EXPR_S128_SELECT => return c"kExprS128Select".as_ptr(),
        EXPR_V128_ANY_TRUE => return c"kExprV128AnyTrue".as_ptr(),
        EXPR_F32X4_DEMOTE_F64X2_ZERO => return c"kExprF32x4DemoteF64x2Zero".as_ptr(),
        EXPR_F64X2_PROMOTE_LOW_F32X4 => return c"kExprF64x2PromoteLowF32x4".as_ptr(),
        EXPR_I8X16_ABS => return c"kExprI8x16Abs".as_ptr(),
        EXPR_I8X16_NEG => return c"kExprI8x16Neg".as_ptr(),
        EXPR_I8X16_POPCNT => return c"kExprI8x16Popcnt".as_ptr(),
        EXPR_I8X16_ALL_TRUE => return c"kExprI8x16AllTrue".as_ptr(),
        EXPR_I8X16_BIT_MASK => return c"kExprI8x16BitMask".as_ptr(),
        EXPR_I8X16_S_CONVERT_I16X8 => return c"kExprI8x16SConvertI16x8".as_ptr(),
        EXPR_I8X16_U_CONVERT_I16X8 => return c"kExprI8x16UConvertI16x8".as_ptr(),
        EXPR_F32X4_CEIL => return c"kExprF32x4Ceil".as_ptr(),
        EXPR_F32X4_FLOOR => return c"kExprF32x4Floor".as_ptr(),
        EXPR_F32X4_TRUNC => return c"kExprF32x4Trunc".as_ptr(),
        EXPR_F32X4_NEAREST_INT => return c"kExprF32x4NearestInt".as_ptr(),
        EXPR_I8X16_SHL => return c"kExprI8x16Shl".as_ptr(),
        EXPR_I8X16_SHR_S => return c"kExprI8x16ShrS".as_ptr(),
        EXPR_I8X16_SHR_U => return c"kExprI8x16ShrU".as_ptr(),
        EXPR_I8X16_ADD => return c"kExprI8x16Add".as_ptr(),
        EXPR_I8X16_ADD_SAT_S => return c"kExprI8x16AddSatS".as_ptr(),
        EXPR_I8X16_ADD_SAT_U => return c"kExprI8x16AddSatU".as_ptr(),
        EXPR_I8X16_SUB => return c"kExprI8x16Sub".as_ptr(),
        EXPR_I8X16_SUB_SAT_S => return c"kExprI8x16SubSatS".as_ptr(),
        EXPR_I8X16_SUB_SAT_U => return c"kExprI8x16SubSatU".as_ptr(),
        EXPR_F64X2_CEIL => return c"kExprF64x2Ceil".as_ptr(),
        EXPR_F64X2_FLOOR => return c"kExprF64x2Floor".as_ptr(),
        EXPR_I8X16_MIN_S => return c"kExprI8x16MinS".as_ptr(),
        EXPR_I8X16_MIN_U => return c"kExprI8x16MinU".as_ptr(),
        EXPR_I8X16_MAX_S => return c"kExprI8x16MaxS".as_ptr(),
        EXPR_I8X16_MAX_U => return c"kExprI8x16MaxU".as_ptr(),
        EXPR_F64X2_TRUNC => return c"kExprF64x2Trunc".as_ptr(),
        EXPR_I8X16_ROUNDING_AVERAGE_U => return c"kExprI8x16RoundingAverageU".as_ptr(),
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S => return c"kExprI16x8ExtAddPairwiseI8x16S".as_ptr(),
        EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U => return c"kExprI16x8ExtAddPairwiseI8x16U".as_ptr(),
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S => return c"kExprI32x4ExtAddPairwiseI16x8S".as_ptr(),
        EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U => return c"kExprI32x4ExtAddPairwiseI16x8U".as_ptr(),
        EXPR_I16X8_ABS => return c"kExprI16x8Abs".as_ptr(),
        EXPR_I16X8_NEG => return c"kExprI16x8Neg".as_ptr(),
        EXPR_I16X8_Q15_MUL_R_SAT_S => return c"kExprI16x8Q15MulRSatS".as_ptr(),
        EXPR_I16X8_ALL_TRUE => return c"kExprI16x8AllTrue".as_ptr(),
        EXPR_I16X8_BIT_MASK => return c"kExprI16x8BitMask".as_ptr(),
        EXPR_I16X8_S_CONVERT_I32X4 => return c"kExprI16x8SConvertI32x4".as_ptr(),
        EXPR_I16X8_U_CONVERT_I32X4 => return c"kExprI16x8UConvertI32x4".as_ptr(),
        EXPR_I16X8_S_CONVERT_I8X16_LOW => return c"kExprI16x8SConvertI8x16Low".as_ptr(),
        EXPR_I16X8_S_CONVERT_I8X16_HIGH => return c"kExprI16x8SConvertI8x16High".as_ptr(),
        EXPR_I16X8_U_CONVERT_I8X16_LOW => return c"kExprI16x8UConvertI8x16Low".as_ptr(),
        EXPR_I16X8_U_CONVERT_I8X16_HIGH => return c"kExprI16x8UConvertI8x16High".as_ptr(),
        EXPR_I16X8_SHL => return c"kExprI16x8Shl".as_ptr(),
        EXPR_I16X8_SHR_S => return c"kExprI16x8ShrS".as_ptr(),
        EXPR_I16X8_SHR_U => return c"kExprI16x8ShrU".as_ptr(),
        EXPR_I16X8_ADD => return c"kExprI16x8Add".as_ptr(),
        EXPR_I16X8_ADD_SAT_S => return c"kExprI16x8AddSatS".as_ptr(),
        EXPR_I16X8_ADD_SAT_U => return c"kExprI16x8AddSatU".as_ptr(),
        EXPR_I16X8_SUB => return c"kExprI16x8Sub".as_ptr(),
        EXPR_I16X8_SUB_SAT_S => return c"kExprI16x8SubSatS".as_ptr(),
        EXPR_I16X8_SUB_SAT_U => return c"kExprI16x8SubSatU".as_ptr(),
        EXPR_F64X2_NEAREST_INT => return c"kExprF64x2NearestInt".as_ptr(),
        EXPR_I16X8_MUL => return c"kExprI16x8Mul".as_ptr(),
        EXPR_I16X8_MIN_S => return c"kExprI16x8MinS".as_ptr(),
        EXPR_I16X8_MIN_U => return c"kExprI16x8MinU".as_ptr(),
        EXPR_I16X8_MAX_S => return c"kExprI16x8MaxS".as_ptr(),
        EXPR_I16X8_MAX_U => return c"kExprI16x8MaxU".as_ptr(),
        EXPR_I16X8_ROUNDING_AVERAGE_U => return c"kExprI16x8RoundingAverageU".as_ptr(),
        EXPR_I16X8_EXT_MUL_LOW_I8X16_S => return c"kExprI16x8ExtMulLowI8x16S".as_ptr(),
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_S => return c"kExprI16x8ExtMulHighI8x16S".as_ptr(),
        EXPR_I16X8_EXT_MUL_LOW_I8X16_U => return c"kExprI16x8ExtMulLowI8x16U".as_ptr(),
        EXPR_I16X8_EXT_MUL_HIGH_I8X16_U => return c"kExprI16x8ExtMulHighI8x16U".as_ptr(),
        EXPR_I32X4_ABS => return c"kExprI32x4Abs".as_ptr(),
        EXPR_I32X4_NEG => return c"kExprI32x4Neg".as_ptr(),
        EXPR_I32X4_ALL_TRUE => return c"kExprI32x4AllTrue".as_ptr(),
        EXPR_I32X4_BIT_MASK => return c"kExprI32x4BitMask".as_ptr(),
        EXPR_I32X4_S_CONVERT_I16X8_LOW => return c"kExprI32x4SConvertI16x8Low".as_ptr(),
        EXPR_I32X4_S_CONVERT_I16X8_HIGH => return c"kExprI32x4SConvertI16x8High".as_ptr(),
        EXPR_I32X4_U_CONVERT_I16X8_LOW => return c"kExprI32x4UConvertI16x8Low".as_ptr(),
        EXPR_I32X4_U_CONVERT_I16X8_HIGH => return c"kExprI32x4UConvertI16x8High".as_ptr(),
        EXPR_I32X4_SHL => return c"kExprI32x4Shl".as_ptr(),
        EXPR_I32X4_SHR_S => return c"kExprI32x4ShrS".as_ptr(),
        EXPR_I32X4_SHR_U => return c"kExprI32x4ShrU".as_ptr(),
        EXPR_I32X4_ADD => return c"kExprI32x4Add".as_ptr(),
        EXPR_I32X4_SUB => return c"kExprI32x4Sub".as_ptr(),
        EXPR_I32X4_MUL => return c"kExprI32x4Mul".as_ptr(),
        EXPR_I32X4_MIN_S => return c"kExprI32x4MinS".as_ptr(),
        EXPR_I32X4_MIN_U => return c"kExprI32x4MinU".as_ptr(),
        EXPR_I32X4_MAX_S => return c"kExprI32x4MaxS".as_ptr(),
        EXPR_I32X4_MAX_U => return c"kExprI32x4MaxU".as_ptr(),
        EXPR_I32X4_DOT_I16X8_S => return c"kExprI32x4DotI16x8S".as_ptr(),
        EXPR_I32X4_EXT_MUL_LOW_I16X8_S => return c"kExprI32x4ExtMulLowI16x8S".as_ptr(),
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_S => return c"kExprI32x4ExtMulHighI16x8S".as_ptr(),
        EXPR_I32X4_EXT_MUL_LOW_I16X8_U => return c"kExprI32x4ExtMulLowI16x8U".as_ptr(),
        EXPR_I32X4_EXT_MUL_HIGH_I16X8_U => return c"kExprI32x4ExtMulHighI16x8U".as_ptr(),
        EXPR_I64X2_ABS => return c"kExprI64x2Abs".as_ptr(),
        EXPR_I64X2_NEG => return c"kExprI64x2Neg".as_ptr(),
        EXPR_I64X2_ALL_TRUE => return c"kExprI64x2AllTrue".as_ptr(),
        EXPR_I64X2_BIT_MASK => return c"kExprI64x2BitMask".as_ptr(),
        EXPR_I64X2_S_CONVERT_I32X4_LOW => return c"kExprI64x2SConvertI32x4Low".as_ptr(),
        EXPR_I64X2_S_CONVERT_I32X4_HIGH => return c"kExprI64x2SConvertI32x4High".as_ptr(),
        EXPR_I64X2_U_CONVERT_I32X4_LOW => return c"kExprI64x2UConvertI32x4Low".as_ptr(),
        EXPR_I64X2_U_CONVERT_I32X4_HIGH => return c"kExprI64x2UConvertI32x4High".as_ptr(),
        EXPR_I64X2_SHL => return c"kExprI64x2Shl".as_ptr(),
        EXPR_I64X2_SHR_S => return c"kExprI64x2ShrS".as_ptr(),
        EXPR_I64X2_SHR_U => return c"kExprI64x2ShrU".as_ptr(),
        EXPR_I64X2_ADD => return c"kExprI64x2Add".as_ptr(),
        EXPR_I64X2_SUB => return c"kExprI64x2Sub".as_ptr(),
        EXPR_I64X2_MUL => return c"kExprI64x2Mul".as_ptr(),
        EXPR_I64X2_EQ => return c"kExprI64x2Eq".as_ptr(),
        EXPR_I64X2_NE => return c"kExprI64x2Ne".as_ptr(),
        EXPR_I64X2_LT_S => return c"kExprI64x2LtS".as_ptr(),
        EXPR_I64X2_GT_S => return c"kExprI64x2GtS".as_ptr(),
        EXPR_I64X2_LE_S => return c"kExprI64x2LeS".as_ptr(),
        EXPR_I64X2_GE_S => return c"kExprI64x2GeS".as_ptr(),
        EXPR_I64X2_EXT_MUL_LOW_I32X4_S => return c"kExprI64x2ExtMulLowI32x4S".as_ptr(),
        EXPR_I64X2_EXT_MUL_HIGH_I32X4_S => return c"kExprI64x2ExtMulHighI32x4S".as_ptr(),
        EXPR_I64X2_EXT_MUL_LOW_I32X4_U => return c"kExprI64x2ExtMulLowI32x4U".as_ptr(),
        EXPR_I64X2_EXT_MUL_HIGH_I32X4_U => return c"kExprI64x2ExtMulHighI32x4U".as_ptr(),
        EXPR_F32X4_ABS => return c"kExprF32x4Abs".as_ptr(),
        EXPR_F32X4_NEG => return c"kExprF32x4Neg".as_ptr(),
        EXPR_F32X4_SQRT => return c"kExprF32x4Sqrt".as_ptr(),
        EXPR_F32X4_ADD => return c"kExprF32x4Add".as_ptr(),
        EXPR_F32X4_SUB => return c"kExprF32x4Sub".as_ptr(),
        EXPR_F32X4_MUL => return c"kExprF32x4Mul".as_ptr(),
        EXPR_F32X4_DIV => return c"kExprF32x4Div".as_ptr(),
        EXPR_F32X4_MIN => return c"kExprF32x4Min".as_ptr(),
        EXPR_F32X4_MAX => return c"kExprF32x4Max".as_ptr(),
        EXPR_F32X4_PMIN => return c"kExprF32x4Pmin".as_ptr(),
        EXPR_F32X4_PMAX => return c"kExprF32x4Pmax".as_ptr(),
        EXPR_F64X2_ABS => return c"kExprF64x2Abs".as_ptr(),
        EXPR_F64X2_NEG => return c"kExprF64x2Neg".as_ptr(),
        EXPR_F64X2_SQRT => return c"kExprF64x2Sqrt".as_ptr(),
        EXPR_F64X2_ADD => return c"kExprF64x2Add".as_ptr(),
        EXPR_F64X2_SUB => return c"kExprF64x2Sub".as_ptr(),
        EXPR_F64X2_MUL => return c"kExprF64x2Mul".as_ptr(),
        EXPR_F64X2_DIV => return c"kExprF64x2Div".as_ptr(),
        EXPR_F64X2_MIN => return c"kExprF64x2Min".as_ptr(),
        EXPR_F64X2_MAX => return c"kExprF64x2Max".as_ptr(),
        EXPR_F64X2_PMIN => return c"kExprF64x2Pmin".as_ptr(),
        EXPR_F64X2_PMAX => return c"kExprF64x2Pmax".as_ptr(),
        EXPR_I32X4_S_CONVERT_F32X4 => return c"kExprI32x4SConvertF32x4".as_ptr(),
        EXPR_I32X4_U_CONVERT_F32X4 => return c"kExprI32x4UConvertF32x4".as_ptr(),
        EXPR_F32X4_S_CONVERT_I32X4 => return c"kExprF32x4SConvertI32x4".as_ptr(),
        EXPR_F32X4_U_CONVERT_I32X4 => return c"kExprF32x4UConvertI32x4".as_ptr(),
        EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO => return c"kExprI32x4TruncSatF64x2SZero".as_ptr(),
        EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO => return c"kExprI32x4TruncSatF64x2UZero".as_ptr(),
        EXPR_F64X2_CONVERT_LOW_I32X4_S => return c"kExprF64x2ConvertLowI32x4S".as_ptr(),
        EXPR_F64X2_CONVERT_LOW_I32X4_U => return c"kExprF64x2ConvertLowI32x4U".as_ptr(),
        EXPR_I8X16_RELAXED_SWIZZLE => return c"kExprI8x16RelaxedSwizzle".as_ptr(),
        EXPR_I32X4_RELAXED_TRUNC_F32X4_S => return c"kExprI32x4RelaxedTruncF32x4S".as_ptr(),
        EXPR_I32X4_RELAXED_TRUNC_F32X4_U => return c"kExprI32x4RelaxedTruncF32x4U".as_ptr(),
        EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO => return c"kExprI32x4RelaxedTruncF64x2SZero".as_ptr(),
        EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO => return c"kExprI32x4RelaxedTruncF64x2UZero".as_ptr(),
        EXPR_F32X4_QFMA => return c"kExprF32x4Qfma".as_ptr(),
        EXPR_F32X4_QFMS => return c"kExprF32x4Qfms".as_ptr(),
        EXPR_F64X2_QFMA => return c"kExprF64x2Qfma".as_ptr(),
        EXPR_F64X2_QFMS => return c"kExprF64x2Qfms".as_ptr(),
        EXPR_I8X16_RELAXED_LANE_SELECT => return c"kExprI8x16RelaxedLaneSelect".as_ptr(),
        EXPR_I16X8_RELAXED_LANE_SELECT => return c"kExprI16x8RelaxedLaneSelect".as_ptr(),
        EXPR_I32X4_RELAXED_LANE_SELECT => return c"kExprI32x4RelaxedLaneSelect".as_ptr(),
        EXPR_I64X2_RELAXED_LANE_SELECT => return c"kExprI64x2RelaxedLaneSelect".as_ptr(),
        EXPR_F32X4_RELAXED_MIN => return c"kExprF32x4RelaxedMin".as_ptr(),
        EXPR_F32X4_RELAXED_MAX => return c"kExprF32x4RelaxedMax".as_ptr(),
        EXPR_F64X2_RELAXED_MIN => return c"kExprF64x2RelaxedMin".as_ptr(),
        EXPR_F64X2_RELAXED_MAX => return c"kExprF64x2RelaxedMax".as_ptr(),
        EXPR_I16X8_RELAXED_Q15_MUL_RS => return c"kExprI16x8RelaxedQ15MulRS".as_ptr(),
        EXPR_I16X8_DOT_I8X16_I7X16_S => return c"kExprI16x8DotI8x16I7x16S".as_ptr(),
        EXPR_I32X4_DOT_I8X16_I7X16_ADD_S => return c"kExprI32x4DotI8x16I7x16AddS".as_ptr(),
        EXPR_F16X8_SPLAT => return c"kExprF16x8Splat".as_ptr(),
        EXPR_F16X8_ABS => return c"kExprF16x8Abs".as_ptr(),
        EXPR_F16X8_NEG => return c"kExprF16x8Neg".as_ptr(),
        EXPR_F16X8_SQRT => return c"kExprF16x8Sqrt".as_ptr(),
        EXPR_F16X8_CEIL => return c"kExprF16x8Ceil".as_ptr(),
        EXPR_F16X8_FLOOR => return c"kExprF16x8Floor".as_ptr(),
        EXPR_F16X8_TRUNC => return c"kExprF16x8Trunc".as_ptr(),
        EXPR_F16X8_NEAREST_INT => return c"kExprF16x8NearestInt".as_ptr(),
        EXPR_F16X8_EQ => return c"kExprF16x8Eq".as_ptr(),
        EXPR_F16X8_NE => return c"kExprF16x8Ne".as_ptr(),
        EXPR_F16X8_LT => return c"kExprF16x8Lt".as_ptr(),
        EXPR_F16X8_GT => return c"kExprF16x8Gt".as_ptr(),
        EXPR_F16X8_LE => return c"kExprF16x8Le".as_ptr(),
        EXPR_F16X8_GE => return c"kExprF16x8Ge".as_ptr(),
        EXPR_F16X8_ADD => return c"kExprF16x8Add".as_ptr(),
        EXPR_F16X8_SUB => return c"kExprF16x8Sub".as_ptr(),
        EXPR_F16X8_MUL => return c"kExprF16x8Mul".as_ptr(),
        EXPR_F16X8_DIV => return c"kExprF16x8Div".as_ptr(),
        EXPR_F16X8_MIN => return c"kExprF16x8Min".as_ptr(),
        EXPR_F16X8_MAX => return c"kExprF16x8Max".as_ptr(),
        EXPR_F16X8_PMIN => return c"kExprF16x8Pmin".as_ptr(),
        EXPR_F16X8_PMAX => return c"kExprF16x8Pmax".as_ptr(),
        EXPR_I16X8_S_CONVERT_F16X8 => return c"kExprI16x8SConvertF16x8".as_ptr(),
        EXPR_I16X8_U_CONVERT_F16X8 => return c"kExprI16x8UConvertF16x8".as_ptr(),
        EXPR_F16X8_S_CONVERT_I16X8 => return c"kExprF16x8SConvertI16x8".as_ptr(),
        EXPR_F16X8_U_CONVERT_I16X8 => return c"kExprF16x8UConvertI16x8".as_ptr(),
        EXPR_F16X8_DEMOTE_F32X4_ZERO => return c"kExprF16x8DemoteF32x4Zero".as_ptr(),
        EXPR_F16X8_DEMOTE_F64X2_ZERO => return c"kExprF16x8DemoteF64x2Zero".as_ptr(),
        EXPR_F32X4_PROMOTE_LOW_F16X8 => return c"kExprF32x4PromoteLowF16x8".as_ptr(),
        EXPR_F16X8_QFMA => return c"kExprF16x8Qfma".as_ptr(),
        EXPR_F16X8_QFMS => return c"kExprF16x8Qfms".as_ptr(),
        EXPR_I8X16_EXTRACT_LANE_S => return c"kExprI8x16ExtractLaneS".as_ptr(),
        EXPR_I8X16_EXTRACT_LANE_U => return c"kExprI8x16ExtractLaneU".as_ptr(),
        EXPR_I16X8_EXTRACT_LANE_S => return c"kExprI16x8ExtractLaneS".as_ptr(),
        EXPR_I16X8_EXTRACT_LANE_U => return c"kExprI16x8ExtractLaneU".as_ptr(),
        EXPR_I32X4_EXTRACT_LANE => return c"kExprI32x4ExtractLane".as_ptr(),
        EXPR_I64X2_EXTRACT_LANE => return c"kExprI64x2ExtractLane".as_ptr(),
        EXPR_F32X4_EXTRACT_LANE => return c"kExprF32x4ExtractLane".as_ptr(),
        EXPR_F64X2_EXTRACT_LANE => return c"kExprF64x2ExtractLane".as_ptr(),
        EXPR_F16X8_EXTRACT_LANE => return c"kExprF16x8ExtractLane".as_ptr(),
        EXPR_I8X16_REPLACE_LANE => return c"kExprI8x16ReplaceLane".as_ptr(),
        EXPR_I16X8_REPLACE_LANE => return c"kExprI16x8ReplaceLane".as_ptr(),
        EXPR_I32X4_REPLACE_LANE => return c"kExprI32x4ReplaceLane".as_ptr(),
        EXPR_I64X2_REPLACE_LANE => return c"kExprI64x2ReplaceLane".as_ptr(),
        EXPR_F32X4_REPLACE_LANE => return c"kExprF32x4ReplaceLane".as_ptr(),
        EXPR_F64X2_REPLACE_LANE => return c"kExprF64x2ReplaceLane".as_ptr(),
        EXPR_F16X8_REPLACE_LANE => return c"kExprF16x8ReplaceLane".as_ptr(),
        EXPR_I8X16_SHUFFLE => return c"kExprI8x16Shuffle".as_ptr(),
        EXPR_S128_LOAD_MEM => return c"kExprS128LoadMem".as_ptr(),
        EXPR_S128_LOAD8X8_S => return c"kExprS128Load8x8S".as_ptr(),
        EXPR_S128_LOAD8X8_U => return c"kExprS128Load8x8U".as_ptr(),
        EXPR_S128_LOAD16X4_S => return c"kExprS128Load16x4S".as_ptr(),
        EXPR_S128_LOAD16X4_U => return c"kExprS128Load16x4U".as_ptr(),
        EXPR_S128_LOAD32X2_S => return c"kExprS128Load32x2S".as_ptr(),
        EXPR_S128_LOAD32X2_U => return c"kExprS128Load32x2U".as_ptr(),
        EXPR_S128_LOAD8_SPLAT => return c"kExprS128Load8Splat".as_ptr(),
        EXPR_S128_LOAD16_SPLAT => return c"kExprS128Load16Splat".as_ptr(),
        EXPR_S128_LOAD32_SPLAT => return c"kExprS128Load32Splat".as_ptr(),
        EXPR_S128_LOAD64_SPLAT => return c"kExprS128Load64Splat".as_ptr(),
        EXPR_S128_STORE_MEM => return c"kExprS128StoreMem".as_ptr(),
        EXPR_S128_LOAD32_ZERO => return c"kExprS128Load32Zero".as_ptr(),
        EXPR_S128_LOAD64_ZERO => return c"kExprS128Load64Zero".as_ptr(),
        EXPR_S128_LOAD8_LANE => return c"kExprS128Load8Lane".as_ptr(),
        EXPR_S128_LOAD16_LANE => return c"kExprS128Load16Lane".as_ptr(),
        EXPR_S128_LOAD32_LANE => return c"kExprS128Load32Lane".as_ptr(),
        EXPR_S128_LOAD64_LANE => return c"kExprS128Load64Lane".as_ptr(),
        EXPR_S128_STORE8_LANE => return c"kExprS128Store8Lane".as_ptr(),
        EXPR_S128_STORE16_LANE => return c"kExprS128Store16Lane".as_ptr(),
        EXPR_S128_STORE32_LANE => return c"kExprS128Store32Lane".as_ptr(),
        EXPR_S128_STORE64_LANE => return c"kExprS128Store64Lane".as_ptr(),
        EXPR_S128_CONST => return c"kExprS128Const".as_ptr(),
        EXPR_ATOMIC_NOTIFY => return c"kExprAtomicNotify".as_ptr(),
        EXPR_I32_ATOMIC_WAIT => return c"kExprI32AtomicWait".as_ptr(),
        EXPR_I64_ATOMIC_WAIT => return c"kExprI64AtomicWait".as_ptr(),
        EXPR_I32_ATOMIC_LOAD => return c"kExprI32AtomicLoad".as_ptr(),
        EXPR_I64_ATOMIC_LOAD => return c"kExprI64AtomicLoad".as_ptr(),
        EXPR_I32_ATOMIC_LOAD8_U => return c"kExprI32AtomicLoad8U".as_ptr(),
        EXPR_I32_ATOMIC_LOAD16_U => return c"kExprI32AtomicLoad16U".as_ptr(),
        EXPR_I64_ATOMIC_LOAD8_U => return c"kExprI64AtomicLoad8U".as_ptr(),
        EXPR_I64_ATOMIC_LOAD16_U => return c"kExprI64AtomicLoad16U".as_ptr(),
        EXPR_I64_ATOMIC_LOAD32_U => return c"kExprI64AtomicLoad32U".as_ptr(),
        EXPR_I32_ATOMIC_STORE => return c"kExprI32AtomicStore".as_ptr(),
        EXPR_I64_ATOMIC_STORE => return c"kExprI64AtomicStore".as_ptr(),
        EXPR_I32_ATOMIC_STORE8_U => return c"kExprI32AtomicStore8U".as_ptr(),
        EXPR_I32_ATOMIC_STORE16_U => return c"kExprI32AtomicStore16U".as_ptr(),
        EXPR_I64_ATOMIC_STORE8_U => return c"kExprI64AtomicStore8U".as_ptr(),
        EXPR_I64_ATOMIC_STORE16_U => return c"kExprI64AtomicStore16U".as_ptr(),
        EXPR_I64_ATOMIC_STORE32_U => return c"kExprI64AtomicStore32U".as_ptr(),
        EXPR_I32_ATOMIC_ADD => return c"kExprI32AtomicAdd".as_ptr(),
        EXPR_I64_ATOMIC_ADD => return c"kExprI64AtomicAdd".as_ptr(),
        EXPR_I32_ATOMIC_ADD8_U => return c"kExprI32AtomicAdd8U".as_ptr(),
        EXPR_I32_ATOMIC_ADD16_U => return c"kExprI32AtomicAdd16U".as_ptr(),
        EXPR_I64_ATOMIC_ADD8_U => return c"kExprI64AtomicAdd8U".as_ptr(),
        EXPR_I64_ATOMIC_ADD16_U => return c"kExprI64AtomicAdd16U".as_ptr(),
        EXPR_I64_ATOMIC_ADD32_U => return c"kExprI64AtomicAdd32U".as_ptr(),
        EXPR_I32_ATOMIC_SUB => return c"kExprI32AtomicSub".as_ptr(),
        EXPR_I64_ATOMIC_SUB => return c"kExprI64AtomicSub".as_ptr(),
        EXPR_I32_ATOMIC_SUB8_U => return c"kExprI32AtomicSub8U".as_ptr(),
        EXPR_I32_ATOMIC_SUB16_U => return c"kExprI32AtomicSub16U".as_ptr(),
        EXPR_I64_ATOMIC_SUB8_U => return c"kExprI64AtomicSub8U".as_ptr(),
        EXPR_I64_ATOMIC_SUB16_U => return c"kExprI64AtomicSub16U".as_ptr(),
        EXPR_I64_ATOMIC_SUB32_U => return c"kExprI64AtomicSub32U".as_ptr(),
        EXPR_I32_ATOMIC_AND => return c"kExprI32AtomicAnd".as_ptr(),
        EXPR_I64_ATOMIC_AND => return c"kExprI64AtomicAnd".as_ptr(),
        EXPR_I32_ATOMIC_AND8_U => return c"kExprI32AtomicAnd8U".as_ptr(),
        EXPR_I32_ATOMIC_AND16_U => return c"kExprI32AtomicAnd16U".as_ptr(),
        EXPR_I64_ATOMIC_AND8_U => return c"kExprI64AtomicAnd8U".as_ptr(),
        EXPR_I64_ATOMIC_AND16_U => return c"kExprI64AtomicAnd16U".as_ptr(),
        EXPR_I64_ATOMIC_AND32_U => return c"kExprI64AtomicAnd32U".as_ptr(),
        EXPR_I32_ATOMIC_OR => return c"kExprI32AtomicOr".as_ptr(),
        EXPR_I64_ATOMIC_OR => return c"kExprI64AtomicOr".as_ptr(),
        EXPR_I32_ATOMIC_OR8_U => return c"kExprI32AtomicOr8U".as_ptr(),
        EXPR_I32_ATOMIC_OR16_U => return c"kExprI32AtomicOr16U".as_ptr(),
        EXPR_I64_ATOMIC_OR8_U => return c"kExprI64AtomicOr8U".as_ptr(),
        EXPR_I64_ATOMIC_OR16_U => return c"kExprI64AtomicOr16U".as_ptr(),
        EXPR_I64_ATOMIC_OR32_U => return c"kExprI64AtomicOr32U".as_ptr(),
        EXPR_I32_ATOMIC_XOR => return c"kExprI32AtomicXor".as_ptr(),
        EXPR_I64_ATOMIC_XOR => return c"kExprI64AtomicXor".as_ptr(),
        EXPR_I32_ATOMIC_XOR8_U => return c"kExprI32AtomicXor8U".as_ptr(),
        EXPR_I32_ATOMIC_XOR16_U => return c"kExprI32AtomicXor16U".as_ptr(),
        EXPR_I64_ATOMIC_XOR8_U => return c"kExprI64AtomicXor8U".as_ptr(),
        EXPR_I64_ATOMIC_XOR16_U => return c"kExprI64AtomicXor16U".as_ptr(),
        EXPR_I64_ATOMIC_XOR32_U => return c"kExprI64AtomicXor32U".as_ptr(),
        EXPR_I32_ATOMIC_EXCHANGE => return c"kExprI32AtomicExchange".as_ptr(),
        EXPR_I64_ATOMIC_EXCHANGE => return c"kExprI64AtomicExchange".as_ptr(),
        EXPR_I32_ATOMIC_EXCHANGE8_U => return c"kExprI32AtomicExchange8U".as_ptr(),
        EXPR_I32_ATOMIC_EXCHANGE16_U => return c"kExprI32AtomicExchange16U".as_ptr(),
        EXPR_I64_ATOMIC_EXCHANGE8_U => return c"kExprI64AtomicExchange8U".as_ptr(),
        EXPR_I64_ATOMIC_EXCHANGE16_U => return c"kExprI64AtomicExchange16U".as_ptr(),
        EXPR_I64_ATOMIC_EXCHANGE32_U => return c"kExprI64AtomicExchange32U".as_ptr(),
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE => return c"kExprI32AtomicCompareExchange".as_ptr(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE => return c"kExprI64AtomicCompareExchange".as_ptr(),
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => return c"kExprI32AtomicCompareExchange8U".as_ptr(),
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => return c"kExprI32AtomicCompareExchange16U".as_ptr(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => return c"kExprI64AtomicCompareExchange8U".as_ptr(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => return c"kExprI64AtomicCompareExchange16U".as_ptr(),
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => return c"kExprI64AtomicCompareExchange32U".as_ptr(),
        EXPR_ATOMIC_FENCE => return c"kExprAtomicFence".as_ptr(),
        EXPR_I32_S_CONVERT_SAT_F32 => return c"kExprI32SConvertSatF32".as_ptr(),
        EXPR_I32_U_CONVERT_SAT_F32 => return c"kExprI32UConvertSatF32".as_ptr(),
        EXPR_I32_S_CONVERT_SAT_F64 => return c"kExprI32SConvertSatF64".as_ptr(),
        EXPR_I32_U_CONVERT_SAT_F64 => return c"kExprI32UConvertSatF64".as_ptr(),
        EXPR_I64_S_CONVERT_SAT_F32 => return c"kExprI64SConvertSatF32".as_ptr(),
        EXPR_I64_U_CONVERT_SAT_F32 => return c"kExprI64UConvertSatF32".as_ptr(),
        EXPR_I64_S_CONVERT_SAT_F64 => return c"kExprI64SConvertSatF64".as_ptr(),
        EXPR_I64_U_CONVERT_SAT_F64 => return c"kExprI64UConvertSatF64".as_ptr(),
        EXPR_DATA_DROP => return c"kExprDataDrop".as_ptr(),
        EXPR_TABLE_INIT => return c"kExprTableInit".as_ptr(),
        EXPR_ELEM_DROP => return c"kExprElemDrop".as_ptr(),
        EXPR_TABLE_COPY => return c"kExprTableCopy".as_ptr(),
        EXPR_TABLE_SIZE => return c"kExprTableSize".as_ptr(),
        EXPR_I64_ADD128 => return c"kExprI64Add128".as_ptr(),
        EXPR_I64_SUB128 => return c"kExprI64Sub128".as_ptr(),
        EXPR_I64_MUL_WIDE_S => return c"kExprI64MulWideS".as_ptr(),
        EXPR_I64_MUL_WIDE_U => return c"kExprI64MulWideU".as_ptr(),
        EXPR_MEMORY_INIT => return c"kExprMemoryInit".as_ptr(),
        EXPR_MEMORY_COPY => return c"kExprMemoryCopy".as_ptr(),
        EXPR_MEMORY_FILL => return c"kExprMemoryFill".as_ptr(),
        EXPR_TABLE_GROW => return c"kExprTableGrow".as_ptr(),
        EXPR_TABLE_FILL => return c"kExprTableFill".as_ptr(),
        EXPR_STRUCT_NEW => return c"kExprStructNew".as_ptr(),
        EXPR_STRUCT_NEW_DEFAULT => return c"kExprStructNewDefault".as_ptr(),
        EXPR_STRUCT_GET => return c"kExprStructGet".as_ptr(),
        EXPR_STRUCT_GET_S => return c"kExprStructGetS".as_ptr(),
        EXPR_STRUCT_GET_U => return c"kExprStructGetU".as_ptr(),
        EXPR_STRUCT_SET => return c"kExprStructSet".as_ptr(),
        EXPR_ARRAY_NEW => return c"kExprArrayNew".as_ptr(),
        EXPR_ARRAY_NEW_DEFAULT => return c"kExprArrayNewDefault".as_ptr(),
        EXPR_ARRAY_NEW_FIXED => return c"kExprArrayNewFixed".as_ptr(),
        EXPR_ARRAY_NEW_DATA => return c"kExprArrayNewData".as_ptr(),
        EXPR_ARRAY_NEW_ELEM => return c"kExprArrayNewElem".as_ptr(),
        EXPR_ARRAY_GET => return c"kExprArrayGet".as_ptr(),
        EXPR_ARRAY_GET_S => return c"kExprArrayGetS".as_ptr(),
        EXPR_ARRAY_GET_U => return c"kExprArrayGetU".as_ptr(),
        EXPR_ARRAY_SET => return c"kExprArraySet".as_ptr(),
        EXPR_ARRAY_LEN => return c"kExprArrayLen".as_ptr(),
        EXPR_ARRAY_FILL => return c"kExprArrayFill".as_ptr(),
        EXPR_ARRAY_COPY => return c"kExprArrayCopy".as_ptr(),
        EXPR_ARRAY_INIT_DATA => return c"kExprArrayInitData".as_ptr(),
        EXPR_ARRAY_INIT_ELEM => return c"kExprArrayInitElem".as_ptr(),
        EXPR_REF_TEST => return c"kExprRefTest".as_ptr(),
        EXPR_REF_TEST_NULL => return c"kExprRefTestNull".as_ptr(),
        EXPR_REF_CAST => return c"kExprRefCast".as_ptr(),
        EXPR_REF_CAST_NULL => return c"kExprRefCastNull".as_ptr(),
        EXPR_BR_ON_CAST => return c"kExprBrOnCast".as_ptr(),
        EXPR_BR_ON_CAST_FAIL => return c"kExprBrOnCastFail".as_ptr(),
        EXPR_ANY_CONVERT_EXTERN => return c"kExprAnyConvertExtern".as_ptr(),
        EXPR_EXTERN_CONVERT_ANY => return c"kExprExternConvertAny".as_ptr(),
        EXPR_REF_I31 => return c"kExprRefI31".as_ptr(),
        EXPR_I31_GET_S => return c"kExprI31GetS".as_ptr(),
        EXPR_I31_GET_U => return c"kExprI31GetU".as_ptr(),
        EXPR_REF_I31_SHARED => return c"kExprRefI31Shared".as_ptr(),
        EXPR_STRUCT_NEW_DESC => return c"kExprStructNewDesc".as_ptr(),
        EXPR_STRUCT_NEW_DEFAULT_DESC => return c"kExprStructNewDefaultDesc".as_ptr(),
        EXPR_REF_GET_DESC => return c"kExprRefGetDesc".as_ptr(),
        EXPR_REF_CAST_DESC_EQ => return c"kExprRefCastDescEq".as_ptr(),
        EXPR_REF_CAST_DESC_EQ_NULL => return c"kExprRefCastDescEqNull".as_ptr(),
        EXPR_BR_ON_CAST_DESC_EQ => return c"kExprBrOnCastDescEq".as_ptr(),
        EXPR_BR_ON_CAST_DESC_EQ_FAIL => return c"kExprBrOnCastDescEqFail".as_ptr(),
        EXPR_REF_CAST_NOP => return c"kExprRefCastNop".as_ptr(),
        EXPR_STRING_NEW_UTF8 => return c"kExprStringNewUtf8".as_ptr(),
        EXPR_STRING_NEW_WTF16 => return c"kExprStringNewWtf16".as_ptr(),
        EXPR_STRING_CONST => return c"kExprStringConst".as_ptr(),
        EXPR_STRING_MEASURE_UTF8 => return c"kExprStringMeasureUtf8".as_ptr(),
        EXPR_STRING_MEASURE_WTF8 => return c"kExprStringMeasureWtf8".as_ptr(),
        EXPR_STRING_MEASURE_WTF16 => return c"kExprStringMeasureWtf16".as_ptr(),
        EXPR_STRING_ENCODE_UTF8 => return c"kExprStringEncodeUtf8".as_ptr(),
        EXPR_STRING_ENCODE_WTF16 => return c"kExprStringEncodeWtf16".as_ptr(),
        EXPR_STRING_CONCAT => return c"kExprStringConcat".as_ptr(),
        EXPR_STRING_EQ => return c"kExprStringEq".as_ptr(),
        EXPR_STRING_IS_USV_SEQUENCE => return c"kExprStringIsUSVSequence".as_ptr(),
        EXPR_STRING_NEW_LOSSY_UTF8 => return c"kExprStringNewLossyUtf8".as_ptr(),
        EXPR_STRING_NEW_WTF8 => return c"kExprStringNewWtf8".as_ptr(),
        EXPR_STRING_ENCODE_LOSSY_UTF8 => return c"kExprStringEncodeLossyUtf8".as_ptr(),
        EXPR_STRING_ENCODE_WTF8 => return c"kExprStringEncodeWtf8".as_ptr(),
        EXPR_STRING_NEW_UTF8_TRY => return c"kExprStringNewUtf8Try".as_ptr(),
        EXPR_STRING_AS_WTF8 => return c"kExprStringAsWtf8".as_ptr(),
        EXPR_STRING_VIEW_WTF8_ADVANCE => return c"kExprStringViewWtf8Advance".as_ptr(),
        EXPR_STRING_VIEW_WTF8_ENCODE_UTF8 => return c"kExprStringViewWtf8EncodeUtf8".as_ptr(),
        EXPR_STRING_VIEW_WTF8_SLICE => return c"kExprStringViewWtf8Slice".as_ptr(),
        EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8 => return c"kExprStringViewWtf8EncodeLossyUtf8".as_ptr(),
        EXPR_STRING_VIEW_WTF8_ENCODE_WTF8 => return c"kExprStringViewWtf8EncodeWtf8".as_ptr(),
        EXPR_STRING_AS_WTF16 => return c"kExprStringAsWtf16".as_ptr(),
        EXPR_STRING_VIEW_WTF16_LENGTH => return c"kExprStringViewWtf16Length".as_ptr(),
        EXPR_STRING_VIEW_WTF16_GET_CODEUNIT => return c"kExprStringViewWtf16GetCodeunit".as_ptr(),
        EXPR_STRING_VIEW_WTF16_ENCODE => return c"kExprStringViewWtf16Encode".as_ptr(),
        EXPR_STRING_VIEW_WTF16_SLICE => return c"kExprStringViewWtf16Slice".as_ptr(),
        EXPR_STRING_AS_ITER => return c"kExprStringAsIter".as_ptr(),
        EXPR_STRING_VIEW_ITER_NEXT => return c"kExprStringViewIterNext".as_ptr(),
        EXPR_STRING_VIEW_ITER_ADVANCE => return c"kExprStringViewIterAdvance".as_ptr(),
        EXPR_STRING_VIEW_ITER_REWIND => return c"kExprStringViewIterRewind".as_ptr(),
        EXPR_STRING_VIEW_ITER_SLICE => return c"kExprStringViewIterSlice".as_ptr(),
        EXPR_STRING_COMPARE => return c"kExprStringCompare".as_ptr(),
        EXPR_STRING_FROM_CODE_POINT => return c"kExprStringFromCodePoint".as_ptr(),
        EXPR_STRING_HASH => return c"kExprStringHash".as_ptr(),
        EXPR_STRING_NEW_UTF8_ARRAY => return c"kExprStringNewUtf8Array".as_ptr(),
        EXPR_STRING_NEW_WTF16_ARRAY => return c"kExprStringNewWtf16Array".as_ptr(),
        EXPR_STRING_ENCODE_UTF8_ARRAY => return c"kExprStringEncodeUtf8Array".as_ptr(),
        EXPR_STRING_ENCODE_WTF16_ARRAY => return c"kExprStringEncodeWtf16Array".as_ptr(),
        EXPR_STRING_NEW_LOSSY_UTF8_ARRAY => return c"kExprStringNewLossyUtf8Array".as_ptr(),
        EXPR_STRING_NEW_WTF8_ARRAY => return c"kExprStringNewWtf8Array".as_ptr(),
        EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY => return c"kExprStringEncodeLossyUtf8Array".as_ptr(),
        EXPR_STRING_ENCODE_WTF8_ARRAY => return c"kExprStringEncodeWtf8Array".as_ptr(),
        EXPR_STRING_NEW_UTF8_ARRAY_TRY => return c"kExprStringNewUtf8ArrayTry".as_ptr(),
        EXPR_PAUSE => return c"kExprPause".as_ptr(),
        EXPR_STRUCT_WAIT => return c"kExprStructWait".as_ptr(),
        EXPR_WAITQUEUE_NOTIFY => return c"kExprWaitqueueNotify".as_ptr(),
        EXPR_WAITQUEUE_NEW => return c"kExprWaitqueueNew".as_ptr(),
        EXPR_ARRAY_WAIT => return c"kExprArrayWait".as_ptr(),
        EXPR_PUBLISH => return c"kExprPublish".as_ptr(),
        EXPR_STRUCT_ATOMIC_GET => return c"kExprStructAtomicGet".as_ptr(),
        EXPR_STRUCT_ATOMIC_GET_S => return c"kExprStructAtomicGetS".as_ptr(),
        EXPR_STRUCT_ATOMIC_GET_U => return c"kExprStructAtomicGetU".as_ptr(),
        EXPR_STRUCT_ATOMIC_SET => return c"kExprStructAtomicSet".as_ptr(),
        EXPR_STRUCT_ATOMIC_ADD => return c"kExprStructAtomicAdd".as_ptr(),
        EXPR_STRUCT_ATOMIC_SUB => return c"kExprStructAtomicSub".as_ptr(),
        EXPR_STRUCT_ATOMIC_AND => return c"kExprStructAtomicAnd".as_ptr(),
        EXPR_STRUCT_ATOMIC_OR => return c"kExprStructAtomicOr".as_ptr(),
        EXPR_STRUCT_ATOMIC_XOR => return c"kExprStructAtomicXor".as_ptr(),
        EXPR_STRUCT_ATOMIC_EXCHANGE => return c"kExprStructAtomicExchange".as_ptr(),
        EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE => return c"kExprStructAtomicCompareExchange".as_ptr(),
        EXPR_ARRAY_ATOMIC_GET => return c"kExprArrayAtomicGet".as_ptr(),
        EXPR_ARRAY_ATOMIC_GET_S => return c"kExprArrayAtomicGetS".as_ptr(),
        EXPR_ARRAY_ATOMIC_GET_U => return c"kExprArrayAtomicGetU".as_ptr(),
        EXPR_ARRAY_ATOMIC_SET => return c"kExprArrayAtomicSet".as_ptr(),
        EXPR_ARRAY_ATOMIC_ADD => return c"kExprArrayAtomicAdd".as_ptr(),
        EXPR_ARRAY_ATOMIC_SUB => return c"kExprArrayAtomicSub".as_ptr(),
        EXPR_ARRAY_ATOMIC_AND => return c"kExprArrayAtomicAnd".as_ptr(),
        EXPR_ARRAY_ATOMIC_OR => return c"kExprArrayAtomicOr".as_ptr(),
        EXPR_ARRAY_ATOMIC_XOR => return c"kExprArrayAtomicXor".as_ptr(),
        EXPR_ARRAY_ATOMIC_EXCHANGE => return c"kExprArrayAtomicExchange".as_ptr(),
        EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => return c"kExprArrayAtomicCompareExchange".as_ptr(),
        EXPR_I32_S_EXTEND_I8 => return c"kExprI32SExtendI8".as_ptr(),
        EXPR_I32_S_EXTEND_I16 => return c"kExprI32SExtendI16".as_ptr(),
        EXPR_I64_S_EXTEND_I8 => return c"kExprI64SExtendI8".as_ptr(),
        EXPR_I64_S_EXTEND_I16 => return c"kExprI64SExtendI16".as_ptr(),
        EXPR_I64_S_EXTEND_I32 => return c"kExprI64SExtendI32".as_ptr(),
        EXPR_CONT_NEW => return c"kExprContNew".as_ptr(),
        EXPR_CONT_BIND => return c"kExprContBind".as_ptr(),
        EXPR_SUSPEND => return c"kExprSuspend".as_ptr(),
        EXPR_RESUME => return c"kExprResume".as_ptr(),
        EXPR_RESUME_THROW => return c"kExprResumeThrow".as_ptr(),
        EXPR_RESUME_THROW_REF => return c"kExprResumeThrowRef".as_ptr(),
        EXPR_SWITCH => return c"kExprSwitch".as_ptr(),
        _ => {}
    }
    c"Unknown".as_ptr()
}

#[inline]
pub unsafe fn prefix_name(prefix_opcode: WasmOpcode) -> *const i8 {
    match prefix_opcode {
        GC_PREFIX => c"kGCPrefix".as_ptr(),
        NUMERIC_PREFIX => c"kNumericPrefix".as_ptr(),
        SIMD_PREFIX => c"kSimdPrefix".as_ptr(),
        ATOMIC_PREFIX => c"kAtomicPrefix".as_ptr(),
        _ => c"Unknown prefix".as_ptr(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitFunctionDis {
    pub base: WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
    pub names: *mut MjsunitNamesProvider,
    pub indentation: Indentation,
    pub current_opcode: WasmOpcode,
}

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::destroy_full_validation_tag_function_body(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        func_index: u32,
        detected: *mut WasmDetectedFeatures,
        sig: *const FunctionSig,
        start: *const u8,
        end: *const u8,
        offset: u32,
        mjsunit_names: *mut MjsunitNamesProvider,
        indentation: Indentation,
    ) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, zone, module, WasmEnabledFeatures::all(), detected, sig, start, end, offset);
        (*this).base.base.vptr = rt::table!(MJSUNIT_FUNCTION_DIS_VTABLE);
        (*this).names = mjsunit_names;
        (*this).indentation = indentation;
    }

    #[inline]
    pub unsafe fn print_prefixed_opcode(this: *mut Self, out: *mut StringBuilder, prefix: WasmOpcode) -> WasmOpcode {
        let mut prefixed = Decoder::read_u32v::<*const i8, FullValidationTag>(
            this as *mut Decoder,
            (*this).base.base.pc.add(1),
            c"LEB32".as_ptr(),
        )
        .first;
        if Decoder::failed(this as *const Decoder) {
            string_builder::shl(string_builder::shl(out, prefix_name(prefix)), c", ".as_ptr());
            return prefix;
        }
        let shift: i32 = if prefixed > 0xFF { 12 } else { 8 };
        let opcode: WasmOpcode = ((prefix as i32) << shift) as u32 | prefixed;
        if prefixed <= 0x7F {
            if opcode != EXPR_S128_CONST {
                string_builder::shl(string_builder::shl(out, prefix_name(prefix)), c", ".as_ptr());
                string_builder::shl(string_builder::shl(out, raw_opcode_name(opcode)), c",".as_ptr());
            }
            if opcode == EXPR_ATOMIC_FENCE {
                // Unused zero-byte.
                string_builder::shl(out, c" 0,".as_ptr());
            }
        } else if prefix == SIMD_PREFIX {
            if prefixed > 0xFF {
                string_builder::shl(
                    string_builder::shl(
                        string_builder::shl(out, c"kSimdPrefix, ...".as_ptr()),
                        raw_opcode_name(opcode),
                    ),
                    c",".as_ptr(),
                );
            } else {
                string_builder::shl(
                    string_builder::shl(string_builder::shl(out, c"...SimdInstr(".as_ptr()), raw_opcode_name(opcode)),
                    c"),".as_ptr(),
                );
            }
        } else if prefix == GC_PREFIX {
            string_builder::shl(
                string_builder::shl(string_builder::shl(out, c"...GCInstr(".as_ptr()), raw_opcode_name(opcode)),
                c"),".as_ptr(),
            );
        } else {
            // Invalid module.
            string_builder::shl(
                shl_i8(
                    shl_i8(
                        string_builder::shl(out, c"0x".as_ptr()),
                        *(HEX_CHARS.p() as *const i8).offset((prefix as i32 >> 4) as isize),
                    ),
                    *(HEX_CHARS.p() as *const i8).offset((prefix & 0xF) as i32 as isize),
                ),
                c", ".as_ptr(),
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
                            string_builder::shl(out, c"0x".as_ptr()),
                            *(HEX_CHARS.p() as *const i8).offset((chunk >> 4) as isize),
                        ),
                        *(HEX_CHARS.p() as *const i8).offset((chunk & 0xF) as isize),
                    ),
                    c", ".as_ptr(),
                );
            }
        }
        opcode
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut MjsunitNamesProvider { (*this).names }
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
    unsafe fn destroy(this: *mut MjsunitFunctionDis) { MjsunitFunctionDis::destroy(this) }
}

pub static MJSUNIT_FUNCTION_DIS_VTABLE: rt::Const<(rt::VTable<MjsunitFunctionDisVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MjsunitFunctionDisVtable {
            destroy: MjsunitFunctionDis::destroy,
            delete: |p0| unsafe {
                MjsunitFunctionDis::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
        },
    },));

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn write_mjsunit(this: *mut Self, out: *mut MultiLineStringBuilder) {
        if !Decoder::more(this as *const Decoder) {
            string_builder::shl(
                out as *mut StringBuilder,
                c".addBodyWithEnd([]);  // Invalid: missing kExprEnd.".as_ptr(),
            );
            return;
        }
        if (*this).base.base.end == (*this).base.base.pc.add(1) && *(*this).base.base.pc == EXPR_END as u8 {
            string_builder::shl(out as *mut StringBuilder, c".addBody([]);".as_ptr());
            return;
        }
        // Emit the locals.
        let locals_length = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_locals(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*this).base.base.pc,
        );
        if Decoder::failed(this as *const Decoder) {
            string_builder::shl(out as *mut StringBuilder, c"// Failed to decode locals\n".as_ptr());
            return;
        }
        let num_params = FunctionSig::parameter_count((*this).base.sig) as u32;
        if (*this).base.num_locals > num_params {
            let mut pos = num_params;
            let mut count: u32 = 1;
            while pos < (*this).base.num_locals {
                let type_ = *(*this).base.local_types.offset(pos as isize);
                while pos.wrapping_add(count) < (*this).base.num_locals
                    && (*(*this).base.local_types.offset(pos.wrapping_add(count) as isize)).eq(type_)
                {
                    count = count.wrapping_add(1);
                }
                if pos > num_params {
                    wasm_disassembler_impl::shl(out as *mut StringBuilder, (*this).indentation);
                }
                string_builder::shl(out as *mut StringBuilder, c".addLocals(".as_ptr());
                MjsunitNamesProvider::print_value_type(
                    Self::names(this),
                    out as *mut StringBuilder,
                    type_,
                    OutputContext::EmitObjects,
                );
                string_builder::shl(
                    shl_u32(string_builder::shl(out as *mut StringBuilder, c", ".as_ptr()), count),
                    c")  // ".as_ptr(),
                );
                MjsunitNamesProvider::print_local_name(Self::names(this), out as *mut StringBuilder, pos);
                if count > 1 {
                    string_builder::shl(out as *mut StringBuilder, c" - ".as_ptr());
                    MjsunitNamesProvider::print_local_name(
                        Self::names(this),
                        out as *mut StringBuilder,
                        pos.wrapping_add(count).wrapping_sub(1),
                    );
                }
                MultiLineStringBuilder::next_line(out, 0);
                pos = pos.wrapping_add(count);
                count = 1;
            }
            wasm_disassembler_impl::shl(out as *mut StringBuilder, (*this).indentation);
        }
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        // Emit the function body.
        string_builder::shl(out as *mut StringBuilder, c".addBody([".as_ptr());
        MultiLineStringBuilder::next_line(out, 0);
        Indentation::increase(&raw mut (*this).indentation);
        let base_indentation = Indentation::current(&raw mut (*this).indentation);
        while (*this).base.base.pc < (*this).base.base.end && Decoder::ok(this as *const Decoder) {
            let mut opcode = *(*this).base.base.pc as WasmOpcode;
            if WasmOpcodes::is_prefix_opcode(opcode) {
                wasm_disassembler_impl::shl(out as *mut StringBuilder, (*this).indentation);
                opcode = Self::print_prefixed_opcode(this, out as *mut StringBuilder, opcode);
            } else {
                let mut decrease_indentation = false;
                let mut increase_indentation_after = false;
                let mut bailout = false;
                let mut print_instruction = true;
                match opcode {
                    EXPR_END => {
                        // Don't print the final "end", it's implicit in {addBody()}.
                        if (*this).base.base.pc.add(1) == (*this).base.base.end {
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
                if decrease_indentation && Indentation::current(&raw mut (*this).indentation) > base_indentation {
                    Indentation::decrease(&raw mut (*this).indentation);
                }
                if bailout {
                    break;
                }
                wasm_disassembler_impl::shl(out as *mut StringBuilder, (*this).indentation);
                if print_instruction {
                    string_builder::shl(
                        string_builder::shl(out as *mut StringBuilder, raw_opcode_name(opcode)),
                        c",".as_ptr(),
                    );
                }
                if increase_indentation_after {
                    Indentation::increase(&raw mut (*this).indentation);
                }
            }
            (*this).current_opcode = opcode;
            let v = Self::print_mjsunit_immediates_and_get_length(this, out as *mut StringBuilder);
            (*this).base.base.pc = (*this).base.base.pc.offset(v as isize);
            MultiLineStringBuilder::next_line(out, 0);
        }
        Indentation::decrease(&raw mut (*this).indentation);
        string_builder::shl(
            wasm_disassembler_impl::shl(out as *mut StringBuilder, (*this).indentation),
            c"]);".as_ptr(),
        );
        MultiLineStringBuilder::next_line(out, 0);
    }
}

#[inline]
pub unsafe fn print_f32_const(out: *mut StringBuilder, imm: *mut ImmF32Immediate) {
    let mut bits = bit_cast::<f32, u32>(&raw const (*imm).value);
    if bits == 0x80000000 {
        string_builder::shl(out, c"wasmF32Const(-0)".as_ptr());
        return;
    }
    if isnan((*imm).value) {
        string_builder::shl(out, c"[kExprF32Const".as_ptr());
        for _ in 0..4i32 {
            let chunk = bits & 0xFF;
            bits >>= 8;
            shl_i8(
                shl_i8(
                    string_builder::shl(out, c", 0x".as_ptr()),
                    *(HEX_CHARS.p() as *const i8).offset((chunk >> 4) as isize),
                ),
                *(HEX_CHARS.p() as *const i8).offset((chunk & 0xF) as isize),
            );
        }
        string_builder::shl(out, c"]".as_ptr());
        return;
    }
    rt::local!(buffer, [i8; 100]);
    let str_ = double_to_string_view((*imm).value as f64, array_vector::<i8, 100>(buffer));
    string_builder::shl(shl_string_view(string_builder::shl(out, c"wasmF32Const(".as_ptr()), str_), c")".as_ptr());
}

#[inline]
pub unsafe fn print_f64_const(out: *mut StringBuilder, imm: *mut ImmF64Immediate) {
    let mut bits = bit_cast::<f64, usize>(&raw const (*imm).value);
    if bits == bit_cast::<f64, usize>(&-0.0) {
        string_builder::shl(out, c"wasmF64Const(-0)".as_ptr());
        return;
    }
    if isnan_f64((*imm).value) {
        string_builder::shl(out, c"[kExprF64Const".as_ptr());
        for _ in 0..8i32 {
            let chunk = (bits & 0xFF) as u32;
            bits >>= 8;
            shl_i8(
                shl_i8(
                    string_builder::shl(out, c", 0x".as_ptr()),
                    *(HEX_CHARS.p() as *const i8).offset((chunk >> 4) as isize),
                ),
                *(HEX_CHARS.p() as *const i8).offset((chunk & 0xF) as isize),
            );
        }
        string_builder::shl(out, c"]".as_ptr());
        return;
    }
    rt::local!(buffer, [i8; 100]);
    let str_ = double_to_string_view((*imm).value, array_vector::<i8, 100>(buffer));
    string_builder::shl(shl_string_view(string_builder::shl(out, c"wasmF64Const(".as_ptr()), str_), c")".as_ptr());
}

#[inline]
pub unsafe fn print_i64_const(out: *mut StringBuilder, imm: *mut ImmI64Immediate) {
    string_builder::shl(out, c"wasmI64Const(".as_ptr());
    if (*imm).value >= 0 {
        shl_usize(out, (*imm).value as usize);
    } else {
        shl_usize(string_builder::shl(out, c"-".as_ptr()), (!((*imm).value as usize)).wrapping_add(1));
    }
    string_builder::shl(out, c"n)".as_ptr()); // `n` to make it a BigInt literal.
}

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn decode_global_initializer(this: *mut Self, out: *mut StringBuilder) {
        // Special: Pretty-print simple constants (that aren't handled by the
        // i32 special case at the caller).
        let length = rt::ptr_diff((*this).base.base.end, (*this).base.base.pc) as u32;
        if *(*this).base.base.end.sub(1) as i32 == EXPR_END as i32 {
            if *(*this).base.base.pc as i32 == EXPR_F32_CONST as i32 && length == 6 {
                let mut imm =
                    ImmF32Immediate::new_full_validation_tag(this as *mut Decoder, (*this).base.base.pc.add(1));
                print_f32_const(out, &raw mut imm);
                return;
            }
            if *(*this).base.base.pc as i32 == EXPR_F64_CONST as i32 && length == 10 {
                let mut imm =
                    ImmF64Immediate::new_full_validation_tag(this as *mut Decoder, (*this).base.base.pc.add(1));
                print_f64_const(out, &raw mut imm);
                return;
            }
            if *(*this).base.base.pc as i32 == EXPR_I64_CONST as i32 {
                let mut imm =
                    ImmI64Immediate::new_full_validation_tag(this as *mut Decoder, (*this).base.base.pc.add(1));
                if length == 2u32.wrapping_add(imm.length) {
                    print_i64_const(out, &raw mut imm);
                    return;
                }
            }
        }
        // Regular path.
        string_builder::shl(out, c"[".as_ptr());
        let old_cursor = StringBuilder::cursor(out);
        while (*this).base.base.pc < (*this).base.base.end && Decoder::ok(this as *const Decoder) {
            let mut opcode = *(*this).base.base.pc as WasmOpcode;
            if WasmOpcodes::is_prefix_opcode(opcode) {
                opcode = Self::print_prefixed_opcode(this, out, opcode);
            } else {
                // Don't print the final "end".
                if opcode == EXPR_END && (*this).base.base.pc.add(1) == (*this).base.base.end {
                    break;
                }
                // Constants will decide whether to print the instruction.
                if opcode != EXPR_I32_CONST
                    && opcode != EXPR_I64_CONST
                    && opcode != EXPR_F32_CONST
                    && opcode != EXPR_F64_CONST
                {
                    string_builder::shl(string_builder::shl(out, raw_opcode_name(opcode)), c",".as_ptr());
                }
            }
            (*this).current_opcode = opcode;
            let v = Self::print_mjsunit_immediates_and_get_length(this, out);
            (*this).base.base.pc = (*this).base.base.pc.offset(v as isize);
        }
        if StringBuilder::cursor(out) != old_cursor {
            // If anything was written, then it ends with a comma. Erase that to
            // replace it with ']' for conciseness.
            StringBuilder::backspace(out);
        }
        string_builder::shl(out, c"]".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitImmediatesPrinter {
    pub out: *mut StringBuilder,
    pub owner: *mut MjsunitFunctionDis,
}

impl MjsunitImmediatesPrinter {
    #[inline]
    pub unsafe fn new(out: *mut StringBuilder, owner: *mut MjsunitFunctionDis) -> Self { Self { out, owner } }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut MjsunitNamesProvider { (*(*this).owner).names }

    #[inline]
    pub unsafe fn print_signature(this: *mut Self, sig_index: ModuleTypeIndex) {
        string_builder::shl((*this).out, c" ".as_ptr());
        if WasmModule::has_signature((*(*this).owner).base.module, sig_index) {
            MjsunitNamesProvider::print_sig_type(
                Self::names(this),
                (*this).out,
                sig_index,
                OutputContext::EmitWireBytes,
            );
        } else {
            string_builder::shl(shl_module_type_index((*this).out, sig_index), c" /* invalid signature */".as_ptr());
        }
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn block_type(this: *mut Self, imm: *mut BlockTypeImmediate) {
        if FunctionSig::all(&raw const (*imm).sig).begin().is_null() {
            Self::print_signature(this, (*imm).sig_index);
        } else if FunctionSig::return_count(&raw const (*imm).sig) == 0 {
            string_builder::shl((*this).out, c" kWasmVoid,".as_ptr());
        } else {
            string_builder::shl((*this).out, c" ".as_ptr());
            MjsunitNamesProvider::print_value_type(
                Self::names(this),
                (*this).out,
                FunctionSig::get_return(&raw const (*imm).sig, 0),
                OutputContext::EmitWireBytes,
            );
            string_builder::shl((*this).out, c",".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn heap_type(this: *mut Self, type_: HeapType) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_heap_type(Self::names(this), (*this).out, type_, OutputContext::EmitWireBytes);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn heap_type_heap_type_immediate(this: *mut Self, imm: HeapTypeImmediate) {
        Self::heap_type(this, imm.type_);
    }

    #[inline]
    pub unsafe fn value_type(this: *mut Self, type_: ValueType) {
        if (*(*this).owner).current_opcode == EXPR_BR_ON_CAST
            || (*(*this).owner).current_opcode == EXPR_BR_ON_CAST_FAIL
            || (*(*this).owner).current_opcode == EXPR_BR_ON_CAST_DESC_EQ
            || (*(*this).owner).current_opcode == EXPR_BR_ON_CAST_DESC_EQ_FAIL
        {
            // We somewhat incorrectly use the {ValueType} callback rather than
            // {HeapType()} for br_on_cast[_desc][_fail], because that's convenient
            // for disassembling to the text format. For module builder output,
            // fix that hack here, by dispatching back to {HeapType()}.
            Self::heap_type(this, type_.heap_type());
            return;
        }
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_value_type(Self::names(this), (*this).out, type_, OutputContext::EmitWireBytes);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn br_on_cast_flags(this: *mut Self, flags: *mut BrOnCastImmediate) {
        string_builder::shl((*this).out, c" 0b".as_ptr());
        string_builder::shl(
            (*this).out,
            if ((*flags).raw_value & 2) != 0 { rt::literal(b"1\0") } else { rt::literal(b"0\0") } as *const i8,
        );
        string_builder::shl(
            (*this).out,
            if ((*flags).raw_value & 1) != 0 { rt::literal(b"1\0") } else { rt::literal(b"0\0") } as *const i8,
        );
        string_builder::shl(
            string_builder::shl(
                string_builder::shl(
                    string_builder::shl(
                        string_builder::shl((*this).out, c" /* ".as_ptr()),
                        if (*flags).flags.src_is_null { rt::EMPTY.as_ptr() } else { c"non-".as_ptr() },
                    ),
                    c"nullable -> ".as_ptr(),
                ),
                if (*flags).flags.res_is_null { rt::EMPTY.as_ptr() } else { c"non-".as_ptr() },
            ),
            c"nullable */,".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn branch_depth(this: *mut Self, imm: BranchDepthImmediate) {
        Self::write_unsigned_leb(this, imm.depth);
    }

    #[inline]
    pub unsafe fn branch_table(this: *mut Self, imm: *mut BranchTableImmediate) {
        Self::write_unsigned_leb(this, (*imm).table_count);
        let mut pc = (*imm).table;
        // i == table_count is the default case.
        let mut i: u32 = 0;
        while i <= (*imm).table_count {
            let pair { first: target, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"LEB32".as_ptr(),
            );
            pc = pc.offset(length as isize);
            Self::write_unsigned_leb(this, target);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn try_table(this: *mut Self, imm: *mut BranchTableImmediate) {
        Self::write_unsigned_leb(this, (*imm).table_count);
        Indentation::increase(&raw mut (*(*this).owner).indentation);
        Indentation::increase(&raw mut (*(*this).owner).indentation);
        let mut pc = (*imm).table;
        let mut i: u32 = 0;
        while i < (*imm).table_count {
            wasm_disassembler_impl::shl(string_builder::shl((*this).out, c"\n".as_ptr()), (*(*this).owner).indentation);
            let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"expected 1 byte".as_ptr(),
            );
            pc = pc.add(1);
            match kind {
                CATCH => {
                    string_builder::shl((*this).out, c"kCatchNoRef, ".as_ptr());
                }
                CATCH_REF => {
                    string_builder::shl((*this).out, c"kCatchRef, ".as_ptr());
                }
                CATCH_ALL => {
                    string_builder::shl((*this).out, c"kCatchAllNoRef, ".as_ptr());
                }
                CATCH_ALL_REF => {
                    string_builder::shl((*this).out, c"kCatchAllRef, ".as_ptr());
                }
                _ => {
                    shl_i32((*this).out, kind as i32);
                }
            }
            if kind == CATCH || kind == CATCH_REF {
                let pair { first: tag, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    (*this).owner as *mut Decoder,
                    pc,
                    c"LEB32".as_ptr(),
                );
                pc = pc.offset(length as isize);
                MjsunitNamesProvider::print_tag_reference_leb(Self::names(this), (*this).out, tag);
                string_builder::shl((*this).out, c", ".as_ptr());
            }
            let pair { first: target, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"LEB32".as_ptr(),
            );
            pc = pc.offset(length as isize);
            string_builder::shl(shl_u32((*this).out, target), c",".as_ptr());
            i += 1;
        }
        Indentation::decrease(&raw mut (*(*this).owner).indentation);
        Indentation::decrease(&raw mut (*(*this).owner).indentation);
    }

    #[inline]
    pub unsafe fn effect_handler_table(this: *mut Self, imm: *mut EffectHandlerTableImmediate) {
        let mut pc = (*imm).base.table;
        Indentation::increase(&raw mut (*(*this).owner).indentation);
        Indentation::increase(&raw mut (*(*this).owner).indentation);
        let mut i: u32 = 0;
        while i < (*imm).base.table_count {
            wasm_disassembler_impl::shl(string_builder::shl((*this).out, c"\n".as_ptr()), (*(*this).owner).indentation);
            let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"expected 1 byte".as_ptr(),
            );
            pc = pc.add(1);
            if kind == ON_SUSPEND {
                string_builder::shl((*this).out, c"kOnSuspend, ".as_ptr());
                let pair { first: tag, second: taglength } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    (*this).owner as *mut Decoder,
                    pc,
                    c"LEB32".as_ptr(),
                );
                pc = pc.offset(taglength as isize);
                MjsunitNamesProvider::print_tag_reference_leb(Self::names(this), (*this).out, tag);
                string_builder::shl((*this).out, c", ".as_ptr());
                let pair { first: target, second: label_length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    (*this).owner as *mut Decoder,
                    pc,
                    c"LEB32".as_ptr(),
                );
                pc = pc.offset(label_length as isize);
                string_builder::shl(shl_u32((*this).out, target), c",".as_ptr());
            } else {
                string_builder::shl((*this).out, c"kOnSwitch, ".as_ptr());
                let tag = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    (*this).owner as *mut Decoder,
                    pc,
                    c"LEB32".as_ptr(),
                )
                .first;
                MjsunitNamesProvider::print_tag_reference_leb(Self::names(this), (*this).out, tag);
                string_builder::shl((*this).out, c", ".as_ptr());
            }
            i += 1;
        }
        Indentation::decrease(&raw mut (*(*this).owner).indentation);
        Indentation::decrease(&raw mut (*(*this).owner).indentation);
    }

    #[inline]
    pub unsafe fn call_indirect(this: *mut Self, imm: *mut CallIndirectImmediate) {
        Self::print_signature(this, (*imm).sig_imm.base.index);
        Self::table_index(this, &raw mut (*imm).table_imm);
    }

    #[inline]
    pub unsafe fn select_type(this: *mut Self, imm: *mut SelectTypeImmediate) {
        string_builder::shl((*this).out, c" 1, ".as_ptr()); // One type.
        MjsunitNamesProvider::print_value_type(
            Self::names(this),
            (*this).out,
            (*imm).type_,
            OutputContext::EmitWireBytes,
        );
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn memory_access(this: *mut Self, imm: *mut MemoryAccessImmediate) {
        let is_prefixed = WasmOpcodes::extract_prefix((*(*this).owner).current_opcode) != 0;
        let imm_pc =
            Decoder::pc((*this).owner as *const Decoder).offset(if is_prefixed { 2i32 } else { 1i32 } as isize);
        let raw_flags = Decoder::read_u32v::<*const i8, FullValidationTag>(
            (*this).owner as *mut Decoder,
            imm_pc,
            c"LEB32".as_ptr(),
        )
        .first;
        Self::write_unsigned_leb(this, raw_flags);
        if (raw_flags & 0x40) != 0 {
            Self::write_unsigned_leb(this, (*imm).mem_index);
        }
        if (raw_flags & 0x20) != 0 {
            if (*imm).memory_order == atomic_memory_order::ACQ_REL {
                if WasmOpcodes::is_atomic_rmw_opcode((*(*this).owner).current_opcode) {
                    string_builder::shl((*this).out, c" kAtomicAcqRel + (kAtomicAcqRel << 4),".as_ptr());
                } else {
                    string_builder::shl((*this).out, c" kAtomicAcqRel,".as_ptr());
                }
            } else if (*imm).memory_order == atomic_memory_order::SEQ_CST {
                if WasmOpcodes::is_atomic_rmw_opcode((*(*this).owner).current_opcode) {
                    string_builder::shl((*this).out, c" kAtomicSeqCst + (kAtomicSeqCst << 4),".as_ptr());
                } else {
                    string_builder::shl((*this).out, c" kAtomicSeqCst,".as_ptr());
                }
            } else {
                string_builder::shl(
                    shl_i32(string_builder::shl((*this).out, c" /* INVALID */ ".as_ptr()), (*imm).memory_order as i32),
                    c",".as_ptr(),
                );
            }
        }
        if ((*imm).mem_index as usize)
            < vector::<WasmMemory, allocator<WasmMemory>>::size(&raw const (*(*(*this).owner).base.module).memories)
            && WasmMemory::is_memory64(vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*(*(*this).owner).base.module).memories,
                (*imm).mem_index as usize,
            ))
        {
            Self::write_leb64(this, (*imm).offset);
        } else {
            Self::write_unsigned_leb(this, (*imm).offset as u32);
        }
    }

    #[inline]
    pub unsafe fn memory_order(this: *mut Self, memory_order: *const MemoryOrderImmediate) {
        match (*memory_order).order {
            atomic_memory_order::ACQ_REL => {
                string_builder::shl((*this).out, c" kAtomicAcqRel,".as_ptr());
                return;
            }
            atomic_memory_order::SEQ_CST => {
                string_builder::shl((*this).out, c" kAtomicSeqCst,".as_ptr());
                return;
            }
            _ => {}
        }
        shl_i8(
            shl_i32(string_builder::shl((*this).out, c" /* INVALID */ ".as_ptr()), (*memory_order).order as i32),
            b',' as i8,
        );
    }

    #[inline]
    pub unsafe fn simd_lane(this: *mut Self, imm: *mut SimdLaneImmediate) {
        string_builder::shl(
            shl_i32(string_builder::shl((*this).out, c" ".as_ptr()), (*imm).lane as i32),
            c",".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn field(this: *mut Self, imm: *mut FieldImmediate) {
        Self::type_index(this, &raw mut (*imm).struct_imm.base);
        Self::write_unsigned_leb(this, (*imm).field_imm.index);
    }

    #[inline]
    pub unsafe fn length(this: *mut Self, imm: IndexImmediate) { Self::write_unsigned_leb(this, imm.index); }

    #[inline]
    pub unsafe fn tag_index(this: *mut Self, imm: *mut TagIndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_tag_reference_leb(Self::names(this), (*this).out, (*imm).base.index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn function_index(this: *mut Self, imm: *mut IndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_function_reference_leb(Self::names(this), (*this).out, (*imm).index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn type_index(this: *mut Self, imm: *mut TypeIndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_type_index(
            Self::names(this),
            (*this).out,
            (*imm).index,
            OutputContext::EmitWireBytes,
        );
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn local_index(this: *mut Self, imm: *mut IndexImmediate) {
        Self::write_unsigned_leb(this, (*imm).index);
        string_builder::shl((*this).out, c"  // ".as_ptr());
        MjsunitNamesProvider::print_local_name(Self::names(this), (*this).out, (*imm).index);
    }

    #[inline]
    pub unsafe fn global_index(this: *mut Self, imm: *mut IndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_global_reference_leb(Self::names(this), (*this).out, (*imm).index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn table_index(this: *mut Self, imm: *mut TableIndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_table_reference_leb(Self::names(this), (*this).out, (*imm).base.index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn memory_index(this: *mut Self, imm: *mut MemoryIndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_memory_reference_leb(Self::names(this), (*this).out, (*imm).base.index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn data_segment_index(this: *mut Self, imm: *mut IndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_data_segment_reference_leb(Self::names(this), (*this).out, (*imm).index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn elem_segment_index(this: *mut Self, imm: *mut IndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_element_segment_reference_leb(Self::names(this), (*this).out, (*imm).index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn i32_const(this: *mut Self, imm: *mut ImmI32Immediate) {
        if (*imm).value >= 0 && (*imm).value <= 0x3F {
            string_builder::shl(
                shl_i32(string_builder::shl((*this).out, c"kExprI32Const, ".as_ptr()), (*imm).value),
                c",".as_ptr(),
            );
        } else {
            string_builder::shl(
                shl_i32(string_builder::shl((*this).out, c"...wasmI32Const(".as_ptr()), (*imm).value),
                c"),".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn i64_const(this: *mut Self, imm: *mut ImmI64Immediate) {
        if (*imm).value >= 0 && (*imm).value <= 0x3F {
            shl_i8(
                shl_u32(string_builder::shl((*this).out, c"kExprI64Const, ".as_ptr()), (*imm).value as u32),
                b',' as i8,
            );
            return;
        }
        string_builder::shl((*this).out, c"...".as_ptr());
        print_i64_const((*this).out, imm);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn f32_const(this: *mut Self, imm: *mut ImmF32Immediate) {
        string_builder::shl((*this).out, c"...".as_ptr());
        print_f32_const((*this).out, imm);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn f64_const(this: *mut Self, imm: *mut ImmF64Immediate) {
        string_builder::shl((*this).out, c"...".as_ptr());
        print_f64_const((*this).out, imm);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn s128_const(this: *mut Self, imm: *mut Simd128Immediate) {
        if (*(*this).owner).current_opcode == EXPR_I8X16_SHUFFLE {
            for i in 0..16i32 {
                string_builder::shl(
                    shl_u32(
                        string_builder::shl((*this).out, c" ".as_ptr()),
                        *(&raw mut (*imm).value as *mut u8).offset(i as isize) as u32,
                    ),
                    c",".as_ptr(),
                );
            }
        } else {
            string_builder::shl((*this).out, c"...wasmS128Const([".as_ptr());
            for i in 0..16i32 {
                if i > 0 {
                    string_builder::shl((*this).out, c", ".as_ptr());
                }
                shl_u32((*this).out, *(&raw mut (*imm).value as *mut u8).offset(i as isize) as u32);
            }
            string_builder::shl((*this).out, c"]),".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn string_const(this: *mut Self, imm: *mut StringConstImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_string_literal_reference(Self::names(this), (*this).out, (*imm).index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn memory_init(this: *mut Self, imm: *mut MemoryInitImmediate) {
        Self::data_segment_index(this, &raw mut (*imm).data_segment);
        Self::write_unsigned_leb(this, (*imm).memory.base.index);
    }

    #[inline]
    pub unsafe fn memory_copy(this: *mut Self, imm: *mut MemoryCopyImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_memory_reference_leb(Self::names(this), (*this).out, (*imm).memory_dst.base.index);
        string_builder::shl((*this).out, c", ".as_ptr());
        MjsunitNamesProvider::print_memory_reference_leb(Self::names(this), (*this).out, (*imm).memory_src.base.index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn table_init(this: *mut Self, imm: *mut TableInitImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_element_segment_reference_leb(
            Self::names(this),
            (*this).out,
            (*imm).element_segment.index,
        );
        string_builder::shl((*this).out, c", ".as_ptr());
        MjsunitNamesProvider::print_table_reference_leb(Self::names(this), (*this).out, (*imm).table.base.index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn table_copy(this: *mut Self, imm: *mut TableCopyImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_table_reference_leb(Self::names(this), (*this).out, (*imm).table_dst.base.index);
        string_builder::shl((*this).out, c", ".as_ptr());
        MjsunitNamesProvider::print_table_reference_leb(Self::names(this), (*this).out, (*imm).table_src.base.index);
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn array_copy(this: *mut Self, dst: *mut TypeIndexImmediate, src: *mut TypeIndexImmediate) {
        string_builder::shl((*this).out, c" ".as_ptr());
        MjsunitNamesProvider::print_type_index(
            Self::names(this),
            (*this).out,
            (*dst).index,
            OutputContext::EmitWireBytes,
        );
        string_builder::shl((*this).out, c", ".as_ptr());
        MjsunitNamesProvider::print_type_index(
            Self::names(this),
            (*this).out,
            (*src).index,
            OutputContext::EmitWireBytes,
        );
        string_builder::shl((*this).out, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn write_unsigned_leb(this: *mut Self, value: u32) {
        if value < 128 {
            string_builder::shl(shl_u32(string_builder::shl((*this).out, c" ".as_ptr()), value), c",".as_ptr());
        } else {
            string_builder::shl(
                shl_u32(string_builder::shl((*this).out, c" ...wasmUnsignedLeb(".as_ptr()), value),
                c"),".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn write_leb64(this: *mut Self, value: usize) {
        if value < 128 {
            string_builder::shl(shl_usize(string_builder::shl((*this).out, c" ".as_ptr()), value), c",".as_ptr());
        } else {
            // TODO(jkummerow): Technically we should use an unsigned version,
            // but the module builder doesn't offer one yet.
            string_builder::shl(
                shl_usize(string_builder::shl((*this).out, c" ...wasmSignedLeb64(".as_ptr()), value),
                c"n),".as_ptr(),
            );
        }
    }
}

impl MjsunitFunctionDis {
    /// For opcodes that produce constants (such as `EXPR_I32_CONST`), this prints
    /// more than just the immediate: it also decides whether to use
    /// "kExprI32Const, 0," or "...wasmI32Const(1234567)".
    #[inline]
    pub unsafe fn print_mjsunit_immediates_and_get_length(this: *mut Self, out: *mut StringBuilder) -> u32 {
        let mut imm_printer = MjsunitImmediatesPrinter::new(out, this);
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_full_validation_tag_mjsunit_immediates_printer(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc, &raw mut imm_printer)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitModuleDis {
    pub out: *mut MultiLineStringBuilder,
    pub module: *const WasmModule,
    pub names_provider: *mut NamesProvider,
    pub mjsunit_names: MjsunitNamesProvider,
    pub offsets: OffsetsProvider,
    pub wire_bytes: ModuleWireBytes,
    pub zone: Zone,
    pub has_error: bool,
}

impl MjsunitModuleDis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Zone::destroy(&raw mut (*this).zone);
        OffsetsProvider::destroy(&raw mut (*this).offsets);
        MjsunitNamesProvider::destroy(&raw mut (*this).mjsunit_names);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        module: *const WasmModule,
        names: *mut NamesProvider,
        wire_bytes: ModuleWireBytes,
        allocator: *mut AccountingAllocator,
        has_error: bool,
    ) {
        (*this).out = out;
        (*this).module = module;
        (*this).names_provider = names;
        MjsunitNamesProvider::construct(&raw mut (*this).mjsunit_names, module, wire_bytes);
        OffsetsProvider::construct(&raw mut (*this).offsets);
        (*this).wire_bytes = wire_bytes;
        Zone::construct(&raw mut (*this).zone, allocator, c"disassembler".as_ptr());
        (*this).has_error = has_error;
        OffsetsProvider::collect_offsets(&raw mut (*this).offsets, module, wire_bytes.module_bytes());
    }

    #[inline]
    pub unsafe fn print_module(this: *mut Self, extra_flags: string_view, emit_call_main: bool) {
        tzset();
        let current_time = time(std::ptr::null_mut::<isize>());
        let mut current_localtime = rt::room!(tm);
        localtime_r(&raw const current_time, &raw mut current_localtime);
        let year: i32 = 1900i32.wrapping_add(current_localtime.tm_year);
        // TODO(jkummerow): It would be neat to dynamically detect additional
        // necessary --wasm-foo feature flags and add them.
        // That requires decoding/validating functions before getting here though.
        string_builder::shl(shl_string_view(string_builder::shl(shl_i32(string_builder::shl((*this).out as *mut StringBuilder, c"// Copyright ".as_ptr()), year), c" the V8 project authors. All rights reserved.\n// Use of this source code is governed by a BSD-style license that can be\n// found in the LICENSE file.\n\n// Flags: --experimental-fuzzing --wasm-staging".as_ptr()), extra_flags), c"\n\nd8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');\n\nconst builder = new WasmModuleBuilder();".as_ptr());
        MultiLineStringBuilder::next_line((*this).out, 0);
        // Module name, if present.
        if (*(*this).module).name.is_set() {
            string_builder::shl((*this).out as *mut StringBuilder, c"builder.setName('".as_ptr());
            Self::print_name(this, (*(*this).module).name);
            string_builder::shl((*this).out as *mut StringBuilder, c"');".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
        }
        // Types.
        // TODO(14616): Support shared types.

        // Support self-referential and mutually-recursive types.
        rt::scoped!(
            NeededAt,
            needed_at = NeededAt::new(vector::<TypeDefinition, allocator<TypeDefinition>>::size(
                &raw const (*(*this).module).types
            ))
        );
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*(*this).module).types)
        {
            let type_ = vector::<TypeDefinition, allocator<TypeDefinition>>::index(
                &raw const (*(*this).module).types,
                i as usize,
            );
            if TypeDefinition::has_descriptor(type_) {
                NeededAt::record(&raw mut needed_at, (*type_).descriptor, i);
            }
            if TypeDefinition::is_descriptor(type_) {
                NeededAt::record(&raw mut needed_at, (*type_).describes, i);
            }
            if !(*type_).supertype.eq(NO_SUPER_TYPE) {
                NeededAt::record(&raw mut needed_at, (*type_).supertype, i);
            }
            if WasmModule::has_struct((*this).module, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let struct_type = *(*type_).struct_type();
                let mut fi: u32 = 0;
                while fi < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
                    NeededAt::record_value_type(&raw mut needed_at, StructType::field(struct_type, fi), i);
                    fi += 1;
                }
            } else if WasmModule::has_array((*this).module, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                NeededAt::record_value_type(&raw mut needed_at, (**(*type_).array_type()).element_type(), i);
            } else if WasmModule::has_signature((*this).module, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let sig = (*type_).function_sig;
                let mut pi: usize = 0;
                while pi < FunctionSig::parameter_count(sig) {
                    NeededAt::record_value_type(&raw mut needed_at, FunctionSig::get_param(sig, pi), i);
                    pi += 1;
                }
                let mut ri: usize = 0;
                while ri < FunctionSig::return_count(sig) {
                    NeededAt::record_value_type(&raw mut needed_at, FunctionSig::get_return(sig, ri), i);
                    ri += 1;
                }
            } else {
                NeededAt::record(&raw mut needed_at, (**(*type_).cont_type()).contfun_typeindex(), i);
            }
            i = i.wrapping_add(1);
        }
        let mut recgroup_index: u32 = 0;
        let mut recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets, recgroup_index);
        recgroup_index = recgroup_index.wrapping_add(1);
        let mut in_explicit_recgroup = false;
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*(*this).module).types)
        {
            while i == recgroup.start_type_index {
                string_builder::shl((*this).out as *mut StringBuilder, c"builder.startRecGroup();".as_ptr());
                MultiLineStringBuilder::next_line((*this).out, 0);
                if recgroup.end_type_index == i {
                    // Empty recgroup.
                    string_builder::shl((*this).out as *mut StringBuilder, c"builder.endRecGroup();".as_ptr());
                    MultiLineStringBuilder::next_line((*this).out, 0);
                    recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets, recgroup_index);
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
                if NeededAt::index(&raw mut needed_at, pre) == i {
                    string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
                    MjsunitNamesProvider::print_type_variable_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        ModuleTypeIndex { base: TypeIndex { index: pre } },
                    );
                    if pre == i {
                        string_builder::shl((*this).out as *mut StringBuilder, c" = builder.nextTypeIndex();".as_ptr());
                    } else {
                        string_builder::shl(
                            shl_u32(
                                string_builder::shl(
                                    (*this).out as *mut StringBuilder,
                                    c" = builder.nextTypeIndex() + ".as_ptr(),
                                ),
                                pre.wrapping_sub(i),
                            ),
                            c";".as_ptr(),
                        );
                    }
                    MultiLineStringBuilder::next_line((*this).out, 0);
                }
            }
            let type_ = vector::<TypeDefinition, allocator<TypeDefinition>>::index(
                &raw const (*(*this).module).types,
                i as usize,
            );
            let supertype = (*type_).supertype;
            let is_final = (*type_).is_final;
            let is_shared = (*type_).is_shared;
            if NeededAt::index(&raw mut needed_at, i) > i {
                string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
                MjsunitNamesProvider::print_type_variable_name(
                    Self::names(this),
                    (*this).out as *mut StringBuilder,
                    ModuleTypeIndex { base: TypeIndex { index: i } },
                );
                string_builder::shl((*this).out as *mut StringBuilder, c" = ".as_ptr());
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c"/* ".as_ptr());
                MjsunitNamesProvider::print_type_variable_name(
                    Self::names(this),
                    (*this).out as *mut StringBuilder,
                    ModuleTypeIndex { base: TypeIndex { index: i } },
                );
                string_builder::shl((*this).out as *mut StringBuilder, c" */ ".as_ptr());
            }
            if WasmModule::has_struct((*this).module, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let struct_type = *(*type_).struct_type();
                string_builder::shl((*this).out as *mut StringBuilder, c"builder.addStruct({fields: [".as_ptr());
                let mut fi: u32 = 0;
                while fi < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
                    if fi > 0 {
                        string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                    }
                    string_builder::shl((*this).out as *mut StringBuilder, c"makeField(".as_ptr());
                    MjsunitNamesProvider::print_value_type(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        StructType::field(struct_type, fi),
                        OutputContext::EmitObjects,
                    );
                    string_builder::shl(
                        string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr()),
                        if StructTypeBase::mutability(struct_type as *const StructTypeBase, fi) {
                            c"true".as_ptr()
                        } else {
                            c"false".as_ptr()
                        },
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c")".as_ptr());
                    fi += 1;
                }
                string_builder::shl((*this).out as *mut StringBuilder, c"]".as_ptr());
                if !supertype.eq(NO_SUPER_TYPE) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", supertype: ".as_ptr());
                    MjsunitNamesProvider::print_type_variable_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        supertype,
                    );
                }
                if is_final {
                    string_builder::shl((*this).out as *mut StringBuilder, c", final: true".as_ptr());
                }
                if *SharedFlag::to_bool(&raw const is_shared) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", shared: true".as_ptr());
                }
                if TypeDefinition::has_descriptor(type_) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", descriptor: ".as_ptr());
                    MjsunitNamesProvider::print_type_variable_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*type_).descriptor,
                    );
                }
                if TypeDefinition::is_descriptor(type_) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", describes: ".as_ptr());
                    MjsunitNamesProvider::print_type_variable_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*type_).describes,
                    );
                }
                string_builder::shl((*this).out as *mut StringBuilder, c"});".as_ptr());
                MultiLineStringBuilder::next_line((*this).out, 0);
            } else if WasmModule::has_array((*this).module, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let array_type = *(*vector::<TypeDefinition, allocator<TypeDefinition>>::index(
                    &raw const (*(*this).module).types,
                    i as usize,
                ))
                .array_type();
                string_builder::shl((*this).out as *mut StringBuilder, c"builder.addArray(".as_ptr());
                MjsunitNamesProvider::print_value_type(
                    Self::names(this),
                    (*this).out as *mut StringBuilder,
                    (*array_type).element_type(),
                    OutputContext::EmitObjects,
                );
                let immutable = !(*array_type).base.mutability();
                if immutable || !supertype.eq(NO_SUPER_TYPE) || is_final || *SharedFlag::to_bool(&raw const is_shared) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", {".as_ptr());
                    let mut need_comma = false;
                    if immutable {
                        string_builder::shl((*this).out as *mut StringBuilder, c"mutable: false".as_ptr());
                        need_comma = true;
                    }
                    if !supertype.eq(NO_SUPER_TYPE) {
                        if need_comma {
                            string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                        }
                        string_builder::shl((*this).out as *mut StringBuilder, c"supertype: ".as_ptr());
                        MjsunitNamesProvider::print_type_index(
                            Self::names(this),
                            (*this).out as *mut StringBuilder,
                            supertype,
                            OutputContext::EmitObjects,
                        );
                        need_comma = true;
                    }
                    if is_final {
                        if need_comma {
                            string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                        }
                        string_builder::shl((*this).out as *mut StringBuilder, c"final: true".as_ptr());
                        need_comma = true;
                    }
                    if *SharedFlag::to_bool(&raw const is_shared) {
                        if need_comma {
                            string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                        }
                        string_builder::shl((*this).out as *mut StringBuilder, c"shared: true".as_ptr());
                        need_comma = true;
                    }
                    string_builder::shl((*this).out as *mut StringBuilder, c"}".as_ptr());
                }
                string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                MultiLineStringBuilder::next_line((*this).out, 0);
            } else {
                let sig = (*vector::<TypeDefinition, allocator<TypeDefinition>>::index(
                    &raw const (*(*this).module).types,
                    i as usize,
                ))
                .function_sig;
                string_builder::shl((*this).out as *mut StringBuilder, c"builder.addType(".as_ptr());
                MjsunitNamesProvider::print_make_signature(Self::names(this), (*this).out as *mut StringBuilder, sig);
                if !is_final || !supertype.eq(NO_SUPER_TYPE) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                    if !supertype.eq(NO_SUPER_TYPE) {
                        MjsunitNamesProvider::print_type_index(
                            Self::names(this),
                            (*this).out as *mut StringBuilder,
                            supertype,
                            OutputContext::EmitObjects,
                        );
                    } else {
                        string_builder::shl((*this).out as *mut StringBuilder, c"kNoSuperType".as_ptr());
                    }
                    if !is_final || *SharedFlag::to_bool(&raw const is_shared) {
                        string_builder::shl(
                            (*this).out as *mut StringBuilder,
                            if is_final { c", true".as_ptr() } else { c", false".as_ptr() },
                        );
                    }
                    if *SharedFlag::to_bool(&raw const is_shared) {
                        string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                MultiLineStringBuilder::next_line((*this).out, 0);
            }
            if in_explicit_recgroup && i == recgroup.end_type_index.wrapping_sub(1) {
                in_explicit_recgroup = false;
                string_builder::shl((*this).out as *mut StringBuilder, c"builder.endRecGroup();".as_ptr());
                MultiLineStringBuilder::next_line((*this).out, 0);
                recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets, recgroup_index);
                recgroup_index = recgroup_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        while OffsetsProviderRecGroup::valid(&raw mut recgroup) {
            // There could be empty recgroups at the end of the type section.
            string_builder::shl(
                (*this).out as *mut StringBuilder,
                c"builder.startRecgroup();\nbuilder.endRecGroup();".as_ptr(),
            );
            MultiLineStringBuilder::next_line((*this).out, 0);
            recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets, recgroup_index);
            recgroup_index = recgroup_index.wrapping_add(1);
        }
        // Imports.
        for imported in rt::each(
            vector::<WasmImport, allocator<WasmImport>>::begin(&raw const (*(*this).module).import_table).__i,
            vector::<WasmImport, allocator<WasmImport>>::end(&raw const (*(*this).module).import_table).__i,
        ) {
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            match (*imported).kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    MjsunitNamesProvider::print_function_variable_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*imported).index,
                    );
                    shl(
                        string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addImport('".as_ptr()),
                        Self::v(this, (*imported).module_name),
                    );
                    string_builder::shl(
                        shl(
                            string_builder::shl((*this).out as *mut StringBuilder, c"', '".as_ptr()),
                            Self::v(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    MjsunitNamesProvider::print_type_index(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                            &raw const (*(*this).module).functions,
                            (*imported).index as usize,
                        ))
                        .sig_index,
                        OutputContext::EmitObjects,
                    );
                    if (*imported).kind == EXTERNAL_EXACT_FUNCTION {
                        string_builder::shl((*this).out as *mut StringBuilder, c", kExternalExactFunction".as_ptr());
                    }
                }
                EXTERNAL_TABLE => {
                    MjsunitNamesProvider::print_table_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*imported).index,
                    );
                    shl(
                        string_builder::shl(
                            (*this).out as *mut StringBuilder,
                            c" = builder.addImportedTable('".as_ptr(),
                        ),
                        Self::v(this, (*imported).module_name),
                    );
                    string_builder::shl(
                        shl(
                            string_builder::shl((*this).out as *mut StringBuilder, c"', '".as_ptr()),
                            Self::v(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    let table = vector::<WasmTable, allocator<WasmTable>>::index(
                        &raw const (*(*this).module).tables,
                        (*imported).index as usize,
                    );
                    string_builder::shl(
                        shl_u32((*this).out as *mut StringBuilder, (*table).initial_size),
                        c", ".as_ptr(),
                    );
                    if (*table).has_maximum_size {
                        string_builder::shl(
                            shl_usize((*this).out as *mut StringBuilder, (*table).maximum_size),
                            c", ".as_ptr(),
                        );
                    } else {
                        string_builder::shl((*this).out as *mut StringBuilder, c"undefined, ".as_ptr());
                    }
                    MjsunitNamesProvider::print_value_type(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*table).type_,
                        OutputContext::EmitObjects,
                    );
                    string_builder::shl(
                        string_builder::shl((*this).out as *mut StringBuilder, c", /*shared*/ ".as_ptr()),
                        if *SharedFlag::to_bool(&raw const (*table).shared) {
                            c"true".as_ptr()
                        } else {
                            c"false".as_ptr()
                        },
                    );
                    if WasmTable::is_table64(table) {
                        string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                EXTERNAL_GLOBAL => {
                    MjsunitNamesProvider::print_global_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*imported).index,
                    );
                    shl(
                        string_builder::shl(
                            (*this).out as *mut StringBuilder,
                            c" = builder.addImportedGlobal('".as_ptr(),
                        ),
                        Self::v(this, (*imported).module_name),
                    );
                    string_builder::shl(
                        shl(
                            string_builder::shl((*this).out as *mut StringBuilder, c"', '".as_ptr()),
                            Self::v(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    let global = vector::<WasmGlobal, allocator<WasmGlobal>>::index(
                        &raw const (*(*this).module).globals,
                        (*imported).index as usize,
                    );
                    MjsunitNamesProvider::print_value_type(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*global).type_,
                        OutputContext::EmitObjects,
                    );
                    if (*global).mutability || *SharedFlag::to_bool(&raw const (*global).shared) {
                        string_builder::shl(
                            string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr()),
                            if (*global).mutability { c"true".as_ptr() } else { c"false".as_ptr() },
                        );
                    }
                    if *SharedFlag::to_bool(&raw const (*global).shared) {
                        string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                EXTERNAL_MEMORY => {
                    MjsunitNamesProvider::print_memory_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*imported).index,
                    );
                    shl(
                        string_builder::shl(
                            (*this).out as *mut StringBuilder,
                            c" = builder.addImportedMemory('".as_ptr(),
                        ),
                        Self::v(this, (*imported).module_name),
                    );
                    string_builder::shl(
                        shl(
                            string_builder::shl((*this).out as *mut StringBuilder, c"', '".as_ptr()),
                            Self::v(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    let memory = vector::<WasmMemory, allocator<WasmMemory>>::index(
                        &raw const (*(*this).module).memories,
                        (*imported).index as usize,
                    );
                    string_builder::shl(
                        shl_u32((*this).out as *mut StringBuilder, (*memory).initial_pages),
                        c", ".as_ptr(),
                    );
                    if (*memory).has_maximum_pages {
                        string_builder::shl(
                            shl_usize((*this).out as *mut StringBuilder, (*memory).maximum_pages),
                            c", ".as_ptr(),
                        );
                    } else {
                        string_builder::shl((*this).out as *mut StringBuilder, c"undefined, ".as_ptr());
                    }
                    string_builder::shl(
                        (*this).out as *mut StringBuilder,
                        if *SharedFlag::to_bool(&raw const (*memory).is_shared) {
                            c"true".as_ptr()
                        } else {
                            c"false".as_ptr()
                        },
                    );
                    if WasmMemory::is_memory64(memory) {
                        string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                EXTERNAL_TAG => {
                    MjsunitNamesProvider::print_tag_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*imported).index,
                    );
                    shl(
                        string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addImportedTag('".as_ptr()),
                        Self::v(this, (*imported).module_name),
                    );
                    string_builder::shl(
                        shl(
                            string_builder::shl((*this).out as *mut StringBuilder, c"', '".as_ptr()),
                            Self::v(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    MjsunitNamesProvider::print_type_index(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*vector::<WasmTag, allocator<WasmTag>>::index(
                            &raw const (*(*this).module).tags,
                            (*imported).index as usize,
                        ))
                        .sig_index,
                        OutputContext::EmitObjects,
                    );
                }
                _ => {}
            }
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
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
        for ex in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            if (*ex).kind != EXTERNAL_FUNCTION
                || (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                    &raw const (*(*this).module).functions,
                    (*ex).index as usize,
                ))
                .imported
            {
                export_functions_late = true;
                break;
            }
        }
        for func in rt::each(
            vector::<WasmFunction, allocator<WasmFunction>>::begin(&raw const (*(*this).module).functions).__i,
            vector::<WasmFunction, allocator<WasmFunction>>::end(&raw const (*(*this).module).functions).__i,
        ) {
            if (*func).imported {
                continue;
            }
            let index = (*func).func_index;
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_function_variable_name(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                index,
            );
            string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addFunction(".as_ptr());
            if MjsunitNamesProvider::has_function_name(Self::names(this), index) {
                shl_i8((*this).out as *mut StringBuilder, b'"' as i8);
                MjsunitNamesProvider::print_function_name(Self::names(this), (*this).out as *mut StringBuilder, index);
                shl_i8((*this).out as *mut StringBuilder, b'"' as i8);
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c"undefined".as_ptr());
            }
            string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
            shl_u32(
                string_builder::shl((*this).out as *mut StringBuilder, c"$sig".as_ptr()),
                (*func).sig_index.base.index,
            );
            string_builder::shl((*this).out as *mut StringBuilder, c")".as_ptr());
            if (*func).exported && !export_functions_late {
                for ex in rt::each(
                    vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
                    vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
                ) {
                    if (*ex).kind != EXTERNAL_FUNCTION || (*ex).index != index {
                        continue;
                    }
                    if MjsunitNamesProvider::function_name_equals(Self::names(this), index, (*ex).name) {
                        string_builder::shl((*this).out as *mut StringBuilder, c".exportFunc()".as_ptr());
                    } else {
                        string_builder::shl((*this).out as *mut StringBuilder, c".exportAs('".as_ptr());
                        Self::print_name(this, (*ex).name);
                        string_builder::shl((*this).out as *mut StringBuilder, c"')".as_ptr());
                    }
                }
            }
            string_builder::shl((*this).out as *mut StringBuilder, c";".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
        }
        // Start function.
        if (*(*this).module).start_function_index >= 0 {
            string_builder::shl((*this).out as *mut StringBuilder, c"builder.addStart(".as_ptr());
            MjsunitNamesProvider::print_function_reference(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                (*(*this).module).start_function_index as u32,
            );
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
        }
        // Memories.
        for memory in rt::each(
            vector::<WasmMemory, allocator<WasmMemory>>::begin(&raw const (*(*this).module).memories).__i,
            vector::<WasmMemory, allocator<WasmMemory>>::end(&raw const (*(*this).module).memories).__i,
        ) {
            if (*memory).imported {
                continue;
            }
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_memory_name(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                (*memory).index,
            );
            if WasmMemory::is_memory64(memory) {
                string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addMemory64(".as_ptr());
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addMemory(".as_ptr());
            }
            shl_u32((*this).out as *mut StringBuilder, (*memory).initial_pages);
            if (*memory).has_maximum_pages {
                shl_usize(
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr()),
                    (*memory).maximum_pages,
                );
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c", undefined".as_ptr());
            }
            if *SharedFlag::to_bool(&raw const (*memory).is_shared) {
                string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
            }
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
        }
        // Data segments.
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<WasmDataSegment, allocator<WasmDataSegment>>::size(&raw const (*(*this).module).data_segments)
        {
            let segment = vector::<WasmDataSegment, allocator<WasmDataSegment>>::index(
                &raw const (*(*this).module).data_segments,
                i as usize,
            );
            let data = (*this)
                .wire_bytes
                .module_bytes()
                .sub_vector((*segment).source.offset() as usize, (*segment).source.end_offset() as usize);
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_data_segment_name(Self::names(this), (*this).out as *mut StringBuilder, i);
            if (*segment).active {
                string_builder::shl(
                    shl_u32(
                        string_builder::shl(
                            (*this).out as *mut StringBuilder,
                            c" = builder.addActiveDataSegment(".as_ptr(),
                        ),
                        (*segment).memory_index,
                    ),
                    c", ".as_ptr(),
                );
                Self::decode_and_append_init_expr(this, (*segment).dest_addr, WASM_I32.to_value_type());
                string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addPassiveDataSegment(".as_ptr());
            }
            string_builder::shl((*this).out as *mut StringBuilder, c"[".as_ptr());
            let num_bytes = data.size() as u32;
            if num_bytes > 0 {
                shl_u32((*this).out as *mut StringBuilder, *data.index(0) as u32);
            }
            for j in 1..num_bytes {
                shl_u32(
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr()),
                    *data.index(j as usize) as u32,
                );
            }
            string_builder::shl((*this).out as *mut StringBuilder, c"]".as_ptr());
            if *SharedFlag::to_bool(&raw const (*segment).shared) {
                string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
            }
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
            i = i.wrapping_add(1);
        }
        // Stringref literals.
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::size(
                &raw const (*(*this).module).stringref_literals,
            )
        {
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_string_literal_name(Self::names(this), (*this).out as *mut StringBuilder, i);
            string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addLiteralStringRef(\"".as_ptr());
            let lit = *vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::index(
                &raw const (*(*this).module).stringref_literals,
                i as usize,
            );
            print_string_as_json((*this).out as *mut StringBuilder, (*this).wire_bytes.start(), lit.source);
            string_builder::shl((*this).out as *mut StringBuilder, c"\");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
            i = i.wrapping_add(1);
        }
        // Globals.
        let mut i = (*(*this).module).num_imported_globals;
        while (i as usize) < vector::<WasmGlobal, allocator<WasmGlobal>>::size(&raw const (*(*this).module).globals) {
            let global =
                vector::<WasmGlobal, allocator<WasmGlobal>>::index(&raw const (*(*this).module).globals, i as usize);
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_global_name(Self::names(this), (*this).out as *mut StringBuilder, i);
            string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addGlobal(".as_ptr());
            MjsunitNamesProvider::print_value_type(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                (*global).type_,
                OutputContext::EmitObjects,
            );
            string_builder::shl(
                string_builder::shl(
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr()),
                    if (*global).mutability { c"true".as_ptr() } else { c"false".as_ptr() },
                ),
                c", ".as_ptr(),
            );
            string_builder::shl(
                string_builder::shl(
                    (*this).out as *mut StringBuilder,
                    if *SharedFlag::to_bool(&raw const (*global).shared) {
                        c"true".as_ptr()
                    } else {
                        c"false".as_ptr()
                    },
                ),
                c", ".as_ptr(),
            );
            Self::decode_and_append_init_expr(this, (*global).init, (*global).type_);
            if !MAINTAIN_EXPORT_ORDER && (*global).exported {
                string_builder::shl((*this).out as *mut StringBuilder, c").exportAs('".as_ptr());
                Self::print_export_name(this, EXTERNAL_GLOBAL, i);
                string_builder::shl((*this).out as *mut StringBuilder, c"'".as_ptr());
            }
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
            i = i.wrapping_add(1);
        }
        // Tables.
        let mut i = (*(*this).module).num_imported_tables;
        while (i as usize) < vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables) {
            let table =
                vector::<WasmTable, allocator<WasmTable>>::index(&raw const (*(*this).module).tables, i as usize);
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_table_name(Self::names(this), (*this).out as *mut StringBuilder, i);
            if WasmTable::is_table64(table) {
                string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addTable64(".as_ptr());
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addTable(".as_ptr());
            }
            MjsunitNamesProvider::print_value_type(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                (*table).type_,
                OutputContext::EmitObjects,
            );
            string_builder::shl(
                shl_u32(string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr()), (*table).initial_size),
                c", ".as_ptr(),
            );
            if (*table).has_maximum_size {
                shl_usize((*this).out as *mut StringBuilder, (*table).maximum_size);
            } else {
                string_builder::shl((*this).out as *mut StringBuilder, c"undefined".as_ptr());
            }
            if (*table).initial_value.is_set() {
                string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                Self::decode_and_append_init_expr(this, (*table).initial_value, (*table).type_);
            } else if *SharedFlag::to_bool(&raw const (*table).shared) {
                string_builder::shl((*this).out as *mut StringBuilder, c", undefined".as_ptr());
            }
            if *SharedFlag::to_bool(&raw const (*table).shared) {
                string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
            }
            if !MAINTAIN_EXPORT_ORDER && (*table).exported {
                string_builder::shl((*this).out as *mut StringBuilder, c").exportAs('".as_ptr());
                Self::print_export_name(this, EXTERNAL_TABLE, i);
                string_builder::shl((*this).out as *mut StringBuilder, c"'".as_ptr());
            }
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
            i = i.wrapping_add(1);
        }
        // Element segments.
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<WasmElemSegment, allocator<WasmElemSegment>>::size(&raw const (*(*this).module).elem_segments)
        {
            {
                let segment = vector::<WasmElemSegment, allocator<WasmElemSegment>>::index(
                    &raw const (*(*this).module).elem_segments,
                    i as usize,
                );
                string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
                MjsunitNamesProvider::print_element_segment_name(
                    Self::names(this),
                    (*this).out as *mut StringBuilder,
                    i,
                );
                if matches!((*segment).status, WasmElemSegmentStatus::StatusActive) {
                    string_builder::shl(
                        (*this).out as *mut StringBuilder,
                        c" = builder.addActiveElementSegment(".as_ptr(),
                    );
                    MjsunitNamesProvider::print_table_reference(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*segment).table_index,
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                    Self::decode_and_append_init_expr(this, (*segment).offset, WASM_I32.to_value_type());
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                } else if matches!((*segment).status, WasmElemSegmentStatus::StatusPassive) {
                    string_builder::shl(
                        (*this).out as *mut StringBuilder,
                        c" = builder.addPassiveElementSegment(".as_ptr(),
                    );
                } else {
                    string_builder::shl(
                        (*this).out as *mut StringBuilder,
                        c" = builder.addDeclarativeElementSegment(".as_ptr(),
                    );
                }
                string_builder::shl((*this).out as *mut StringBuilder, c"[".as_ptr());
                let mut unused_detected_features = WasmDetectedFeatures::new();
                rt::object!(
                    decoder = ModuleDecoderImpl::construct(
                        WasmEnabledFeatures::all(),
                        (*this).wire_bytes.module_bytes(),
                        &raw mut unused_detected_features,
                        *NO_TRACE.p()
                    )
                );
                // This implementation detail is load-bearing: if we simply let the
                // {decoder} start at this offset, it could produce WireBytesRefs that
                // start at offset 0, which violates DCHECK-guarded assumptions.
                Decoder::consume_bytes(
                    decoder as *mut Decoder,
                    (*segment).elements_wire_bytes_offset,
                    c"skip".as_ptr(),
                );
                let mut j: u32 = 0;
                while j < (*segment).element_count {
                    if j > 0 {
                        string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                    }
                    let expr = ModuleDecoderImpl::consume_element_segment_entry(
                        decoder,
                        (*this).module as *mut WasmModule,
                        segment,
                    );
                    if matches!((*segment).element_type, ElementType::ExpressionElements) {
                        Self::decode_and_append_init_expr(this, expr, (*segment).type_);
                    } else {
                        MjsunitNamesProvider::print_function_reference(
                            Self::names(this),
                            (*this).out as *mut StringBuilder,
                            expr.index(),
                        );
                    }
                    j += 1;
                }
                string_builder::shl((*this).out as *mut StringBuilder, c"]".as_ptr());
                if matches!((*segment).element_type, ElementType::ExpressionElements) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", ".as_ptr());
                    MjsunitNamesProvider::print_value_type(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*segment).type_,
                        OutputContext::EmitObjects,
                    );
                }
                if *SharedFlag::to_bool(&raw const (*segment).shared) {
                    string_builder::shl((*this).out as *mut StringBuilder, c", true".as_ptr());
                }
                string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                MultiLineStringBuilder::next_line((*this).out, 0);
            }
            i = i.wrapping_add(1);
        }
        // Tags.
        let mut i = (*(*this).module).num_imported_tags;
        while (i as usize) < vector::<WasmTag, allocator<WasmTag>>::size(&raw const (*(*this).module).tags) {
            let tag = vector::<WasmTag, allocator<WasmTag>>::index(&raw const (*(*this).module).tags, i as usize);
            string_builder::shl((*this).out as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::print_tag_name(Self::names(this), (*this).out as *mut StringBuilder, i);
            string_builder::shl((*this).out as *mut StringBuilder, c" = builder.addTag(".as_ptr());
            // The signature was already emitted as one of the types.
            // TODO(jkummerow): For conciseness, consider pre-scanning signatures
            // that are only used by tags, and using {print_make_signature(
            // tag.to_function_sig())} here.
            MjsunitNamesProvider::print_sig_type(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                (*tag).sig_index,
                OutputContext::EmitObjects,
            );
            string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
            i = i.wrapping_add(1);
        }
        // Functions.
        for func in rt::each(
            vector::<WasmFunction, allocator<WasmFunction>>::begin(&raw const (*(*this).module).functions).__i,
            vector::<WasmFunction, allocator<WasmFunction>>::end(&raw const (*(*this).module).functions).__i,
        ) {
            if (*func).imported {
                continue;
            }
            let index = (*func).func_index;
            // Header and signature.
            MultiLineStringBuilder::next_line((*this).out, 0);
            string_builder::shl((*this).out as *mut StringBuilder, c"// func ".as_ptr());
            NamesProvider::print_function_name(
                (*this).names_provider,
                (*this).out as *mut StringBuilder,
                index,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            MjsunitNamesProvider::print_signature_comment(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                (*func).sig,
            );
            MultiLineStringBuilder::next_line((*this).out, 0);
            MjsunitNamesProvider::print_function_variable_name(
                Self::names(this),
                (*this).out as *mut StringBuilder,
                index,
            );
            let func_code = (*this).wire_bytes.get_function_bytes(func);
            // Locals and body.
            let mut detected = WasmDetectedFeatures::new();
            rt::object!(
                d = MjsunitFunctionDis::construct(
                    &raw mut (*this).zone,
                    (*this).module,
                    index,
                    &raw mut detected,
                    (*func).sig,
                    func_code.begin(),
                    func_code.end(),
                    (*func).code.offset(),
                    &raw mut (*this).mjsunit_names,
                    Indentation::new(2, 2)
                )
            );
            MjsunitFunctionDis::write_mjsunit(d, (*this).out);
            if Decoder::failed(d as *const Decoder) {
                (*this).has_error = true;
            }
        }
        MultiLineStringBuilder::next_line((*this).out, 0);
        // Exports.
        let mut added_any_export = false;
        for ex in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            match (*ex).kind {
                EXTERNAL_FUNCTION => {
                    if !export_functions_late
                        && !(*vector::<WasmFunction, allocator<WasmFunction>>::index(
                            &raw const (*(*this).module).functions,
                            (*ex).index as usize,
                        ))
                        .imported
                    {
                        // Handled above.
                        continue;
                    }
                    string_builder::shl((*this).out as *mut StringBuilder, c"builder.addExport('".as_ptr());
                    Self::print_name(this, (*ex).name);
                    string_builder::shl((*this).out as *mut StringBuilder, c"', ".as_ptr());
                    MjsunitNamesProvider::print_function_reference(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*ex).index,
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                }
                EXTERNAL_MEMORY => {
                    string_builder::shl((*this).out as *mut StringBuilder, c"builder.exportMemoryAs('".as_ptr());
                    Self::print_name(this, (*ex).name);
                    string_builder::shl((*this).out as *mut StringBuilder, c"', ".as_ptr());
                    MjsunitNamesProvider::print_memory_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*ex).index,
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                }
                EXTERNAL_GLOBAL => {
                    if !MAINTAIN_EXPORT_ORDER && (*ex).index >= (*(*this).module).num_imported_globals {
                        continue;
                    }
                    string_builder::shl((*this).out as *mut StringBuilder, c"builder.addExportOfKind('".as_ptr());
                    Self::print_name(this, (*ex).name);
                    string_builder::shl((*this).out as *mut StringBuilder, c"', kExternalGlobal, ".as_ptr());
                    MjsunitNamesProvider::print_global_reference(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*ex).index,
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                }
                EXTERNAL_TABLE => {
                    if !MAINTAIN_EXPORT_ORDER && (*ex).index >= (*(*this).module).num_imported_tables {
                        continue;
                    }
                    string_builder::shl((*this).out as *mut StringBuilder, c"builder.addExportOfKind('".as_ptr());
                    Self::print_name(this, (*ex).name);
                    string_builder::shl((*this).out as *mut StringBuilder, c"', kExternalTable, ".as_ptr());
                    MjsunitNamesProvider::print_table_reference(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*ex).index,
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                }
                EXTERNAL_TAG => {
                    string_builder::shl((*this).out as *mut StringBuilder, c"builder.addExportOfKind('".as_ptr());
                    Self::print_name(this, (*ex).name);
                    string_builder::shl((*this).out as *mut StringBuilder, c"', kExternalTag, ".as_ptr());
                    MjsunitNamesProvider::print_tag_name(
                        Self::names(this),
                        (*this).out as *mut StringBuilder,
                        (*ex).index,
                    );
                    string_builder::shl((*this).out as *mut StringBuilder, c");".as_ptr());
                }
                EXTERNAL_EXACT_FUNCTION => {
                    // We could support this if we needed to, using {addExportOfKind()}.
                    string_builder::shl(
                        (*this).out as *mut StringBuilder,
                        c"ERROR: 'exact function' is illegal as an export kind".as_ptr(),
                    );
                    unreachable!();
                }
                _ => {}
            }
            MultiLineStringBuilder::next_line((*this).out, 0);
            added_any_export = true;
        }
        // Instantiate and invoke.
        if added_any_export {
            MultiLineStringBuilder::next_line((*this).out, 0);
        }
        string_builder::shl(
            (*this).out as *mut StringBuilder,
            c"let kBuiltins = { builtins: ['js-string', 'text-decoder', 'text-encoder'] };\n".as_ptr(),
        );
        let compiles = !(*this).has_error;
        if compiles {
            string_builder::shl(
                (*this).out as *mut StringBuilder,
                c"const instance = builder.instantiate({}, kBuiltins);\n".as_ptr(),
            );
            if emit_call_main {
                string_builder::shl((*this).out as *mut StringBuilder, c"try {\n  print(instance.exports.main(1, 2, 3));\n} catch (e) {\n  print('caught exception', e);\n}".as_ptr());
            }
            MultiLineStringBuilder::next_line((*this).out, 0);
        } else {
            string_builder::shl(
                (*this).out as *mut StringBuilder,
                c"assertThrows(() => builder.instantiate({}, kBuiltins), WebAssembly.CompileError);".as_ptr(),
            );
            MultiLineStringBuilder::next_line((*this).out, 0);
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
    pub unsafe fn destroy(this: *mut Self) { vector::<u32, allocator<u32>>::destroy(&raw mut (*this).needed_at); }

    #[inline]
    pub unsafe fn new(num_types: usize) -> Self {
        Self { needed_at: vector::<u32, allocator<u32>>::with_n_and_x(num_types, MAX_UINT32_STATIC.p()) }
    }

    #[inline]
    pub unsafe fn record(this: *mut Self, needed: ModuleTypeIndex, here: u32) {
        if needed.base.index < here {
            return;
        }
        if *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).needed_at, needed.base.index as usize) < here {
            return;
        }
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).needed_at, needed.base.index as usize) = here;
    }

    #[inline]
    pub unsafe fn record_value_type(this: *mut Self, vt: ValueType, here: u32) {
        if !vt.base.has_index() {
            return;
        }
        Self::record(this, vt.ref_index(), here);
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).needed_at, index as usize)
    }
}

impl rt::Destroy for NeededAt {
    #[inline(always)]
    unsafe fn destroy(this: *mut NeededAt) { NeededAt::destroy(this) }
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
    pub unsafe fn v(this: *mut Self, ref_: WireBytesRef) -> ConstVector<i8> {
        ConstVector::<i8>::with_data(
            ((*this).wire_bytes.start() as *const i8).offset(ref_.offset() as isize),
            ref_.length() as usize,
        )
    }

    #[inline]
    pub unsafe fn print_name(this: *mut Self, ref_: WireBytesRef) {
        StringBuilder::write(
            (*this).out as *mut StringBuilder,
            (*this).wire_bytes.start().offset(ref_.offset() as isize),
            ref_.length() as usize,
        );
    }

    #[inline]
    pub unsafe fn print_export_name(this: *mut Self, kind: ImportExportKindCode, index: u32) {
        for ex in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            if (*ex).kind != kind || (*ex).index != index {
                continue;
            }
            Self::print_name(this, (*ex).name);
        }
    }

    #[inline]
    pub unsafe fn decode_and_append_init_expr(this: *mut Self, init: ConstantExpression, expected: ValueType) {
        match init.kind() {
            ConstantExpressionKind::Empty => {
                unreachable!();
            }
            ConstantExpressionKind::I32Const => {
                string_builder::shl(
                    shl_i32(
                        string_builder::shl((*this).out as *mut StringBuilder, c"wasmI32Const(".as_ptr()),
                        init.i32_value(),
                    ),
                    c")".as_ptr(),
                );
            }
            ConstantExpressionKind::RefNull => {
                string_builder::shl((*this).out as *mut StringBuilder, c"[kExprRefNull, ".as_ptr());
                MjsunitNamesProvider::print_heap_type(
                    Self::names(this),
                    (*this).out as *mut StringBuilder,
                    init.type_(),
                    OutputContext::EmitWireBytes,
                );
                string_builder::shl((*this).out as *mut StringBuilder, c"]".as_ptr());
            }
            ConstantExpressionKind::RefFunc => {
                string_builder::shl((*this).out as *mut StringBuilder, c"[kExprRefFunc, ".as_ptr());
                MjsunitNamesProvider::print_function_reference_leb(
                    Self::names(this),
                    (*this).out as *mut StringBuilder,
                    init.index(),
                );
                string_builder::shl((*this).out as *mut StringBuilder, c"]".as_ptr());
            }
            ConstantExpressionKind::WireBytesRef => {
                let ref_ = ConstantExpression::wire_bytes_ref(&raw const init);
                let start = (*this).wire_bytes.start().offset(ref_.offset() as isize);
                let end = start.offset(ref_.length() as isize);
                let mut sig = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
                FixedSizeSignature0::<ValueType>::returns(&raw mut sig, expected);
                let mut detected = WasmDetectedFeatures::new();
                rt::object!(
                    d = MjsunitFunctionDis::construct(
                        &raw mut (*this).zone,
                        (*this).module,
                        0,
                        &raw mut detected,
                        &raw mut sig as *const FunctionSig,
                        start,
                        end,
                        ref_.offset(),
                        &raw mut (*this).mjsunit_names,
                        Indentation::new(0, 0)
                    )
                );
                MjsunitFunctionDis::decode_global_initializer(d, (*this).out as *mut StringBuilder);
                if Decoder::failed(d as *const Decoder) {
                    (*this).has_error = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut MjsunitNamesProvider { &raw mut (*this).mjsunit_names }
}

impl rt::Destroy for MjsunitModuleDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut MjsunitModuleDis) { MjsunitModuleDis::destroy(this) }
}
