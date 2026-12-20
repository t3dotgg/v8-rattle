// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-opcodes-inl.h, src/wasm/wasm-opcodes.cc, src/wasm/wasm-opcodes.h

use crate::lib::array::array;
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::src::base::logging::unreachable;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, RefTypeKind, ValueType, ValueTypeBase, WASM_S128, generic_kind,
};

/// Prefixed opcodes are encoded as 1 prefix byte, followed by LEB encoded
/// opcode bytes. We internally encode them as {WasmOpcode} as follows:
/// 1) non-prefixed opcodes use the opcode itself as {WasmOpcode} enum value;
/// 2) prefixed opcodes in [0, 0xff] use {(prefix << 8) | opcode};
/// 3) prefixed opcodes in [0x100, 0xfff] use {(prefix << 12) | opcode} (this is
///    only used for relaxed simd so far).
///
/// This encoding is bijective (i.e. a one-to-one mapping in both directions).
/// The used opcode ranges are:
/// 1) [0, 0xff]  ->  no prefix, 8 bits opcode
/// 2) [0xfb00, 0xfe00]  ->  prefix shifted by 8 bits, and 8 bits opcode
/// 3) [0xfd100, 0xfdfff]  ->  prefix shifted by 12 bits, and 12 bits opcode
///                            (only [0xfd100, 0xfd1ff] used so far)
///
/// This allows to compute back the prefix and the non-prefixed opcode from each
/// WasmOpcode, see {WasmOpcodes::extract_prefix} and
/// {extract_prefixed_opcode_bytes} (for testing).
pub type WasmOpcode = u32;
pub const EXPR_UNREACHABLE: WasmOpcode = 0;
pub const EXPR_NOP: WasmOpcode = 1;
pub const EXPR_BLOCK: WasmOpcode = 2;
pub const EXPR_LOOP: WasmOpcode = 3;
pub const EXPR_IF: WasmOpcode = 4;
pub const EXPR_ELSE: WasmOpcode = 5;
pub const EXPR_TRY: WasmOpcode = 6;
pub const EXPR_CATCH: WasmOpcode = 7;
pub const EXPR_THROW: WasmOpcode = 8;
pub const EXPR_RETHROW: WasmOpcode = 9;
pub const EXPR_TRY_TABLE: WasmOpcode = 0x1f;
pub const EXPR_THROW_REF: WasmOpcode = 0x0a;
pub const EXPR_END: WasmOpcode = 0x0b;
pub const EXPR_BR: WasmOpcode = 0x0c;
pub const EXPR_BR_IF: WasmOpcode = 0x0d;
pub const EXPR_BR_TABLE: WasmOpcode = 0x0e;
pub const EXPR_RETURN: WasmOpcode = 0x0f;
pub const EXPR_DELEGATE: WasmOpcode = 0x18;
pub const EXPR_CATCH_ALL: WasmOpcode = 0x19;
pub const EXPR_BR_ON_NULL: WasmOpcode = 0xd5;
pub const EXPR_BR_ON_NON_NULL: WasmOpcode = 0xd6;
pub const EXPR_NOP_FOR_TESTING_UNSUPPORTED_IN_LIFTOFF: WasmOpcode = 0x16;
pub const EXPR_CALL_FUNCTION: WasmOpcode = 0x10;
pub const EXPR_CALL_INDIRECT: WasmOpcode = 0x11;
pub const EXPR_RETURN_CALL: WasmOpcode = 0x12;
pub const EXPR_RETURN_CALL_INDIRECT: WasmOpcode = 0x13;
pub const EXPR_CALL_REF: WasmOpcode = 0x14;
pub const EXPR_RETURN_CALL_REF: WasmOpcode = 0x15;
pub const EXPR_DROP: WasmOpcode = 0x1a;
pub const EXPR_SELECT: WasmOpcode = 0x1b;
pub const EXPR_SELECT_WITH_TYPE: WasmOpcode = 0x1c;
pub const EXPR_LOCAL_GET: WasmOpcode = 0x20;
pub const EXPR_LOCAL_SET: WasmOpcode = 0x21;
pub const EXPR_LOCAL_TEE: WasmOpcode = 0x22;
pub const EXPR_GLOBAL_GET: WasmOpcode = 0x23;
pub const EXPR_GLOBAL_SET: WasmOpcode = 0x24;
pub const EXPR_TABLE_GET: WasmOpcode = 0x25;
pub const EXPR_TABLE_SET: WasmOpcode = 0x26;
pub const EXPR_I32_CONST: WasmOpcode = 0x41;
pub const EXPR_I64_CONST: WasmOpcode = 0x42;
pub const EXPR_F32_CONST: WasmOpcode = 0x43;
pub const EXPR_F64_CONST: WasmOpcode = 0x44;
pub const EXPR_REF_NULL: WasmOpcode = 0xd0;
pub const EXPR_REF_IS_NULL: WasmOpcode = 0xd1;
pub const EXPR_REF_FUNC: WasmOpcode = 0xd2;
pub const EXPR_REF_AS_NON_NULL: WasmOpcode = 0xd4;
pub const EXPR_REF_EQ: WasmOpcode = 0xd3;
pub const EXPR_I32_ADD: WasmOpcode = 0x6a;
pub const EXPR_I32_SUB: WasmOpcode = 0x6b;
pub const EXPR_I32_MUL: WasmOpcode = 0x6c;
pub const EXPR_I64_ADD: WasmOpcode = 0x7c;
pub const EXPR_I64_SUB: WasmOpcode = 0x7d;
pub const EXPR_I64_MUL: WasmOpcode = 0x7e;
pub const EXPR_I32_EQZ: WasmOpcode = 0x45;
pub const EXPR_I32_EQ: WasmOpcode = 0x46;
pub const EXPR_I32_NE: WasmOpcode = 0x47;
pub const EXPR_I32_LT_S: WasmOpcode = 0x48;
pub const EXPR_I32_LT_U: WasmOpcode = 0x49;
pub const EXPR_I32_GT_S: WasmOpcode = 0x4a;
pub const EXPR_I32_GT_U: WasmOpcode = 0x4b;
pub const EXPR_I32_LE_S: WasmOpcode = 0x4c;
pub const EXPR_I32_LE_U: WasmOpcode = 0x4d;
pub const EXPR_I32_GE_S: WasmOpcode = 0x4e;
pub const EXPR_I32_GE_U: WasmOpcode = 0x4f;
pub const EXPR_I64_EQZ: WasmOpcode = 0x50;
pub const EXPR_I64_EQ: WasmOpcode = 0x51;
pub const EXPR_I64_NE: WasmOpcode = 0x52;
pub const EXPR_I64_LT_S: WasmOpcode = 0x53;
pub const EXPR_I64_LT_U: WasmOpcode = 0x54;
pub const EXPR_I64_GT_S: WasmOpcode = 0x55;
pub const EXPR_I64_GT_U: WasmOpcode = 0x56;
pub const EXPR_I64_LE_S: WasmOpcode = 0x57;
pub const EXPR_I64_LE_U: WasmOpcode = 0x58;
pub const EXPR_I64_GE_S: WasmOpcode = 0x59;
pub const EXPR_I64_GE_U: WasmOpcode = 0x5a;
pub const EXPR_F32_EQ: WasmOpcode = 0x5b;
pub const EXPR_F32_NE: WasmOpcode = 0x5c;
pub const EXPR_F32_LT: WasmOpcode = 0x5d;
pub const EXPR_F32_GT: WasmOpcode = 0x5e;
pub const EXPR_F32_LE: WasmOpcode = 0x5f;
pub const EXPR_F32_GE: WasmOpcode = 0x60;
pub const EXPR_F64_EQ: WasmOpcode = 0x61;
pub const EXPR_F64_NE: WasmOpcode = 0x62;
pub const EXPR_F64_LT: WasmOpcode = 0x63;
pub const EXPR_F64_GT: WasmOpcode = 0x64;
pub const EXPR_F64_LE: WasmOpcode = 0x65;
pub const EXPR_F64_GE: WasmOpcode = 0x66;
pub const EXPR_I32_CLZ: WasmOpcode = 0x67;
pub const EXPR_I32_CTZ: WasmOpcode = 0x68;
pub const EXPR_I32_POPCNT: WasmOpcode = 0x69;
pub const EXPR_I32_DIV_S: WasmOpcode = 0x6d;
pub const EXPR_I32_DIV_U: WasmOpcode = 0x6e;
pub const EXPR_I32_REM_S: WasmOpcode = 0x6f;
pub const EXPR_I32_REM_U: WasmOpcode = 0x70;
pub const EXPR_I32_AND: WasmOpcode = 0x71;
pub const EXPR_I32_IOR: WasmOpcode = 0x72;
pub const EXPR_I32_XOR: WasmOpcode = 0x73;
pub const EXPR_I32_SHL: WasmOpcode = 0x74;
pub const EXPR_I32_SHR_S: WasmOpcode = 0x75;
pub const EXPR_I32_SHR_U: WasmOpcode = 0x76;
pub const EXPR_I32_ROL: WasmOpcode = 0x77;
pub const EXPR_I32_ROR: WasmOpcode = 0x78;
pub const EXPR_I64_CLZ: WasmOpcode = 0x79;
pub const EXPR_I64_CTZ: WasmOpcode = 0x7a;
pub const EXPR_I64_POPCNT: WasmOpcode = 0x7b;
pub const EXPR_I64_DIV_S: WasmOpcode = 0x7f;
pub const EXPR_I64_DIV_U: WasmOpcode = 0x80;
pub const EXPR_I64_REM_S: WasmOpcode = 0x81;
pub const EXPR_I64_REM_U: WasmOpcode = 0x82;
pub const EXPR_I64_AND: WasmOpcode = 0x83;
pub const EXPR_I64_IOR: WasmOpcode = 0x84;
pub const EXPR_I64_XOR: WasmOpcode = 0x85;
pub const EXPR_I64_SHL: WasmOpcode = 0x86;
pub const EXPR_I64_SHR_S: WasmOpcode = 0x87;
pub const EXPR_I64_SHR_U: WasmOpcode = 0x88;
pub const EXPR_I64_ROL: WasmOpcode = 0x89;
pub const EXPR_I64_ROR: WasmOpcode = 0x8a;
pub const EXPR_F32_ABS: WasmOpcode = 0x8b;
pub const EXPR_F32_NEG: WasmOpcode = 0x8c;
pub const EXPR_F32_CEIL: WasmOpcode = 0x8d;
pub const EXPR_F32_FLOOR: WasmOpcode = 0x8e;
pub const EXPR_F32_TRUNC: WasmOpcode = 0x8f;
pub const EXPR_F32_NEAREST_INT: WasmOpcode = 0x90;
pub const EXPR_F32_SQRT: WasmOpcode = 0x91;
pub const EXPR_F32_ADD: WasmOpcode = 0x92;
pub const EXPR_F32_SUB: WasmOpcode = 0x93;
pub const EXPR_F32_MUL: WasmOpcode = 0x94;
pub const EXPR_F32_DIV: WasmOpcode = 0x95;
pub const EXPR_F32_MIN: WasmOpcode = 0x96;
pub const EXPR_F32_MAX: WasmOpcode = 0x97;
pub const EXPR_F32_COPY_SIGN: WasmOpcode = 0x98;
pub const EXPR_F64_ABS: WasmOpcode = 0x99;
pub const EXPR_F64_NEG: WasmOpcode = 0x9a;
pub const EXPR_F64_CEIL: WasmOpcode = 0x9b;
pub const EXPR_F64_FLOOR: WasmOpcode = 0x9c;
pub const EXPR_F64_TRUNC: WasmOpcode = 0x9d;
pub const EXPR_F64_NEAREST_INT: WasmOpcode = 0x9e;
pub const EXPR_F64_SQRT: WasmOpcode = 0x9f;
pub const EXPR_F64_ADD: WasmOpcode = 0xa0;
pub const EXPR_F64_SUB: WasmOpcode = 0xa1;
pub const EXPR_F64_MUL: WasmOpcode = 0xa2;
pub const EXPR_F64_DIV: WasmOpcode = 0xa3;
pub const EXPR_F64_MIN: WasmOpcode = 0xa4;
pub const EXPR_F64_MAX: WasmOpcode = 0xa5;
pub const EXPR_F64_COPY_SIGN: WasmOpcode = 0xa6;
pub const EXPR_I32_CONVERT_I64: WasmOpcode = 0xa7;
pub const EXPR_I32_S_CONVERT_F32: WasmOpcode = 0xa8;
pub const EXPR_I32_U_CONVERT_F32: WasmOpcode = 0xa9;
pub const EXPR_I32_S_CONVERT_F64: WasmOpcode = 0xaa;
pub const EXPR_I32_U_CONVERT_F64: WasmOpcode = 0xab;
pub const EXPR_I64_S_CONVERT_I32: WasmOpcode = 0xac;
pub const EXPR_I64_U_CONVERT_I32: WasmOpcode = 0xad;
pub const EXPR_I64_S_CONVERT_F32: WasmOpcode = 0xae;
pub const EXPR_I64_U_CONVERT_F32: WasmOpcode = 0xaf;
pub const EXPR_I64_S_CONVERT_F64: WasmOpcode = 0xb0;
pub const EXPR_I64_U_CONVERT_F64: WasmOpcode = 0xb1;
pub const EXPR_F32_S_CONVERT_I32: WasmOpcode = 0xb2;
pub const EXPR_F32_U_CONVERT_I32: WasmOpcode = 0xb3;
pub const EXPR_F32_S_CONVERT_I64: WasmOpcode = 0xb4;
pub const EXPR_F32_U_CONVERT_I64: WasmOpcode = 0xb5;
pub const EXPR_F32_CONVERT_F64: WasmOpcode = 0xb6;
pub const EXPR_F64_S_CONVERT_I32: WasmOpcode = 0xb7;
pub const EXPR_F64_U_CONVERT_I32: WasmOpcode = 0xb8;
pub const EXPR_F64_S_CONVERT_I64: WasmOpcode = 0xb9;
pub const EXPR_F64_U_CONVERT_I64: WasmOpcode = 0xba;
pub const EXPR_F64_CONVERT_F32: WasmOpcode = 0xbb;
pub const EXPR_I32_REINTERPRET_F32: WasmOpcode = 0xbc;
pub const EXPR_I64_REINTERPRET_F64: WasmOpcode = 0xbd;
pub const EXPR_F32_REINTERPRET_I32: WasmOpcode = 0xbe;
pub const EXPR_F64_REINTERPRET_I64: WasmOpcode = 0xbf;
pub const EXPR_I32_STORE_MEM: WasmOpcode = 0x36;
pub const EXPR_I64_STORE_MEM: WasmOpcode = 0x37;
pub const EXPR_F32_STORE_MEM: WasmOpcode = 0x38;
pub const EXPR_F64_STORE_MEM: WasmOpcode = 0x39;
pub const EXPR_I32_STORE_MEM8: WasmOpcode = 0x3a;
pub const EXPR_I32_STORE_MEM16: WasmOpcode = 0x3b;
pub const EXPR_I64_STORE_MEM8: WasmOpcode = 0x3c;
pub const EXPR_I64_STORE_MEM16: WasmOpcode = 0x3d;
pub const EXPR_I64_STORE_MEM32: WasmOpcode = 0x3e;
pub const EXPR_F32_STORE_MEM_F16: WasmOpcode = 0xfc31;
pub const EXPR_I32_LOAD_MEM: WasmOpcode = 0x28;
pub const EXPR_I64_LOAD_MEM: WasmOpcode = 0x29;
pub const EXPR_F32_LOAD_MEM: WasmOpcode = 0x2a;
pub const EXPR_F64_LOAD_MEM: WasmOpcode = 0x2b;
pub const EXPR_I32_LOAD_MEM8_S: WasmOpcode = 0x2c;
pub const EXPR_I32_LOAD_MEM8_U: WasmOpcode = 0x2d;
pub const EXPR_I32_LOAD_MEM16_S: WasmOpcode = 0x2e;
pub const EXPR_I32_LOAD_MEM16_U: WasmOpcode = 0x2f;
pub const EXPR_I64_LOAD_MEM8_S: WasmOpcode = 0x30;
pub const EXPR_I64_LOAD_MEM8_U: WasmOpcode = 0x31;
pub const EXPR_I64_LOAD_MEM16_S: WasmOpcode = 0x32;
pub const EXPR_I64_LOAD_MEM16_U: WasmOpcode = 0x33;
pub const EXPR_I64_LOAD_MEM32_S: WasmOpcode = 0x34;
pub const EXPR_I64_LOAD_MEM32_U: WasmOpcode = 0x35;
pub const EXPR_F32_LOAD_MEM_F16: WasmOpcode = 0xfc30;
pub const EXPR_MEMORY_SIZE: WasmOpcode = 0x3f;
pub const EXPR_MEMORY_GROW: WasmOpcode = 0x40;
pub const EXPR_I8X16_SWIZZLE: WasmOpcode = 0xfd0e;
pub const EXPR_I8X16_SPLAT: WasmOpcode = 0xfd0f;
pub const EXPR_I16X8_SPLAT: WasmOpcode = 0xfd10;
pub const EXPR_I32X4_SPLAT: WasmOpcode = 0xfd11;
pub const EXPR_I64X2_SPLAT: WasmOpcode = 0xfd12;
pub const EXPR_F32X4_SPLAT: WasmOpcode = 0xfd13;
pub const EXPR_F64X2_SPLAT: WasmOpcode = 0xfd14;
pub const EXPR_I8X16_EQ: WasmOpcode = 0xfd23;
pub const EXPR_I8X16_NE: WasmOpcode = 0xfd24;
pub const EXPR_I8X16_LT_S: WasmOpcode = 0xfd25;
pub const EXPR_I8X16_LT_U: WasmOpcode = 0xfd26;
pub const EXPR_I8X16_GT_S: WasmOpcode = 0xfd27;
pub const EXPR_I8X16_GT_U: WasmOpcode = 0xfd28;
pub const EXPR_I8X16_LE_S: WasmOpcode = 0xfd29;
pub const EXPR_I8X16_LE_U: WasmOpcode = 0xfd2a;
pub const EXPR_I8X16_GE_S: WasmOpcode = 0xfd2b;
pub const EXPR_I8X16_GE_U: WasmOpcode = 0xfd2c;
pub const EXPR_I16X8_EQ: WasmOpcode = 0xfd2d;
pub const EXPR_I16X8_NE: WasmOpcode = 0xfd2e;
pub const EXPR_I16X8_LT_S: WasmOpcode = 0xfd2f;
pub const EXPR_I16X8_LT_U: WasmOpcode = 0xfd30;
pub const EXPR_I16X8_GT_S: WasmOpcode = 0xfd31;
pub const EXPR_I16X8_GT_U: WasmOpcode = 0xfd32;
pub const EXPR_I16X8_LE_S: WasmOpcode = 0xfd33;
pub const EXPR_I16X8_LE_U: WasmOpcode = 0xfd34;
pub const EXPR_I16X8_GE_S: WasmOpcode = 0xfd35;
pub const EXPR_I16X8_GE_U: WasmOpcode = 0xfd36;
pub const EXPR_I32X4_EQ: WasmOpcode = 0xfd37;
pub const EXPR_I32X4_NE: WasmOpcode = 0xfd38;
pub const EXPR_I32X4_LT_S: WasmOpcode = 0xfd39;
pub const EXPR_I32X4_LT_U: WasmOpcode = 0xfd3a;
pub const EXPR_I32X4_GT_S: WasmOpcode = 0xfd3b;
pub const EXPR_I32X4_GT_U: WasmOpcode = 0xfd3c;
pub const EXPR_I32X4_LE_S: WasmOpcode = 0xfd3d;
pub const EXPR_I32X4_LE_U: WasmOpcode = 0xfd3e;
pub const EXPR_I32X4_GE_S: WasmOpcode = 0xfd3f;
pub const EXPR_I32X4_GE_U: WasmOpcode = 0xfd40;
pub const EXPR_F32X4_EQ: WasmOpcode = 0xfd41;
pub const EXPR_F32X4_NE: WasmOpcode = 0xfd42;
pub const EXPR_F32X4_LT: WasmOpcode = 0xfd43;
pub const EXPR_F32X4_GT: WasmOpcode = 0xfd44;
pub const EXPR_F32X4_LE: WasmOpcode = 0xfd45;
pub const EXPR_F32X4_GE: WasmOpcode = 0xfd46;
pub const EXPR_F64X2_EQ: WasmOpcode = 0xfd47;
pub const EXPR_F64X2_NE: WasmOpcode = 0xfd48;
pub const EXPR_F64X2_LT: WasmOpcode = 0xfd49;
pub const EXPR_F64X2_GT: WasmOpcode = 0xfd4a;
pub const EXPR_F64X2_LE: WasmOpcode = 0xfd4b;
pub const EXPR_F64X2_GE: WasmOpcode = 0xfd4c;
pub const EXPR_S128_NOT: WasmOpcode = 0xfd4d;
pub const EXPR_S128_AND: WasmOpcode = 0xfd4e;
pub const EXPR_S128_AND_NOT: WasmOpcode = 0xfd4f;
pub const EXPR_S128_OR: WasmOpcode = 0xfd50;
pub const EXPR_S128_XOR: WasmOpcode = 0xfd51;
pub const EXPR_S128_SELECT: WasmOpcode = 0xfd52;
pub const EXPR_V128_ANY_TRUE: WasmOpcode = 0xfd53;
pub const EXPR_F32X4_DEMOTE_F64X2_ZERO: WasmOpcode = 0xfd5e;
pub const EXPR_F64X2_PROMOTE_LOW_F32X4: WasmOpcode = 0xfd5f;
pub const EXPR_I8X16_ABS: WasmOpcode = 0xfd60;
pub const EXPR_I8X16_NEG: WasmOpcode = 0xfd61;
pub const EXPR_I8X16_POPCNT: WasmOpcode = 0xfd62;
pub const EXPR_I8X16_ALL_TRUE: WasmOpcode = 0xfd63;
pub const EXPR_I8X16_BIT_MASK: WasmOpcode = 0xfd64;
pub const EXPR_I8X16_S_CONVERT_I16X8: WasmOpcode = 0xfd65;
pub const EXPR_I8X16_U_CONVERT_I16X8: WasmOpcode = 0xfd66;
pub const EXPR_F32X4_CEIL: WasmOpcode = 0xfd67;
pub const EXPR_F32X4_FLOOR: WasmOpcode = 0xfd68;
pub const EXPR_F32X4_TRUNC: WasmOpcode = 0xfd69;
pub const EXPR_F32X4_NEAREST_INT: WasmOpcode = 0xfd6a;
pub const EXPR_I8X16_SHL: WasmOpcode = 0xfd6b;
pub const EXPR_I8X16_SHR_S: WasmOpcode = 0xfd6c;
pub const EXPR_I8X16_SHR_U: WasmOpcode = 0xfd6d;
pub const EXPR_I8X16_ADD: WasmOpcode = 0xfd6e;
pub const EXPR_I8X16_ADD_SAT_S: WasmOpcode = 0xfd6f;
pub const EXPR_I8X16_ADD_SAT_U: WasmOpcode = 0xfd70;
pub const EXPR_I8X16_SUB: WasmOpcode = 0xfd71;
pub const EXPR_I8X16_SUB_SAT_S: WasmOpcode = 0xfd72;
pub const EXPR_I8X16_SUB_SAT_U: WasmOpcode = 0xfd73;
pub const EXPR_F64X2_CEIL: WasmOpcode = 0xfd74;
pub const EXPR_F64X2_FLOOR: WasmOpcode = 0xfd75;
pub const EXPR_I8X16_MIN_S: WasmOpcode = 0xfd76;
pub const EXPR_I8X16_MIN_U: WasmOpcode = 0xfd77;
pub const EXPR_I8X16_MAX_S: WasmOpcode = 0xfd78;
pub const EXPR_I8X16_MAX_U: WasmOpcode = 0xfd79;
pub const EXPR_F64X2_TRUNC: WasmOpcode = 0xfd7a;
pub const EXPR_I8X16_ROUNDING_AVERAGE_U: WasmOpcode = 0xfd7b;
pub const EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S: WasmOpcode = 0xfd7c;
pub const EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U: WasmOpcode = 0xfd7d;
pub const EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S: WasmOpcode = 0xfd7e;
pub const EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U: WasmOpcode = 0xfd7f;
pub const EXPR_I16X8_ABS: WasmOpcode = 0xfd80;
pub const EXPR_I16X8_NEG: WasmOpcode = 0xfd81;
pub const EXPR_I16X8_Q15_MUL_R_SAT_S: WasmOpcode = 0xfd82;
pub const EXPR_I16X8_ALL_TRUE: WasmOpcode = 0xfd83;
pub const EXPR_I16X8_BIT_MASK: WasmOpcode = 0xfd84;
pub const EXPR_I16X8_S_CONVERT_I32X4: WasmOpcode = 0xfd85;
pub const EXPR_I16X8_U_CONVERT_I32X4: WasmOpcode = 0xfd86;
pub const EXPR_I16X8_S_CONVERT_I8X16_LOW: WasmOpcode = 0xfd87;
pub const EXPR_I16X8_S_CONVERT_I8X16_HIGH: WasmOpcode = 0xfd88;
pub const EXPR_I16X8_U_CONVERT_I8X16_LOW: WasmOpcode = 0xfd89;
pub const EXPR_I16X8_U_CONVERT_I8X16_HIGH: WasmOpcode = 0xfd8a;
pub const EXPR_I16X8_SHL: WasmOpcode = 0xfd8b;
pub const EXPR_I16X8_SHR_S: WasmOpcode = 0xfd8c;
pub const EXPR_I16X8_SHR_U: WasmOpcode = 0xfd8d;
pub const EXPR_I16X8_ADD: WasmOpcode = 0xfd8e;
pub const EXPR_I16X8_ADD_SAT_S: WasmOpcode = 0xfd8f;
pub const EXPR_I16X8_ADD_SAT_U: WasmOpcode = 0xfd90;
pub const EXPR_I16X8_SUB: WasmOpcode = 0xfd91;
pub const EXPR_I16X8_SUB_SAT_S: WasmOpcode = 0xfd92;
pub const EXPR_I16X8_SUB_SAT_U: WasmOpcode = 0xfd93;
pub const EXPR_F64X2_NEAREST_INT: WasmOpcode = 0xfd94;
pub const EXPR_I16X8_MUL: WasmOpcode = 0xfd95;
pub const EXPR_I16X8_MIN_S: WasmOpcode = 0xfd96;
pub const EXPR_I16X8_MIN_U: WasmOpcode = 0xfd97;
pub const EXPR_I16X8_MAX_S: WasmOpcode = 0xfd98;
pub const EXPR_I16X8_MAX_U: WasmOpcode = 0xfd99;
pub const EXPR_I16X8_ROUNDING_AVERAGE_U: WasmOpcode = 0xfd9b;
pub const EXPR_I16X8_EXT_MUL_LOW_I8X16_S: WasmOpcode = 0xfd9c;
pub const EXPR_I16X8_EXT_MUL_HIGH_I8X16_S: WasmOpcode = 0xfd9d;
pub const EXPR_I16X8_EXT_MUL_LOW_I8X16_U: WasmOpcode = 0xfd9e;
pub const EXPR_I16X8_EXT_MUL_HIGH_I8X16_U: WasmOpcode = 0xfd9f;
pub const EXPR_I32X4_ABS: WasmOpcode = 0xfda0;
pub const EXPR_I32X4_NEG: WasmOpcode = 0xfda1;
pub const EXPR_I32X4_ALL_TRUE: WasmOpcode = 0xfda3;
pub const EXPR_I32X4_BIT_MASK: WasmOpcode = 0xfda4;
pub const EXPR_I32X4_S_CONVERT_I16X8_LOW: WasmOpcode = 0xfda7;
pub const EXPR_I32X4_S_CONVERT_I16X8_HIGH: WasmOpcode = 0xfda8;
pub const EXPR_I32X4_U_CONVERT_I16X8_LOW: WasmOpcode = 0xfda9;
pub const EXPR_I32X4_U_CONVERT_I16X8_HIGH: WasmOpcode = 0xfdaa;
pub const EXPR_I32X4_SHL: WasmOpcode = 0xfdab;
pub const EXPR_I32X4_SHR_S: WasmOpcode = 0xfdac;
pub const EXPR_I32X4_SHR_U: WasmOpcode = 0xfdad;
pub const EXPR_I32X4_ADD: WasmOpcode = 0xfdae;
pub const EXPR_I32X4_SUB: WasmOpcode = 0xfdb1;
pub const EXPR_I32X4_MUL: WasmOpcode = 0xfdb5;
pub const EXPR_I32X4_MIN_S: WasmOpcode = 0xfdb6;
pub const EXPR_I32X4_MIN_U: WasmOpcode = 0xfdb7;
pub const EXPR_I32X4_MAX_S: WasmOpcode = 0xfdb8;
pub const EXPR_I32X4_MAX_U: WasmOpcode = 0xfdb9;
pub const EXPR_I32X4_DOT_I16X8_S: WasmOpcode = 0xfdba;
pub const EXPR_I32X4_EXT_MUL_LOW_I16X8_S: WasmOpcode = 0xfdbc;
pub const EXPR_I32X4_EXT_MUL_HIGH_I16X8_S: WasmOpcode = 0xfdbd;
pub const EXPR_I32X4_EXT_MUL_LOW_I16X8_U: WasmOpcode = 0xfdbe;
pub const EXPR_I32X4_EXT_MUL_HIGH_I16X8_U: WasmOpcode = 0xfdbf;
pub const EXPR_I64X2_ABS: WasmOpcode = 0xfdc0;
pub const EXPR_I64X2_NEG: WasmOpcode = 0xfdc1;
pub const EXPR_I64X2_ALL_TRUE: WasmOpcode = 0xfdc3;
pub const EXPR_I64X2_BIT_MASK: WasmOpcode = 0xfdc4;
pub const EXPR_I64X2_S_CONVERT_I32X4_LOW: WasmOpcode = 0xfdc7;
pub const EXPR_I64X2_S_CONVERT_I32X4_HIGH: WasmOpcode = 0xfdc8;
pub const EXPR_I64X2_U_CONVERT_I32X4_LOW: WasmOpcode = 0xfdc9;
pub const EXPR_I64X2_U_CONVERT_I32X4_HIGH: WasmOpcode = 0xfdca;
pub const EXPR_I64X2_SHL: WasmOpcode = 0xfdcb;
pub const EXPR_I64X2_SHR_S: WasmOpcode = 0xfdcc;
pub const EXPR_I64X2_SHR_U: WasmOpcode = 0xfdcd;
pub const EXPR_I64X2_ADD: WasmOpcode = 0xfdce;
pub const EXPR_I64X2_SUB: WasmOpcode = 0xfdd1;
pub const EXPR_I64X2_MUL: WasmOpcode = 0xfdd5;
pub const EXPR_I64X2_EQ: WasmOpcode = 0xfdd6;
pub const EXPR_I64X2_NE: WasmOpcode = 0xfdd7;
pub const EXPR_I64X2_LT_S: WasmOpcode = 0xfdd8;
pub const EXPR_I64X2_GT_S: WasmOpcode = 0xfdd9;
pub const EXPR_I64X2_LE_S: WasmOpcode = 0xfdda;
pub const EXPR_I64X2_GE_S: WasmOpcode = 0xfddb;
pub const EXPR_I64X2_EXT_MUL_LOW_I32X4_S: WasmOpcode = 0xfddc;
pub const EXPR_I64X2_EXT_MUL_HIGH_I32X4_S: WasmOpcode = 0xfddd;
pub const EXPR_I64X2_EXT_MUL_LOW_I32X4_U: WasmOpcode = 0xfdde;
pub const EXPR_I64X2_EXT_MUL_HIGH_I32X4_U: WasmOpcode = 0xfddf;
pub const EXPR_F32X4_ABS: WasmOpcode = 0xfde0;
pub const EXPR_F32X4_NEG: WasmOpcode = 0xfde1;
pub const EXPR_F32X4_SQRT: WasmOpcode = 0xfde3;
pub const EXPR_F32X4_ADD: WasmOpcode = 0xfde4;
pub const EXPR_F32X4_SUB: WasmOpcode = 0xfde5;
pub const EXPR_F32X4_MUL: WasmOpcode = 0xfde6;
pub const EXPR_F32X4_DIV: WasmOpcode = 0xfde7;
pub const EXPR_F32X4_MIN: WasmOpcode = 0xfde8;
pub const EXPR_F32X4_MAX: WasmOpcode = 0xfde9;
pub const EXPR_F32X4_PMIN: WasmOpcode = 0xfdea;
pub const EXPR_F32X4_PMAX: WasmOpcode = 0xfdeb;
pub const EXPR_F64X2_ABS: WasmOpcode = 0xfdec;
pub const EXPR_F64X2_NEG: WasmOpcode = 0xfded;
pub const EXPR_F64X2_SQRT: WasmOpcode = 0xfdef;
pub const EXPR_F64X2_ADD: WasmOpcode = 0xfdf0;
pub const EXPR_F64X2_SUB: WasmOpcode = 0xfdf1;
pub const EXPR_F64X2_MUL: WasmOpcode = 0xfdf2;
pub const EXPR_F64X2_DIV: WasmOpcode = 0xfdf3;
pub const EXPR_F64X2_MIN: WasmOpcode = 0xfdf4;
pub const EXPR_F64X2_MAX: WasmOpcode = 0xfdf5;
pub const EXPR_F64X2_PMIN: WasmOpcode = 0xfdf6;
pub const EXPR_F64X2_PMAX: WasmOpcode = 0xfdf7;
pub const EXPR_I32X4_S_CONVERT_F32X4: WasmOpcode = 0xfdf8;
pub const EXPR_I32X4_U_CONVERT_F32X4: WasmOpcode = 0xfdf9;
pub const EXPR_F32X4_S_CONVERT_I32X4: WasmOpcode = 0xfdfa;
pub const EXPR_F32X4_U_CONVERT_I32X4: WasmOpcode = 0xfdfb;
pub const EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO: WasmOpcode = 0xfdfc;
pub const EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO: WasmOpcode = 0xfdfd;
pub const EXPR_F64X2_CONVERT_LOW_I32X4_S: WasmOpcode = 0xfdfe;
pub const EXPR_F64X2_CONVERT_LOW_I32X4_U: WasmOpcode = 0xfdff;
pub const EXPR_I8X16_RELAXED_SWIZZLE: WasmOpcode = 0xfd100;
pub const EXPR_I32X4_RELAXED_TRUNC_F32X4_S: WasmOpcode = 0xfd101;
pub const EXPR_I32X4_RELAXED_TRUNC_F32X4_U: WasmOpcode = 0xfd102;
pub const EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO: WasmOpcode = 0xfd103;
pub const EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO: WasmOpcode = 0xfd104;
pub const EXPR_F32X4_QFMA: WasmOpcode = 0xfd105;
pub const EXPR_F32X4_QFMS: WasmOpcode = 0xfd106;
pub const EXPR_F64X2_QFMA: WasmOpcode = 0xfd107;
pub const EXPR_F64X2_QFMS: WasmOpcode = 0xfd108;
pub const EXPR_I8X16_RELAXED_LANE_SELECT: WasmOpcode = 0xfd109;
pub const EXPR_I16X8_RELAXED_LANE_SELECT: WasmOpcode = 0xfd10a;
pub const EXPR_I32X4_RELAXED_LANE_SELECT: WasmOpcode = 0xfd10b;
pub const EXPR_I64X2_RELAXED_LANE_SELECT: WasmOpcode = 0xfd10c;
pub const EXPR_F32X4_RELAXED_MIN: WasmOpcode = 0xfd10d;
pub const EXPR_F32X4_RELAXED_MAX: WasmOpcode = 0xfd10e;
pub const EXPR_F64X2_RELAXED_MIN: WasmOpcode = 0xfd10f;
pub const EXPR_F64X2_RELAXED_MAX: WasmOpcode = 0xfd110;
pub const EXPR_I16X8_RELAXED_Q15_MUL_RS: WasmOpcode = 0xfd111;
pub const EXPR_I16X8_DOT_I8X16_I7X16_S: WasmOpcode = 0xfd112;
pub const EXPR_I32X4_DOT_I8X16_I7X16_ADD_S: WasmOpcode = 0xfd113;
pub const EXPR_F16X8_SPLAT: WasmOpcode = 0xfd120;
pub const EXPR_F16X8_ABS: WasmOpcode = 0xfd130;
pub const EXPR_F16X8_NEG: WasmOpcode = 0xfd131;
pub const EXPR_F16X8_SQRT: WasmOpcode = 0xfd132;
pub const EXPR_F16X8_CEIL: WasmOpcode = 0xfd133;
pub const EXPR_F16X8_FLOOR: WasmOpcode = 0xfd134;
pub const EXPR_F16X8_TRUNC: WasmOpcode = 0xfd135;
pub const EXPR_F16X8_NEAREST_INT: WasmOpcode = 0xfd136;
pub const EXPR_F16X8_EQ: WasmOpcode = 0xfd137;
pub const EXPR_F16X8_NE: WasmOpcode = 0xfd138;
pub const EXPR_F16X8_LT: WasmOpcode = 0xfd139;
pub const EXPR_F16X8_GT: WasmOpcode = 0xfd13a;
pub const EXPR_F16X8_LE: WasmOpcode = 0xfd13b;
pub const EXPR_F16X8_GE: WasmOpcode = 0xfd13c;
pub const EXPR_F16X8_ADD: WasmOpcode = 0xfd13d;
pub const EXPR_F16X8_SUB: WasmOpcode = 0xfd13e;
pub const EXPR_F16X8_MUL: WasmOpcode = 0xfd13f;
pub const EXPR_F16X8_DIV: WasmOpcode = 0xfd140;
pub const EXPR_F16X8_MIN: WasmOpcode = 0xfd141;
pub const EXPR_F16X8_MAX: WasmOpcode = 0xfd142;
pub const EXPR_F16X8_PMIN: WasmOpcode = 0xfd143;
pub const EXPR_F16X8_PMAX: WasmOpcode = 0xfd144;
pub const EXPR_I16X8_S_CONVERT_F16X8: WasmOpcode = 0xfd145;
pub const EXPR_I16X8_U_CONVERT_F16X8: WasmOpcode = 0xfd146;
pub const EXPR_F16X8_S_CONVERT_I16X8: WasmOpcode = 0xfd147;
pub const EXPR_F16X8_U_CONVERT_I16X8: WasmOpcode = 0xfd148;
pub const EXPR_F16X8_DEMOTE_F32X4_ZERO: WasmOpcode = 0xfd149;
pub const EXPR_F16X8_DEMOTE_F64X2_ZERO: WasmOpcode = 0xfd14a;
pub const EXPR_F32X4_PROMOTE_LOW_F16X8: WasmOpcode = 0xfd14b;
pub const EXPR_F16X8_QFMA: WasmOpcode = 0xfd14e;
pub const EXPR_F16X8_QFMS: WasmOpcode = 0xfd14f;
pub const EXPR_I8X16_EXTRACT_LANE_S: WasmOpcode = 0xfd15;
pub const EXPR_I8X16_EXTRACT_LANE_U: WasmOpcode = 0xfd16;
pub const EXPR_I16X8_EXTRACT_LANE_S: WasmOpcode = 0xfd18;
pub const EXPR_I16X8_EXTRACT_LANE_U: WasmOpcode = 0xfd19;
pub const EXPR_I32X4_EXTRACT_LANE: WasmOpcode = 0xfd1b;
pub const EXPR_I64X2_EXTRACT_LANE: WasmOpcode = 0xfd1d;
pub const EXPR_F32X4_EXTRACT_LANE: WasmOpcode = 0xfd1f;
pub const EXPR_F64X2_EXTRACT_LANE: WasmOpcode = 0xfd21;
pub const EXPR_F16X8_EXTRACT_LANE: WasmOpcode = 0xfd121;
pub const EXPR_I8X16_REPLACE_LANE: WasmOpcode = 0xfd17;
pub const EXPR_I16X8_REPLACE_LANE: WasmOpcode = 0xfd1a;
pub const EXPR_I32X4_REPLACE_LANE: WasmOpcode = 0xfd1c;
pub const EXPR_I64X2_REPLACE_LANE: WasmOpcode = 0xfd1e;
pub const EXPR_F32X4_REPLACE_LANE: WasmOpcode = 0xfd20;
pub const EXPR_F64X2_REPLACE_LANE: WasmOpcode = 0xfd22;
pub const EXPR_F16X8_REPLACE_LANE: WasmOpcode = 0xfd122;
pub const EXPR_I8X16_SHUFFLE: WasmOpcode = 0xfd0d;
pub const EXPR_S128_LOAD_MEM: WasmOpcode = 0xfd00;
pub const EXPR_S128_LOAD8X8_S: WasmOpcode = 0xfd01;
pub const EXPR_S128_LOAD8X8_U: WasmOpcode = 0xfd02;
pub const EXPR_S128_LOAD16X4_S: WasmOpcode = 0xfd03;
pub const EXPR_S128_LOAD16X4_U: WasmOpcode = 0xfd04;
pub const EXPR_S128_LOAD32X2_S: WasmOpcode = 0xfd05;
pub const EXPR_S128_LOAD32X2_U: WasmOpcode = 0xfd06;
pub const EXPR_S128_LOAD8_SPLAT: WasmOpcode = 0xfd07;
pub const EXPR_S128_LOAD16_SPLAT: WasmOpcode = 0xfd08;
pub const EXPR_S128_LOAD32_SPLAT: WasmOpcode = 0xfd09;
pub const EXPR_S128_LOAD64_SPLAT: WasmOpcode = 0xfd0a;
pub const EXPR_S128_STORE_MEM: WasmOpcode = 0xfd0b;
pub const EXPR_S128_LOAD32_ZERO: WasmOpcode = 0xfd5c;
pub const EXPR_S128_LOAD64_ZERO: WasmOpcode = 0xfd5d;
pub const EXPR_S128_LOAD8_LANE: WasmOpcode = 0xfd54;
pub const EXPR_S128_LOAD16_LANE: WasmOpcode = 0xfd55;
pub const EXPR_S128_LOAD32_LANE: WasmOpcode = 0xfd56;
pub const EXPR_S128_LOAD64_LANE: WasmOpcode = 0xfd57;
pub const EXPR_S128_STORE8_LANE: WasmOpcode = 0xfd58;
pub const EXPR_S128_STORE16_LANE: WasmOpcode = 0xfd59;
pub const EXPR_S128_STORE32_LANE: WasmOpcode = 0xfd5a;
pub const EXPR_S128_STORE64_LANE: WasmOpcode = 0xfd5b;
pub const EXPR_S128_CONST: WasmOpcode = 0xfd0c;
pub const EXPR_ATOMIC_NOTIFY: WasmOpcode = 0xfe00;
pub const EXPR_I32_ATOMIC_WAIT: WasmOpcode = 0xfe01;
pub const EXPR_I64_ATOMIC_WAIT: WasmOpcode = 0xfe02;
pub const EXPR_I32_ATOMIC_LOAD: WasmOpcode = 0xfe10;
pub const EXPR_I64_ATOMIC_LOAD: WasmOpcode = 0xfe11;
pub const EXPR_I32_ATOMIC_LOAD8_U: WasmOpcode = 0xfe12;
pub const EXPR_I32_ATOMIC_LOAD16_U: WasmOpcode = 0xfe13;
pub const EXPR_I64_ATOMIC_LOAD8_U: WasmOpcode = 0xfe14;
pub const EXPR_I64_ATOMIC_LOAD16_U: WasmOpcode = 0xfe15;
pub const EXPR_I64_ATOMIC_LOAD32_U: WasmOpcode = 0xfe16;
pub const EXPR_I32_ATOMIC_STORE: WasmOpcode = 0xfe17;
pub const EXPR_I64_ATOMIC_STORE: WasmOpcode = 0xfe18;
pub const EXPR_I32_ATOMIC_STORE8_U: WasmOpcode = 0xfe19;
pub const EXPR_I32_ATOMIC_STORE16_U: WasmOpcode = 0xfe1a;
pub const EXPR_I64_ATOMIC_STORE8_U: WasmOpcode = 0xfe1b;
pub const EXPR_I64_ATOMIC_STORE16_U: WasmOpcode = 0xfe1c;
pub const EXPR_I64_ATOMIC_STORE32_U: WasmOpcode = 0xfe1d;
pub const EXPR_I32_ATOMIC_ADD: WasmOpcode = 0xfe1e;
pub const EXPR_I64_ATOMIC_ADD: WasmOpcode = 0xfe1f;
pub const EXPR_I32_ATOMIC_ADD8_U: WasmOpcode = 0xfe20;
pub const EXPR_I32_ATOMIC_ADD16_U: WasmOpcode = 0xfe21;
pub const EXPR_I64_ATOMIC_ADD8_U: WasmOpcode = 0xfe22;
pub const EXPR_I64_ATOMIC_ADD16_U: WasmOpcode = 0xfe23;
pub const EXPR_I64_ATOMIC_ADD32_U: WasmOpcode = 0xfe24;
pub const EXPR_I32_ATOMIC_SUB: WasmOpcode = 0xfe25;
pub const EXPR_I64_ATOMIC_SUB: WasmOpcode = 0xfe26;
pub const EXPR_I32_ATOMIC_SUB8_U: WasmOpcode = 0xfe27;
pub const EXPR_I32_ATOMIC_SUB16_U: WasmOpcode = 0xfe28;
pub const EXPR_I64_ATOMIC_SUB8_U: WasmOpcode = 0xfe29;
pub const EXPR_I64_ATOMIC_SUB16_U: WasmOpcode = 0xfe2a;
pub const EXPR_I64_ATOMIC_SUB32_U: WasmOpcode = 0xfe2b;
pub const EXPR_I32_ATOMIC_AND: WasmOpcode = 0xfe2c;
pub const EXPR_I64_ATOMIC_AND: WasmOpcode = 0xfe2d;
pub const EXPR_I32_ATOMIC_AND8_U: WasmOpcode = 0xfe2e;
pub const EXPR_I32_ATOMIC_AND16_U: WasmOpcode = 0xfe2f;
pub const EXPR_I64_ATOMIC_AND8_U: WasmOpcode = 0xfe30;
pub const EXPR_I64_ATOMIC_AND16_U: WasmOpcode = 0xfe31;
pub const EXPR_I64_ATOMIC_AND32_U: WasmOpcode = 0xfe32;
pub const EXPR_I32_ATOMIC_OR: WasmOpcode = 0xfe33;
pub const EXPR_I64_ATOMIC_OR: WasmOpcode = 0xfe34;
pub const EXPR_I32_ATOMIC_OR8_U: WasmOpcode = 0xfe35;
pub const EXPR_I32_ATOMIC_OR16_U: WasmOpcode = 0xfe36;
pub const EXPR_I64_ATOMIC_OR8_U: WasmOpcode = 0xfe37;
pub const EXPR_I64_ATOMIC_OR16_U: WasmOpcode = 0xfe38;
pub const EXPR_I64_ATOMIC_OR32_U: WasmOpcode = 0xfe39;
pub const EXPR_I32_ATOMIC_XOR: WasmOpcode = 0xfe3a;
pub const EXPR_I64_ATOMIC_XOR: WasmOpcode = 0xfe3b;
pub const EXPR_I32_ATOMIC_XOR8_U: WasmOpcode = 0xfe3c;
pub const EXPR_I32_ATOMIC_XOR16_U: WasmOpcode = 0xfe3d;
pub const EXPR_I64_ATOMIC_XOR8_U: WasmOpcode = 0xfe3e;
pub const EXPR_I64_ATOMIC_XOR16_U: WasmOpcode = 0xfe3f;
pub const EXPR_I64_ATOMIC_XOR32_U: WasmOpcode = 0xfe40;
pub const EXPR_I32_ATOMIC_EXCHANGE: WasmOpcode = 0xfe41;
pub const EXPR_I64_ATOMIC_EXCHANGE: WasmOpcode = 0xfe42;
pub const EXPR_I32_ATOMIC_EXCHANGE8_U: WasmOpcode = 0xfe43;
pub const EXPR_I32_ATOMIC_EXCHANGE16_U: WasmOpcode = 0xfe44;
pub const EXPR_I64_ATOMIC_EXCHANGE8_U: WasmOpcode = 0xfe45;
pub const EXPR_I64_ATOMIC_EXCHANGE16_U: WasmOpcode = 0xfe46;
pub const EXPR_I64_ATOMIC_EXCHANGE32_U: WasmOpcode = 0xfe47;
pub const EXPR_I32_ATOMIC_COMPARE_EXCHANGE: WasmOpcode = 0xfe48;
pub const EXPR_I64_ATOMIC_COMPARE_EXCHANGE: WasmOpcode = 0xfe49;
pub const EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U: WasmOpcode = 0xfe4a;
pub const EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U: WasmOpcode = 0xfe4b;
pub const EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U: WasmOpcode = 0xfe4c;
pub const EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U: WasmOpcode = 0xfe4d;
pub const EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U: WasmOpcode = 0xfe4e;
pub const EXPR_ATOMIC_FENCE: WasmOpcode = 0xfe03;
pub const EXPR_I32_S_CONVERT_SAT_F32: WasmOpcode = 0xfc00;
pub const EXPR_I32_U_CONVERT_SAT_F32: WasmOpcode = 0xfc01;
pub const EXPR_I32_S_CONVERT_SAT_F64: WasmOpcode = 0xfc02;
pub const EXPR_I32_U_CONVERT_SAT_F64: WasmOpcode = 0xfc03;
pub const EXPR_I64_S_CONVERT_SAT_F32: WasmOpcode = 0xfc04;
pub const EXPR_I64_U_CONVERT_SAT_F32: WasmOpcode = 0xfc05;
pub const EXPR_I64_S_CONVERT_SAT_F64: WasmOpcode = 0xfc06;
pub const EXPR_I64_U_CONVERT_SAT_F64: WasmOpcode = 0xfc07;
pub const EXPR_DATA_DROP: WasmOpcode = 0xfc09;
pub const EXPR_TABLE_INIT: WasmOpcode = 0xfc0c;
pub const EXPR_ELEM_DROP: WasmOpcode = 0xfc0d;
pub const EXPR_TABLE_COPY: WasmOpcode = 0xfc0e;
pub const EXPR_TABLE_SIZE: WasmOpcode = 0xfc10;
pub const EXPR_I64_ADD128: WasmOpcode = 0xfc13;
pub const EXPR_I64_SUB128: WasmOpcode = 0xfc14;
pub const EXPR_I64_MUL_WIDE_S: WasmOpcode = 0xfc15;
pub const EXPR_I64_MUL_WIDE_U: WasmOpcode = 0xfc16;
pub const EXPR_MEMORY_INIT: WasmOpcode = 0xfc08;
pub const EXPR_MEMORY_COPY: WasmOpcode = 0xfc0a;
pub const EXPR_MEMORY_FILL: WasmOpcode = 0xfc0b;
pub const EXPR_TABLE_GROW: WasmOpcode = 0xfc0f;
pub const EXPR_TABLE_FILL: WasmOpcode = 0xfc11;
pub const EXPR_STRUCT_NEW: WasmOpcode = 0xfb00;
pub const EXPR_STRUCT_NEW_DEFAULT: WasmOpcode = 0xfb01;
pub const EXPR_STRUCT_GET: WasmOpcode = 0xfb02;
pub const EXPR_STRUCT_GET_S: WasmOpcode = 0xfb03;
pub const EXPR_STRUCT_GET_U: WasmOpcode = 0xfb04;
pub const EXPR_STRUCT_SET: WasmOpcode = 0xfb05;
pub const EXPR_ARRAY_NEW: WasmOpcode = 0xfb06;
pub const EXPR_ARRAY_NEW_DEFAULT: WasmOpcode = 0xfb07;
pub const EXPR_ARRAY_NEW_FIXED: WasmOpcode = 0xfb08;
pub const EXPR_ARRAY_NEW_DATA: WasmOpcode = 0xfb09;
pub const EXPR_ARRAY_NEW_ELEM: WasmOpcode = 0xfb0a;
pub const EXPR_ARRAY_GET: WasmOpcode = 0xfb0b;
pub const EXPR_ARRAY_GET_S: WasmOpcode = 0xfb0c;
pub const EXPR_ARRAY_GET_U: WasmOpcode = 0xfb0d;
pub const EXPR_ARRAY_SET: WasmOpcode = 0xfb0e;
pub const EXPR_ARRAY_LEN: WasmOpcode = 0xfb0f;
pub const EXPR_ARRAY_FILL: WasmOpcode = 0xfb10;
pub const EXPR_ARRAY_COPY: WasmOpcode = 0xfb11;
pub const EXPR_ARRAY_INIT_DATA: WasmOpcode = 0xfb12;
pub const EXPR_ARRAY_INIT_ELEM: WasmOpcode = 0xfb13;
pub const EXPR_REF_TEST: WasmOpcode = 0xfb14;
pub const EXPR_REF_TEST_NULL: WasmOpcode = 0xfb15;
pub const EXPR_REF_CAST: WasmOpcode = 0xfb16;
pub const EXPR_REF_CAST_NULL: WasmOpcode = 0xfb17;
pub const EXPR_BR_ON_CAST: WasmOpcode = 0xfb18;
pub const EXPR_BR_ON_CAST_FAIL: WasmOpcode = 0xfb19;
pub const EXPR_ANY_CONVERT_EXTERN: WasmOpcode = 0xfb1a;
pub const EXPR_EXTERN_CONVERT_ANY: WasmOpcode = 0xfb1b;
pub const EXPR_REF_I31: WasmOpcode = 0xfb1c;
pub const EXPR_I31_GET_S: WasmOpcode = 0xfb1d;
pub const EXPR_I31_GET_U: WasmOpcode = 0xfb1e;
pub const EXPR_REF_I31_SHARED: WasmOpcode = 0xfb1f;
pub const EXPR_STRUCT_NEW_DESC: WasmOpcode = 0xfb20;
pub const EXPR_STRUCT_NEW_DEFAULT_DESC: WasmOpcode = 0xfb21;
pub const EXPR_REF_GET_DESC: WasmOpcode = 0xfb22;
pub const EXPR_REF_CAST_DESC_EQ: WasmOpcode = 0xfb23;
pub const EXPR_REF_CAST_DESC_EQ_NULL: WasmOpcode = 0xfb24;
pub const EXPR_BR_ON_CAST_DESC_EQ: WasmOpcode = 0xfb25;
pub const EXPR_BR_ON_CAST_DESC_EQ_FAIL: WasmOpcode = 0xfb26;
pub const EXPR_REF_CAST_NOP: WasmOpcode = 0xfb4c;
pub const EXPR_STRING_NEW_UTF8: WasmOpcode = 0xfb80;
pub const EXPR_STRING_NEW_WTF16: WasmOpcode = 0xfb81;
pub const EXPR_STRING_CONST: WasmOpcode = 0xfb82;
pub const EXPR_STRING_MEASURE_UTF8: WasmOpcode = 0xfb83;
pub const EXPR_STRING_MEASURE_WTF8: WasmOpcode = 0xfb84;
pub const EXPR_STRING_MEASURE_WTF16: WasmOpcode = 0xfb85;
pub const EXPR_STRING_ENCODE_UTF8: WasmOpcode = 0xfb86;
pub const EXPR_STRING_ENCODE_WTF16: WasmOpcode = 0xfb87;
pub const EXPR_STRING_CONCAT: WasmOpcode = 0xfb88;
pub const EXPR_STRING_EQ: WasmOpcode = 0xfb89;
pub const EXPR_STRING_IS_USV_SEQUENCE: WasmOpcode = 0xfb8a;
pub const EXPR_STRING_NEW_LOSSY_UTF8: WasmOpcode = 0xfb8b;
pub const EXPR_STRING_NEW_WTF8: WasmOpcode = 0xfb8c;
pub const EXPR_STRING_ENCODE_LOSSY_UTF8: WasmOpcode = 0xfb8d;
pub const EXPR_STRING_ENCODE_WTF8: WasmOpcode = 0xfb8e;
pub const EXPR_STRING_NEW_UTF8_TRY: WasmOpcode = 0xfb8f;
pub const EXPR_STRING_AS_WTF8: WasmOpcode = 0xfb90;
pub const EXPR_STRING_VIEW_WTF8_ADVANCE: WasmOpcode = 0xfb91;
pub const EXPR_STRING_VIEW_WTF8_ENCODE_UTF8: WasmOpcode = 0xfb92;
pub const EXPR_STRING_VIEW_WTF8_SLICE: WasmOpcode = 0xfb93;
pub const EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8: WasmOpcode = 0xfb94;
pub const EXPR_STRING_VIEW_WTF8_ENCODE_WTF8: WasmOpcode = 0xfb95;
pub const EXPR_STRING_AS_WTF16: WasmOpcode = 0xfb98;
pub const EXPR_STRING_VIEW_WTF16_LENGTH: WasmOpcode = 0xfb99;
pub const EXPR_STRING_VIEW_WTF16_GET_CODEUNIT: WasmOpcode = 0xfb9a;
pub const EXPR_STRING_VIEW_WTF16_ENCODE: WasmOpcode = 0xfb9b;
pub const EXPR_STRING_VIEW_WTF16_SLICE: WasmOpcode = 0xfb9c;
pub const EXPR_STRING_AS_ITER: WasmOpcode = 0xfba0;
pub const EXPR_STRING_VIEW_ITER_NEXT: WasmOpcode = 0xfba1;
pub const EXPR_STRING_VIEW_ITER_ADVANCE: WasmOpcode = 0xfba2;
pub const EXPR_STRING_VIEW_ITER_REWIND: WasmOpcode = 0xfba3;
pub const EXPR_STRING_VIEW_ITER_SLICE: WasmOpcode = 0xfba4;
pub const EXPR_STRING_COMPARE: WasmOpcode = 0xfba8;
pub const EXPR_STRING_FROM_CODE_POINT: WasmOpcode = 0xfba9;
pub const EXPR_STRING_HASH: WasmOpcode = 0xfbaa;
pub const EXPR_STRING_NEW_UTF8_ARRAY: WasmOpcode = 0xfbb0;
pub const EXPR_STRING_NEW_WTF16_ARRAY: WasmOpcode = 0xfbb1;
pub const EXPR_STRING_ENCODE_UTF8_ARRAY: WasmOpcode = 0xfbb2;
pub const EXPR_STRING_ENCODE_WTF16_ARRAY: WasmOpcode = 0xfbb3;
pub const EXPR_STRING_NEW_LOSSY_UTF8_ARRAY: WasmOpcode = 0xfbb4;
pub const EXPR_STRING_NEW_WTF8_ARRAY: WasmOpcode = 0xfbb5;
pub const EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY: WasmOpcode = 0xfbb6;
pub const EXPR_STRING_ENCODE_WTF8_ARRAY: WasmOpcode = 0xfbb7;
pub const EXPR_STRING_NEW_UTF8_ARRAY_TRY: WasmOpcode = 0xfbb8;
pub const EXPR_PAUSE: WasmOpcode = 0xfe04;
pub const EXPR_STRUCT_WAIT: WasmOpcode = 0xfe05;
pub const EXPR_WAITQUEUE_NOTIFY: WasmOpcode = 0xfe06;
pub const EXPR_WAITQUEUE_NEW: WasmOpcode = 0xfe07;
pub const EXPR_ARRAY_WAIT: WasmOpcode = 0xfe08;
pub const EXPR_PUBLISH: WasmOpcode = 0xfe0f;
pub const EXPR_STRUCT_ATOMIC_GET: WasmOpcode = 0xfe5c;
pub const EXPR_STRUCT_ATOMIC_GET_S: WasmOpcode = 0xfe5d;
pub const EXPR_STRUCT_ATOMIC_GET_U: WasmOpcode = 0xfe5e;
pub const EXPR_STRUCT_ATOMIC_SET: WasmOpcode = 0xfe5f;
pub const EXPR_STRUCT_ATOMIC_ADD: WasmOpcode = 0xfe60;
pub const EXPR_STRUCT_ATOMIC_SUB: WasmOpcode = 0xfe61;
pub const EXPR_STRUCT_ATOMIC_AND: WasmOpcode = 0xfe62;
pub const EXPR_STRUCT_ATOMIC_OR: WasmOpcode = 0xfe63;
pub const EXPR_STRUCT_ATOMIC_XOR: WasmOpcode = 0xfe64;
pub const EXPR_STRUCT_ATOMIC_EXCHANGE: WasmOpcode = 0xfe65;
pub const EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE: WasmOpcode = 0xfe66;
pub const EXPR_ARRAY_ATOMIC_GET: WasmOpcode = 0xfe67;
pub const EXPR_ARRAY_ATOMIC_GET_S: WasmOpcode = 0xfe68;
pub const EXPR_ARRAY_ATOMIC_GET_U: WasmOpcode = 0xfe69;
pub const EXPR_ARRAY_ATOMIC_SET: WasmOpcode = 0xfe6a;
pub const EXPR_ARRAY_ATOMIC_ADD: WasmOpcode = 0xfe6b;
pub const EXPR_ARRAY_ATOMIC_SUB: WasmOpcode = 0xfe6c;
pub const EXPR_ARRAY_ATOMIC_AND: WasmOpcode = 0xfe6d;
pub const EXPR_ARRAY_ATOMIC_OR: WasmOpcode = 0xfe6e;
pub const EXPR_ARRAY_ATOMIC_XOR: WasmOpcode = 0xfe6f;
pub const EXPR_ARRAY_ATOMIC_EXCHANGE: WasmOpcode = 0xfe70;
pub const EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE: WasmOpcode = 0xfe71;
pub const EXPR_I32_S_EXTEND_I8: WasmOpcode = 0xc0;
pub const EXPR_I32_S_EXTEND_I16: WasmOpcode = 0xc1;
pub const EXPR_I64_S_EXTEND_I8: WasmOpcode = 0xc2;
pub const EXPR_I64_S_EXTEND_I16: WasmOpcode = 0xc3;
pub const EXPR_I64_S_EXTEND_I32: WasmOpcode = 0xc4;
pub const EXPR_CONT_NEW: WasmOpcode = 0xe0;
pub const EXPR_CONT_BIND: WasmOpcode = 0xe1;
pub const EXPR_SUSPEND: WasmOpcode = 0xe2;
pub const EXPR_RESUME: WasmOpcode = 0xe3;
pub const EXPR_RESUME_THROW: WasmOpcode = 0xe4;
pub const EXPR_RESUME_THROW_REF: WasmOpcode = 0xe5;
pub const EXPR_SWITCH: WasmOpcode = 0xe6;
pub const GC_PREFIX: WasmOpcode = 0xfb;
pub const NUMERIC_PREFIX: WasmOpcode = 0xfc;
pub const SIMD_PREFIX: WasmOpcode = 0xfd;
pub const ATOMIC_PREFIX: WasmOpcode = 0xfe;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrapReason {
    TrapUnreachable,
    TrapMemOutOfBounds,
    TrapUnalignedAccess,
    TrapDivByZero,
    TrapDivUnrepresentable,
    TrapRemByZero,
    TrapFloatUnrepresentable,
    TrapNullFunc,
    TrapFuncSigMismatch,
    TrapDataSegmentOutOfBounds,
    TrapElementSegmentOutOfBounds,
    TrapTableOutOfBounds,
    TrapRethrowNull,
    TrapNullDereference,
    TrapIllegalCast,
    TrapArrayOutOfBounds,
    TrapArrayTooLarge,
    TrapResume,
    TrapSuspend,
    TrapSwitch,
    TrapStringOffsetOutOfBounds,
    TrapCount,
}

/// A collection of opcode-related static methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOpcodes {
    pub _empty: u8,
}

impl WasmOpcodes {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn opcode_name(opcode: WasmOpcode) -> *const i8 {
        match opcode {
            EXPR_UNREACHABLE => return c"unreachable".as_ptr(),
            EXPR_NOP => return c"nop".as_ptr(),
            EXPR_BLOCK => return c"block".as_ptr(),
            EXPR_LOOP => return c"loop".as_ptr(),
            EXPR_IF => return c"if".as_ptr(),
            EXPR_ELSE => return c"else".as_ptr(),
            EXPR_TRY => return c"try".as_ptr(),
            EXPR_CATCH => return c"catch".as_ptr(),
            EXPR_THROW => return c"throw".as_ptr(),
            EXPR_RETHROW => return c"rethrow".as_ptr(),
            EXPR_TRY_TABLE => return c"try_table".as_ptr(),
            EXPR_THROW_REF => return c"throw_ref".as_ptr(),
            EXPR_END => return c"end".as_ptr(),
            EXPR_BR => return c"br".as_ptr(),
            EXPR_BR_IF => return c"br_if".as_ptr(),
            EXPR_BR_TABLE => return c"br_table".as_ptr(),
            EXPR_RETURN => return c"return".as_ptr(),
            EXPR_DELEGATE => return c"delegate".as_ptr(),
            EXPR_CATCH_ALL => return c"catch_all".as_ptr(),
            EXPR_BR_ON_NULL => return c"br_on_null".as_ptr(),
            EXPR_BR_ON_NON_NULL => return c"br_on_non_null".as_ptr(),
            EXPR_NOP_FOR_TESTING_UNSUPPORTED_IN_LIFTOFF => return c"nop_for_testing".as_ptr(),
            EXPR_CALL_FUNCTION => return c"call".as_ptr(),
            EXPR_CALL_INDIRECT => return c"call_indirect".as_ptr(),
            EXPR_RETURN_CALL => return c"return_call".as_ptr(),
            EXPR_RETURN_CALL_INDIRECT => return c"return_call_indirect".as_ptr(),
            EXPR_CALL_REF => return c"call_ref".as_ptr(),
            EXPR_RETURN_CALL_REF => return c"return_call_ref".as_ptr(),
            EXPR_DROP => return c"drop".as_ptr(),
            EXPR_SELECT => return c"select".as_ptr(),
            EXPR_SELECT_WITH_TYPE => return c"select".as_ptr(),
            EXPR_LOCAL_GET => return c"local.get".as_ptr(),
            EXPR_LOCAL_SET => return c"local.set".as_ptr(),
            EXPR_LOCAL_TEE => return c"local.tee".as_ptr(),
            EXPR_GLOBAL_GET => return c"global.get".as_ptr(),
            EXPR_GLOBAL_SET => return c"global.set".as_ptr(),
            EXPR_TABLE_GET => return c"table.get".as_ptr(),
            EXPR_TABLE_SET => return c"table.set".as_ptr(),
            EXPR_I32_CONST => return c"i32.const".as_ptr(),
            EXPR_I64_CONST => return c"i64.const".as_ptr(),
            EXPR_F32_CONST => return c"f32.const".as_ptr(),
            EXPR_F64_CONST => return c"f64.const".as_ptr(),
            EXPR_REF_NULL => return c"ref.null".as_ptr(),
            EXPR_REF_IS_NULL => return c"ref.is_null".as_ptr(),
            EXPR_REF_FUNC => return c"ref.func".as_ptr(),
            EXPR_REF_AS_NON_NULL => return c"ref.as_non_null".as_ptr(),
            EXPR_REF_EQ => return c"ref.eq".as_ptr(),
            EXPR_I32_ADD => return c"i32.add".as_ptr(),
            EXPR_I32_SUB => return c"i32.sub".as_ptr(),
            EXPR_I32_MUL => return c"i32.mul".as_ptr(),
            EXPR_I64_ADD => return c"i64.add".as_ptr(),
            EXPR_I64_SUB => return c"i64.sub".as_ptr(),
            EXPR_I64_MUL => return c"i64.mul".as_ptr(),
            EXPR_I32_EQZ => return c"i32.eqz".as_ptr(),
            EXPR_I32_EQ => return c"i32.eq".as_ptr(),
            EXPR_I32_NE => return c"i32.ne".as_ptr(),
            EXPR_I32_LT_S => return c"i32.lt_s".as_ptr(),
            EXPR_I32_LT_U => return c"i32.lt_u".as_ptr(),
            EXPR_I32_GT_S => return c"i32.gt_s".as_ptr(),
            EXPR_I32_GT_U => return c"i32.gt_u".as_ptr(),
            EXPR_I32_LE_S => return c"i32.le_s".as_ptr(),
            EXPR_I32_LE_U => return c"i32.le_u".as_ptr(),
            EXPR_I32_GE_S => return c"i32.ge_s".as_ptr(),
            EXPR_I32_GE_U => return c"i32.ge_u".as_ptr(),
            EXPR_I64_EQZ => return c"i64.eqz".as_ptr(),
            EXPR_I64_EQ => return c"i64.eq".as_ptr(),
            EXPR_I64_NE => return c"i64.ne".as_ptr(),
            EXPR_I64_LT_S => return c"i64.lt_s".as_ptr(),
            EXPR_I64_LT_U => return c"i64.lt_u".as_ptr(),
            EXPR_I64_GT_S => return c"i64.gt_s".as_ptr(),
            EXPR_I64_GT_U => return c"i64.gt_u".as_ptr(),
            EXPR_I64_LE_S => return c"i64.le_s".as_ptr(),
            EXPR_I64_LE_U => return c"i64.le_u".as_ptr(),
            EXPR_I64_GE_S => return c"i64.ge_s".as_ptr(),
            EXPR_I64_GE_U => return c"i64.ge_u".as_ptr(),
            EXPR_F32_EQ => return c"f32.eq".as_ptr(),
            EXPR_F32_NE => return c"f32.ne".as_ptr(),
            EXPR_F32_LT => return c"f32.lt".as_ptr(),
            EXPR_F32_GT => return c"f32.gt".as_ptr(),
            EXPR_F32_LE => return c"f32.le".as_ptr(),
            EXPR_F32_GE => return c"f32.ge".as_ptr(),
            EXPR_F64_EQ => return c"f64.eq".as_ptr(),
            EXPR_F64_NE => return c"f64.ne".as_ptr(),
            EXPR_F64_LT => return c"f64.lt".as_ptr(),
            EXPR_F64_GT => return c"f64.gt".as_ptr(),
            EXPR_F64_LE => return c"f64.le".as_ptr(),
            EXPR_F64_GE => return c"f64.ge".as_ptr(),
            EXPR_I32_CLZ => return c"i32.clz".as_ptr(),
            EXPR_I32_CTZ => return c"i32.ctz".as_ptr(),
            EXPR_I32_POPCNT => return c"i32.popcnt".as_ptr(),
            EXPR_I32_DIV_S => return c"i32.div_s".as_ptr(),
            EXPR_I32_DIV_U => return c"i32.div_u".as_ptr(),
            EXPR_I32_REM_S => return c"i32.rem_s".as_ptr(),
            EXPR_I32_REM_U => return c"i32.rem_u".as_ptr(),
            EXPR_I32_AND => return c"i32.and".as_ptr(),
            EXPR_I32_IOR => return c"i32.or".as_ptr(),
            EXPR_I32_XOR => return c"i32.xor".as_ptr(),
            EXPR_I32_SHL => return c"i32.shl".as_ptr(),
            EXPR_I32_SHR_S => return c"i32.shr_s".as_ptr(),
            EXPR_I32_SHR_U => return c"i32.shr_u".as_ptr(),
            EXPR_I32_ROL => return c"i32.rotl".as_ptr(),
            EXPR_I32_ROR => return c"i32.rotr".as_ptr(),
            EXPR_I64_CLZ => return c"i64.clz".as_ptr(),
            EXPR_I64_CTZ => return c"i64.ctz".as_ptr(),
            EXPR_I64_POPCNT => return c"i64.popcnt".as_ptr(),
            EXPR_I64_DIV_S => return c"i64.div_s".as_ptr(),
            EXPR_I64_DIV_U => return c"i64.div_u".as_ptr(),
            EXPR_I64_REM_S => return c"i64.rem_s".as_ptr(),
            EXPR_I64_REM_U => return c"i64.rem_u".as_ptr(),
            EXPR_I64_AND => return c"i64.and".as_ptr(),
            EXPR_I64_IOR => return c"i64.or".as_ptr(),
            EXPR_I64_XOR => return c"i64.xor".as_ptr(),
            EXPR_I64_SHL => return c"i64.shl".as_ptr(),
            EXPR_I64_SHR_S => return c"i64.shr_s".as_ptr(),
            EXPR_I64_SHR_U => return c"i64.shr_u".as_ptr(),
            EXPR_I64_ROL => return c"i64.rotl".as_ptr(),
            EXPR_I64_ROR => return c"i64.rotr".as_ptr(),
            EXPR_F32_ABS => return c"f32.abs".as_ptr(),
            EXPR_F32_NEG => return c"f32.neg".as_ptr(),
            EXPR_F32_CEIL => return c"f32.ceil".as_ptr(),
            EXPR_F32_FLOOR => return c"f32.floor".as_ptr(),
            EXPR_F32_TRUNC => return c"f32.trunc".as_ptr(),
            EXPR_F32_NEAREST_INT => return c"f32.nearest".as_ptr(),
            EXPR_F32_SQRT => return c"f32.sqrt".as_ptr(),
            EXPR_F32_ADD => return c"f32.add".as_ptr(),
            EXPR_F32_SUB => return c"f32.sub".as_ptr(),
            EXPR_F32_MUL => return c"f32.mul".as_ptr(),
            EXPR_F32_DIV => return c"f32.div".as_ptr(),
            EXPR_F32_MIN => return c"f32.min".as_ptr(),
            EXPR_F32_MAX => return c"f32.max".as_ptr(),
            EXPR_F32_COPY_SIGN => return c"f32.copysign".as_ptr(),
            EXPR_F64_ABS => return c"f64.abs".as_ptr(),
            EXPR_F64_NEG => return c"f64.neg".as_ptr(),
            EXPR_F64_CEIL => return c"f64.ceil".as_ptr(),
            EXPR_F64_FLOOR => return c"f64.floor".as_ptr(),
            EXPR_F64_TRUNC => return c"f64.trunc".as_ptr(),
            EXPR_F64_NEAREST_INT => return c"f64.nearest".as_ptr(),
            EXPR_F64_SQRT => return c"f64.sqrt".as_ptr(),
            EXPR_F64_ADD => return c"f64.add".as_ptr(),
            EXPR_F64_SUB => return c"f64.sub".as_ptr(),
            EXPR_F64_MUL => return c"f64.mul".as_ptr(),
            EXPR_F64_DIV => return c"f64.div".as_ptr(),
            EXPR_F64_MIN => return c"f64.min".as_ptr(),
            EXPR_F64_MAX => return c"f64.max".as_ptr(),
            EXPR_F64_COPY_SIGN => return c"f64.copysign".as_ptr(),
            EXPR_I32_CONVERT_I64 => return c"i32.wrap_i64".as_ptr(),
            EXPR_I32_S_CONVERT_F32 => return c"i32.trunc_f32_s".as_ptr(),
            EXPR_I32_U_CONVERT_F32 => return c"i32.trunc_f32_u".as_ptr(),
            EXPR_I32_S_CONVERT_F64 => return c"i32.trunc_f64_s".as_ptr(),
            EXPR_I32_U_CONVERT_F64 => return c"i32.trunc_f64_u".as_ptr(),
            EXPR_I64_S_CONVERT_I32 => return c"i64.extend_i32_s".as_ptr(),
            EXPR_I64_U_CONVERT_I32 => return c"i64.extend_i32_u".as_ptr(),
            EXPR_I64_S_CONVERT_F32 => return c"i64.trunc_f32_s".as_ptr(),
            EXPR_I64_U_CONVERT_F32 => return c"i64.trunc_f32_u".as_ptr(),
            EXPR_I64_S_CONVERT_F64 => return c"i64.trunc_f64_s".as_ptr(),
            EXPR_I64_U_CONVERT_F64 => return c"i64.trunc_f64_u".as_ptr(),
            EXPR_F32_S_CONVERT_I32 => return c"f32.convert_i32_s".as_ptr(),
            EXPR_F32_U_CONVERT_I32 => return c"f32.convert_i32_u".as_ptr(),
            EXPR_F32_S_CONVERT_I64 => return c"f32.convert_i64_s".as_ptr(),
            EXPR_F32_U_CONVERT_I64 => return c"f32.convert_i64_u".as_ptr(),
            EXPR_F32_CONVERT_F64 => return c"f32.demote_f64".as_ptr(),
            EXPR_F64_S_CONVERT_I32 => return c"f64.convert_i32_s".as_ptr(),
            EXPR_F64_U_CONVERT_I32 => return c"f64.convert_i32_u".as_ptr(),
            EXPR_F64_S_CONVERT_I64 => return c"f64.convert_i64_s".as_ptr(),
            EXPR_F64_U_CONVERT_I64 => return c"f64.convert_i64_u".as_ptr(),
            EXPR_F64_CONVERT_F32 => return c"f64.promote_f32".as_ptr(),
            EXPR_I32_REINTERPRET_F32 => return c"i32.reinterpret_f32".as_ptr(),
            EXPR_I64_REINTERPRET_F64 => return c"i64.reinterpret_f64".as_ptr(),
            EXPR_F32_REINTERPRET_I32 => return c"f32.reinterpret_i32".as_ptr(),
            EXPR_F64_REINTERPRET_I64 => return c"f64.reinterpret_i64".as_ptr(),
            EXPR_I32_STORE_MEM => return c"i32.store".as_ptr(),
            EXPR_I64_STORE_MEM => return c"i64.store".as_ptr(),
            EXPR_F32_STORE_MEM => return c"f32.store".as_ptr(),
            EXPR_F64_STORE_MEM => return c"f64.store".as_ptr(),
            EXPR_I32_STORE_MEM8 => return c"i32.store8".as_ptr(),
            EXPR_I32_STORE_MEM16 => return c"i32.store16".as_ptr(),
            EXPR_I64_STORE_MEM8 => return c"i64.store8".as_ptr(),
            EXPR_I64_STORE_MEM16 => return c"i64.store16".as_ptr(),
            EXPR_I64_STORE_MEM32 => return c"i64.store32".as_ptr(),
            EXPR_F32_STORE_MEM_F16 => return c"f32.store_f16".as_ptr(),
            EXPR_I32_LOAD_MEM => return c"i32.load".as_ptr(),
            EXPR_I64_LOAD_MEM => return c"i64.load".as_ptr(),
            EXPR_F32_LOAD_MEM => return c"f32.load".as_ptr(),
            EXPR_F64_LOAD_MEM => return c"f64.load".as_ptr(),
            EXPR_I32_LOAD_MEM8_S => return c"i32.load8_s".as_ptr(),
            EXPR_I32_LOAD_MEM8_U => return c"i32.load8_u".as_ptr(),
            EXPR_I32_LOAD_MEM16_S => return c"i32.load16_s".as_ptr(),
            EXPR_I32_LOAD_MEM16_U => return c"i32.load16_u".as_ptr(),
            EXPR_I64_LOAD_MEM8_S => return c"i64.load8_s".as_ptr(),
            EXPR_I64_LOAD_MEM8_U => return c"i64.load8_u".as_ptr(),
            EXPR_I64_LOAD_MEM16_S => return c"i64.load16_s".as_ptr(),
            EXPR_I64_LOAD_MEM16_U => return c"i64.load16_u".as_ptr(),
            EXPR_I64_LOAD_MEM32_S => return c"i64.load32_s".as_ptr(),
            EXPR_I64_LOAD_MEM32_U => return c"i64.load32_u".as_ptr(),
            EXPR_F32_LOAD_MEM_F16 => return c"f32.load_f16".as_ptr(),
            EXPR_MEMORY_SIZE => return c"memory.size".as_ptr(),
            EXPR_MEMORY_GROW => return c"memory.grow".as_ptr(),
            EXPR_I8X16_SWIZZLE => return c"i8x16.swizzle".as_ptr(),
            EXPR_I8X16_SPLAT => return c"i8x16.splat".as_ptr(),
            EXPR_I16X8_SPLAT => return c"i16x8.splat".as_ptr(),
            EXPR_I32X4_SPLAT => return c"i32x4.splat".as_ptr(),
            EXPR_I64X2_SPLAT => return c"i64x2.splat".as_ptr(),
            EXPR_F32X4_SPLAT => return c"f32x4.splat".as_ptr(),
            EXPR_F64X2_SPLAT => return c"f64x2.splat".as_ptr(),
            EXPR_I8X16_EQ => return c"i8x16.eq".as_ptr(),
            EXPR_I8X16_NE => return c"i8x16.ne".as_ptr(),
            EXPR_I8X16_LT_S => return c"i8x16.lt_s".as_ptr(),
            EXPR_I8X16_LT_U => return c"i8x16.lt_u".as_ptr(),
            EXPR_I8X16_GT_S => return c"i8x16.gt_s".as_ptr(),
            EXPR_I8X16_GT_U => return c"i8x16.gt_u".as_ptr(),
            EXPR_I8X16_LE_S => return c"i8x16.le_s".as_ptr(),
            EXPR_I8X16_LE_U => return c"i8x16.le_u".as_ptr(),
            EXPR_I8X16_GE_S => return c"i8x16.ge_s".as_ptr(),
            EXPR_I8X16_GE_U => return c"i8x16.ge_u".as_ptr(),
            EXPR_I16X8_EQ => return c"i16x8.eq".as_ptr(),
            EXPR_I16X8_NE => return c"i16x8.ne".as_ptr(),
            EXPR_I16X8_LT_S => return c"i16x8.lt_s".as_ptr(),
            EXPR_I16X8_LT_U => return c"i16x8.lt_u".as_ptr(),
            EXPR_I16X8_GT_S => return c"i16x8.gt_s".as_ptr(),
            EXPR_I16X8_GT_U => return c"i16x8.gt_u".as_ptr(),
            EXPR_I16X8_LE_S => return c"i16x8.le_s".as_ptr(),
            EXPR_I16X8_LE_U => return c"i16x8.le_u".as_ptr(),
            EXPR_I16X8_GE_S => return c"i16x8.ge_s".as_ptr(),
            EXPR_I16X8_GE_U => return c"i16x8.ge_u".as_ptr(),
            EXPR_I32X4_EQ => return c"i32x4.eq".as_ptr(),
            EXPR_I32X4_NE => return c"i32x4.ne".as_ptr(),
            EXPR_I32X4_LT_S => return c"i32x4.lt_s".as_ptr(),
            EXPR_I32X4_LT_U => return c"i32x4.lt_u".as_ptr(),
            EXPR_I32X4_GT_S => return c"i32x4.gt_s".as_ptr(),
            EXPR_I32X4_GT_U => return c"i32x4.gt_u".as_ptr(),
            EXPR_I32X4_LE_S => return c"i32x4.le_s".as_ptr(),
            EXPR_I32X4_LE_U => return c"i32x4.le_u".as_ptr(),
            EXPR_I32X4_GE_S => return c"i32x4.ge_s".as_ptr(),
            EXPR_I32X4_GE_U => return c"i32x4.ge_u".as_ptr(),
            EXPR_F32X4_EQ => return c"f32x4.eq".as_ptr(),
            EXPR_F32X4_NE => return c"f32x4.ne".as_ptr(),
            EXPR_F32X4_LT => return c"f32x4.lt".as_ptr(),
            EXPR_F32X4_GT => return c"f32x4.gt".as_ptr(),
            EXPR_F32X4_LE => return c"f32x4.le".as_ptr(),
            EXPR_F32X4_GE => return c"f32x4.ge".as_ptr(),
            EXPR_F64X2_EQ => return c"f64x2.eq".as_ptr(),
            EXPR_F64X2_NE => return c"f64x2.ne".as_ptr(),
            EXPR_F64X2_LT => return c"f64x2.lt".as_ptr(),
            EXPR_F64X2_GT => return c"f64x2.gt".as_ptr(),
            EXPR_F64X2_LE => return c"f64x2.le".as_ptr(),
            EXPR_F64X2_GE => return c"f64x2.ge".as_ptr(),
            EXPR_S128_NOT => return c"v128.not".as_ptr(),
            EXPR_S128_AND => return c"v128.and".as_ptr(),
            EXPR_S128_AND_NOT => return c"v128.andnot".as_ptr(),
            EXPR_S128_OR => return c"v128.or".as_ptr(),
            EXPR_S128_XOR => return c"v128.xor".as_ptr(),
            EXPR_S128_SELECT => return c"v128.bitselect".as_ptr(),
            EXPR_V128_ANY_TRUE => return c"v128.any_true".as_ptr(),
            EXPR_F32X4_DEMOTE_F64X2_ZERO => return c"f32x4.demote_f64x2_zero".as_ptr(),
            EXPR_F64X2_PROMOTE_LOW_F32X4 => return c"f64x2.promote_low_f32x4".as_ptr(),
            EXPR_I8X16_ABS => return c"i8x16.abs".as_ptr(),
            EXPR_I8X16_NEG => return c"i8x16.neg".as_ptr(),
            EXPR_I8X16_POPCNT => return c"i8x16.popcnt".as_ptr(),
            EXPR_I8X16_ALL_TRUE => return c"i8x16.all_true".as_ptr(),
            EXPR_I8X16_BIT_MASK => return c"i8x16.bitmask".as_ptr(),
            EXPR_I8X16_S_CONVERT_I16X8 => return c"i8x16.narrow_i16x8_s".as_ptr(),
            EXPR_I8X16_U_CONVERT_I16X8 => return c"i8x16.narrow_i16x8_u".as_ptr(),
            EXPR_F32X4_CEIL => return c"f32x4.ceil".as_ptr(),
            EXPR_F32X4_FLOOR => return c"f32x4.floor".as_ptr(),
            EXPR_F32X4_TRUNC => return c"f32x4.trunc".as_ptr(),
            EXPR_F32X4_NEAREST_INT => return c"f32x4.nearest".as_ptr(),
            EXPR_I8X16_SHL => return c"i8x16.shl".as_ptr(),
            EXPR_I8X16_SHR_S => return c"i8x16.shr_s".as_ptr(),
            EXPR_I8X16_SHR_U => return c"i8x16.shr_u".as_ptr(),
            EXPR_I8X16_ADD => return c"i8x16.add".as_ptr(),
            EXPR_I8X16_ADD_SAT_S => return c"i8x16.add_sat_s".as_ptr(),
            EXPR_I8X16_ADD_SAT_U => return c"i8x16.add_sat_u".as_ptr(),
            EXPR_I8X16_SUB => return c"i8x16.sub".as_ptr(),
            EXPR_I8X16_SUB_SAT_S => return c"i8x16.sub_sat_s".as_ptr(),
            EXPR_I8X16_SUB_SAT_U => return c"i8x16.sub_sat_u".as_ptr(),
            EXPR_F64X2_CEIL => return c"f64x2.ceil".as_ptr(),
            EXPR_F64X2_FLOOR => return c"f64x2.floor".as_ptr(),
            EXPR_I8X16_MIN_S => return c"i8x16.min_s".as_ptr(),
            EXPR_I8X16_MIN_U => return c"i8x16.min_u".as_ptr(),
            EXPR_I8X16_MAX_S => return c"i8x16.max_s".as_ptr(),
            EXPR_I8X16_MAX_U => return c"i8x16.max_u".as_ptr(),
            EXPR_F64X2_TRUNC => return c"f64x2.trunc".as_ptr(),
            EXPR_I8X16_ROUNDING_AVERAGE_U => return c"i8x16.avgr_u".as_ptr(),
            EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S => return c"i16x8.extadd_pairwise_i8x16_s".as_ptr(),
            EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U => return c"i16x8.extadd_pairwise_i8x16_u".as_ptr(),
            EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S => return c"i32x4.extadd_pairwise_i16x8_s".as_ptr(),
            EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U => return c"i32x4.extadd_pairwise_i16x8_u".as_ptr(),
            EXPR_I16X8_ABS => return c"i16x8.abs".as_ptr(),
            EXPR_I16X8_NEG => return c"i16x8.neg".as_ptr(),
            EXPR_I16X8_Q15_MUL_R_SAT_S => return c"i16x8.q15mulr_sat_s".as_ptr(),
            EXPR_I16X8_ALL_TRUE => return c"i16x8.all_true".as_ptr(),
            EXPR_I16X8_BIT_MASK => return c"i16x8.bitmask".as_ptr(),
            EXPR_I16X8_S_CONVERT_I32X4 => return c"i16x8.narrow_i32x4_s".as_ptr(),
            EXPR_I16X8_U_CONVERT_I32X4 => return c"i16x8.narrow_i32x4_u".as_ptr(),
            EXPR_I16X8_S_CONVERT_I8X16_LOW => return c"i16x8.extend_low_i8x16_s".as_ptr(),
            EXPR_I16X8_S_CONVERT_I8X16_HIGH => return c"i16x8.extend_high_i8x16_s".as_ptr(),
            EXPR_I16X8_U_CONVERT_I8X16_LOW => return c"i16x8.extend_low_i8x16_u".as_ptr(),
            EXPR_I16X8_U_CONVERT_I8X16_HIGH => return c"i16x8.extend_high_i8x16_u".as_ptr(),
            EXPR_I16X8_SHL => return c"i16x8.shl".as_ptr(),
            EXPR_I16X8_SHR_S => return c"i16x8.shr_s".as_ptr(),
            EXPR_I16X8_SHR_U => return c"i16x8.shr_u".as_ptr(),
            EXPR_I16X8_ADD => return c"i16x8.add".as_ptr(),
            EXPR_I16X8_ADD_SAT_S => return c"i16x8.add_sat_s".as_ptr(),
            EXPR_I16X8_ADD_SAT_U => return c"i16x8.add_sat_u".as_ptr(),
            EXPR_I16X8_SUB => return c"i16x8.sub".as_ptr(),
            EXPR_I16X8_SUB_SAT_S => return c"i16x8.sub_sat_s".as_ptr(),
            EXPR_I16X8_SUB_SAT_U => return c"i16x8.sub_sat_u".as_ptr(),
            EXPR_F64X2_NEAREST_INT => return c"f64x2.nearest".as_ptr(),
            EXPR_I16X8_MUL => return c"i16x8.mul".as_ptr(),
            EXPR_I16X8_MIN_S => return c"i16x8.min_s".as_ptr(),
            EXPR_I16X8_MIN_U => return c"i16x8.min_u".as_ptr(),
            EXPR_I16X8_MAX_S => return c"i16x8.max_s".as_ptr(),
            EXPR_I16X8_MAX_U => return c"i16x8.max_u".as_ptr(),
            EXPR_I16X8_ROUNDING_AVERAGE_U => return c"i16x8.avgr_u".as_ptr(),
            EXPR_I16X8_EXT_MUL_LOW_I8X16_S => return c"i16x8.extmul_low_i8x16_s".as_ptr(),
            EXPR_I16X8_EXT_MUL_HIGH_I8X16_S => return c"i16x8.extmul_high_i8x16_s".as_ptr(),
            EXPR_I16X8_EXT_MUL_LOW_I8X16_U => return c"i16x8.extmul_low_i8x16_u".as_ptr(),
            EXPR_I16X8_EXT_MUL_HIGH_I8X16_U => return c"i16x8.extmul_high_i8x16_u".as_ptr(),
            EXPR_I32X4_ABS => return c"i32x4.abs".as_ptr(),
            EXPR_I32X4_NEG => return c"i32x4.neg".as_ptr(),
            EXPR_I32X4_ALL_TRUE => return c"i32x4.all_true".as_ptr(),
            EXPR_I32X4_BIT_MASK => return c"i32x4.bitmask".as_ptr(),
            EXPR_I32X4_S_CONVERT_I16X8_LOW => return c"i32x4.extend_low_i16x8_s".as_ptr(),
            EXPR_I32X4_S_CONVERT_I16X8_HIGH => return c"i32x4.extend_high_i16x8_s".as_ptr(),
            EXPR_I32X4_U_CONVERT_I16X8_LOW => return c"i32x4.extend_low_i16x8_u".as_ptr(),
            EXPR_I32X4_U_CONVERT_I16X8_HIGH => return c"i32x4.extend_high_i16x8_u".as_ptr(),
            EXPR_I32X4_SHL => return c"i32x4.shl".as_ptr(),
            EXPR_I32X4_SHR_S => return c"i32x4.shr_s".as_ptr(),
            EXPR_I32X4_SHR_U => return c"i32x4.shr_u".as_ptr(),
            EXPR_I32X4_ADD => return c"i32x4.add".as_ptr(),
            EXPR_I32X4_SUB => return c"i32x4.sub".as_ptr(),
            EXPR_I32X4_MUL => return c"i32x4.mul".as_ptr(),
            EXPR_I32X4_MIN_S => return c"i32x4.min_s".as_ptr(),
            EXPR_I32X4_MIN_U => return c"i32x4.min_u".as_ptr(),
            EXPR_I32X4_MAX_S => return c"i32x4.max_s".as_ptr(),
            EXPR_I32X4_MAX_U => return c"i32x4.max_u".as_ptr(),
            EXPR_I32X4_DOT_I16X8_S => return c"i32x4.dot_i16x8_s".as_ptr(),
            EXPR_I32X4_EXT_MUL_LOW_I16X8_S => return c"i32x4.extmul_low_i16x8_s".as_ptr(),
            EXPR_I32X4_EXT_MUL_HIGH_I16X8_S => return c"i32x4.extmul_high_i16x8_s".as_ptr(),
            EXPR_I32X4_EXT_MUL_LOW_I16X8_U => return c"i32x4.extmul_low_i16x8_u".as_ptr(),
            EXPR_I32X4_EXT_MUL_HIGH_I16X8_U => return c"i32x4.extmul_high_i16x8_u".as_ptr(),
            EXPR_I64X2_ABS => return c"i64x2.abs".as_ptr(),
            EXPR_I64X2_NEG => return c"i64x2.neg".as_ptr(),
            EXPR_I64X2_ALL_TRUE => return c"i64x2.all_true".as_ptr(),
            EXPR_I64X2_BIT_MASK => return c"i64x2.bitmask".as_ptr(),
            EXPR_I64X2_S_CONVERT_I32X4_LOW => return c"i64x2.extend_low_i32x4_s".as_ptr(),
            EXPR_I64X2_S_CONVERT_I32X4_HIGH => return c"i64x2.extend_high_i32x4_s".as_ptr(),
            EXPR_I64X2_U_CONVERT_I32X4_LOW => return c"i64x2.extend_low_i32x4_u".as_ptr(),
            EXPR_I64X2_U_CONVERT_I32X4_HIGH => return c"i64x2.extend_high_i32x4_u".as_ptr(),
            EXPR_I64X2_SHL => return c"i64x2.shl".as_ptr(),
            EXPR_I64X2_SHR_S => return c"i64x2.shr_s".as_ptr(),
            EXPR_I64X2_SHR_U => return c"i64x2.shr_u".as_ptr(),
            EXPR_I64X2_ADD => return c"i64x2.add".as_ptr(),
            EXPR_I64X2_SUB => return c"i64x2.sub".as_ptr(),
            EXPR_I64X2_MUL => return c"i64x2.mul".as_ptr(),
            EXPR_I64X2_EQ => return c"i64x2.eq".as_ptr(),
            EXPR_I64X2_NE => return c"i64x2.ne".as_ptr(),
            EXPR_I64X2_LT_S => return c"i64x2.lt_s".as_ptr(),
            EXPR_I64X2_GT_S => return c"i64x2.gt_s".as_ptr(),
            EXPR_I64X2_LE_S => return c"i64x2.le_s".as_ptr(),
            EXPR_I64X2_GE_S => return c"i64x2.ge_s".as_ptr(),
            EXPR_I64X2_EXT_MUL_LOW_I32X4_S => return c"i64x2.extmul_low_i32x4_s".as_ptr(),
            EXPR_I64X2_EXT_MUL_HIGH_I32X4_S => return c"i64x2.extmul_high_i32x4_s".as_ptr(),
            EXPR_I64X2_EXT_MUL_LOW_I32X4_U => return c"i64x2.extmul_low_i32x4_u".as_ptr(),
            EXPR_I64X2_EXT_MUL_HIGH_I32X4_U => return c"i64x2.extmul_high_i32x4_u".as_ptr(),
            EXPR_F32X4_ABS => return c"f32x4.abs".as_ptr(),
            EXPR_F32X4_NEG => return c"f32x4.neg".as_ptr(),
            EXPR_F32X4_SQRT => return c"f32x4.sqrt".as_ptr(),
            EXPR_F32X4_ADD => return c"f32x4.add".as_ptr(),
            EXPR_F32X4_SUB => return c"f32x4.sub".as_ptr(),
            EXPR_F32X4_MUL => return c"f32x4.mul".as_ptr(),
            EXPR_F32X4_DIV => return c"f32x4.div".as_ptr(),
            EXPR_F32X4_MIN => return c"f32x4.min".as_ptr(),
            EXPR_F32X4_MAX => return c"f32x4.max".as_ptr(),
            EXPR_F32X4_PMIN => return c"f32x4.pmin".as_ptr(),
            EXPR_F32X4_PMAX => return c"f32x4.pmax".as_ptr(),
            EXPR_F64X2_ABS => return c"f64x2.abs".as_ptr(),
            EXPR_F64X2_NEG => return c"f64x2.neg".as_ptr(),
            EXPR_F64X2_SQRT => return c"f64x2.sqrt".as_ptr(),
            EXPR_F64X2_ADD => return c"f64x2.add".as_ptr(),
            EXPR_F64X2_SUB => return c"f64x2.sub".as_ptr(),
            EXPR_F64X2_MUL => return c"f64x2.mul".as_ptr(),
            EXPR_F64X2_DIV => return c"f64x2.div".as_ptr(),
            EXPR_F64X2_MIN => return c"f64x2.min".as_ptr(),
            EXPR_F64X2_MAX => return c"f64x2.max".as_ptr(),
            EXPR_F64X2_PMIN => return c"f64x2.pmin".as_ptr(),
            EXPR_F64X2_PMAX => return c"f64x2.pmax".as_ptr(),
            EXPR_I32X4_S_CONVERT_F32X4 => return c"i32x4.trunc_sat_f32x4_s".as_ptr(),
            EXPR_I32X4_U_CONVERT_F32X4 => return c"i32x4.trunc_sat_f32x4_u".as_ptr(),
            EXPR_F32X4_S_CONVERT_I32X4 => return c"f32x4.convert_i32x4_s".as_ptr(),
            EXPR_F32X4_U_CONVERT_I32X4 => return c"f32x4.convert_i32x4_u".as_ptr(),
            EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO => return c"i32x4.trunc_sat_f64x2_s_zero".as_ptr(),
            EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO => return c"i32x4.trunc_sat_f64x2_u_zero".as_ptr(),
            EXPR_F64X2_CONVERT_LOW_I32X4_S => return c"f64x2.convert_low_i32x4_s".as_ptr(),
            EXPR_F64X2_CONVERT_LOW_I32X4_U => return c"f64x2.convert_low_i32x4_u".as_ptr(),
            EXPR_I8X16_RELAXED_SWIZZLE => return c"i8x16.relaxed_swizzle".as_ptr(),
            EXPR_I32X4_RELAXED_TRUNC_F32X4_S => return c"i32x4.relaxed_trunc_f32x4_s".as_ptr(),
            EXPR_I32X4_RELAXED_TRUNC_F32X4_U => return c"i32x4.relaxed_trunc_f32x4_u".as_ptr(),
            EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO => return c"i32x4.relaxed_trunc_f64x2_s_zero".as_ptr(),
            EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO => return c"i32x4.relaxed_trunc_f64x2_u_zero".as_ptr(),
            EXPR_F32X4_QFMA => return c"f32x4.qfma".as_ptr(),
            EXPR_F32X4_QFMS => return c"f32x4.qfms".as_ptr(),
            EXPR_F64X2_QFMA => return c"f64x2.qfma".as_ptr(),
            EXPR_F64X2_QFMS => return c"f64x2.qfms".as_ptr(),
            EXPR_I8X16_RELAXED_LANE_SELECT => return c"i8x16.relaxed_laneselect".as_ptr(),
            EXPR_I16X8_RELAXED_LANE_SELECT => return c"i16x8.relaxed_laneselect".as_ptr(),
            EXPR_I32X4_RELAXED_LANE_SELECT => return c"i32x4.relaxed_laneselect".as_ptr(),
            EXPR_I64X2_RELAXED_LANE_SELECT => return c"i64x2.relaxed_laneselect".as_ptr(),
            EXPR_F32X4_RELAXED_MIN => return c"f32x4.relaxed_min".as_ptr(),
            EXPR_F32X4_RELAXED_MAX => return c"f32x4.relaxed_max".as_ptr(),
            EXPR_F64X2_RELAXED_MIN => return c"f64x2.relaxed_min".as_ptr(),
            EXPR_F64X2_RELAXED_MAX => return c"f64x2.relaxed_max".as_ptr(),
            EXPR_I16X8_RELAXED_Q15_MUL_RS => return c"i16x8.relaxed_q15mulr_s".as_ptr(),
            EXPR_I16X8_DOT_I8X16_I7X16_S => return c"i16x8.dot_i8x16_i7x16_s".as_ptr(),
            EXPR_I32X4_DOT_I8X16_I7X16_ADD_S => return c"i32x4.dot_i8x16_i7x16_add_s".as_ptr(),
            EXPR_F16X8_SPLAT => return c"f16x8.splat".as_ptr(),
            EXPR_F16X8_ABS => return c"f16x8.abs".as_ptr(),
            EXPR_F16X8_NEG => return c"f16x8.neg".as_ptr(),
            EXPR_F16X8_SQRT => return c"f16x8.sqrt".as_ptr(),
            EXPR_F16X8_CEIL => return c"f16x8.ceil".as_ptr(),
            EXPR_F16X8_FLOOR => return c"f16x8.floor".as_ptr(),
            EXPR_F16X8_TRUNC => return c"f16x8.trunc".as_ptr(),
            EXPR_F16X8_NEAREST_INT => return c"f16x8.nearest".as_ptr(),
            EXPR_F16X8_EQ => return c"f16x8.eq".as_ptr(),
            EXPR_F16X8_NE => return c"f16x8.ne".as_ptr(),
            EXPR_F16X8_LT => return c"f16x8.lt".as_ptr(),
            EXPR_F16X8_GT => return c"f16x8.gt".as_ptr(),
            EXPR_F16X8_LE => return c"f16x8.le".as_ptr(),
            EXPR_F16X8_GE => return c"f16x8.ge".as_ptr(),
            EXPR_F16X8_ADD => return c"f16x8.add".as_ptr(),
            EXPR_F16X8_SUB => return c"f16x8.sub".as_ptr(),
            EXPR_F16X8_MUL => return c"f16x8.mul".as_ptr(),
            EXPR_F16X8_DIV => return c"f16x8.div".as_ptr(),
            EXPR_F16X8_MIN => return c"f16x8.min".as_ptr(),
            EXPR_F16X8_MAX => return c"f16x8.max".as_ptr(),
            EXPR_F16X8_PMIN => return c"f16x8.pmin".as_ptr(),
            EXPR_F16X8_PMAX => return c"f16x8.pmax".as_ptr(),
            EXPR_I16X8_S_CONVERT_F16X8 => return c"i16x8.trunc_sat_f16x8_s".as_ptr(),
            EXPR_I16X8_U_CONVERT_F16X8 => return c"i16x8.trunc_sat_f16x8_u".as_ptr(),
            EXPR_F16X8_S_CONVERT_I16X8 => return c"f16x8.convert_i16x8_s".as_ptr(),
            EXPR_F16X8_U_CONVERT_I16X8 => return c"f16x8.convert_i16x8_u".as_ptr(),
            EXPR_F16X8_DEMOTE_F32X4_ZERO => return c"f16x8.demote_f32x4_zero".as_ptr(),
            EXPR_F16X8_DEMOTE_F64X2_ZERO => return c"f16x8.demote_f64x2_zero".as_ptr(),
            EXPR_F32X4_PROMOTE_LOW_F16X8 => return c"f32x4.promote_low_f16x8".as_ptr(),
            EXPR_F16X8_QFMA => return c"f16x8.madd".as_ptr(),
            EXPR_F16X8_QFMS => return c"f16x8.nmadd".as_ptr(),
            EXPR_I8X16_EXTRACT_LANE_S => return c"i8x16.extract_lane_s".as_ptr(),
            EXPR_I8X16_EXTRACT_LANE_U => return c"i8x16.extract_lane_u".as_ptr(),
            EXPR_I16X8_EXTRACT_LANE_S => return c"i16x8.extract_lane_s".as_ptr(),
            EXPR_I16X8_EXTRACT_LANE_U => return c"i16x8.extract_lane_u".as_ptr(),
            EXPR_I32X4_EXTRACT_LANE => return c"i32x4.extract_lane".as_ptr(),
            EXPR_I64X2_EXTRACT_LANE => return c"i64x2.extract_lane".as_ptr(),
            EXPR_F32X4_EXTRACT_LANE => return c"f32x4.extract_lane".as_ptr(),
            EXPR_F64X2_EXTRACT_LANE => return c"f64x2.extract_lane".as_ptr(),
            EXPR_F16X8_EXTRACT_LANE => return c"f16x8.extract_lane".as_ptr(),
            EXPR_I8X16_REPLACE_LANE => return c"i8x16.replace_lane".as_ptr(),
            EXPR_I16X8_REPLACE_LANE => return c"i16x8.replace_lane".as_ptr(),
            EXPR_I32X4_REPLACE_LANE => return c"i32x4.replace_lane".as_ptr(),
            EXPR_I64X2_REPLACE_LANE => return c"i64x2.replace_lane".as_ptr(),
            EXPR_F32X4_REPLACE_LANE => return c"f32x4.replace_lane".as_ptr(),
            EXPR_F64X2_REPLACE_LANE => return c"f64x2.replace_lane".as_ptr(),
            EXPR_F16X8_REPLACE_LANE => return c"f16x8.replace_lane".as_ptr(),
            EXPR_I8X16_SHUFFLE => return c"i8x16.shuffle".as_ptr(),
            EXPR_S128_LOAD_MEM => return c"v128.load".as_ptr(),
            EXPR_S128_LOAD8X8_S => return c"v128.load8x8_s".as_ptr(),
            EXPR_S128_LOAD8X8_U => return c"v128.load8x8_u".as_ptr(),
            EXPR_S128_LOAD16X4_S => return c"v128.load16x4_s".as_ptr(),
            EXPR_S128_LOAD16X4_U => return c"v128.load16x4_u".as_ptr(),
            EXPR_S128_LOAD32X2_S => return c"v128.load32x2_s".as_ptr(),
            EXPR_S128_LOAD32X2_U => return c"v128.load32x2_u".as_ptr(),
            EXPR_S128_LOAD8_SPLAT => return c"v128.load8_splat".as_ptr(),
            EXPR_S128_LOAD16_SPLAT => return c"v128.load16_splat".as_ptr(),
            EXPR_S128_LOAD32_SPLAT => return c"v128.load32_splat".as_ptr(),
            EXPR_S128_LOAD64_SPLAT => return c"v128.load64_splat".as_ptr(),
            EXPR_S128_STORE_MEM => return c"v128.store".as_ptr(),
            EXPR_S128_LOAD32_ZERO => return c"v128.load32_zero".as_ptr(),
            EXPR_S128_LOAD64_ZERO => return c"v128.load64_zero".as_ptr(),
            EXPR_S128_LOAD8_LANE => return c"v128.load8_lane".as_ptr(),
            EXPR_S128_LOAD16_LANE => return c"v128.load16_lane".as_ptr(),
            EXPR_S128_LOAD32_LANE => return c"v128.load32_lane".as_ptr(),
            EXPR_S128_LOAD64_LANE => return c"v128.load64_lane".as_ptr(),
            EXPR_S128_STORE8_LANE => return c"v128.store8_lane".as_ptr(),
            EXPR_S128_STORE16_LANE => return c"v128.store16_lane".as_ptr(),
            EXPR_S128_STORE32_LANE => return c"v128.store32_lane".as_ptr(),
            EXPR_S128_STORE64_LANE => return c"v128.store64_lane".as_ptr(),
            EXPR_S128_CONST => return c"v128.const".as_ptr(),
            EXPR_ATOMIC_NOTIFY => return c"memory.atomic.notify".as_ptr(),
            EXPR_I32_ATOMIC_WAIT => return c"memory.atomic.wait32".as_ptr(),
            EXPR_I64_ATOMIC_WAIT => return c"memory.atomic.wait64".as_ptr(),
            EXPR_I32_ATOMIC_LOAD => return c"i32.atomic.load".as_ptr(),
            EXPR_I64_ATOMIC_LOAD => return c"i64.atomic.load".as_ptr(),
            EXPR_I32_ATOMIC_LOAD8_U => return c"i32.atomic.load8_u".as_ptr(),
            EXPR_I32_ATOMIC_LOAD16_U => return c"i32.atomic.load16_u".as_ptr(),
            EXPR_I64_ATOMIC_LOAD8_U => return c"i64.atomic.load8_u".as_ptr(),
            EXPR_I64_ATOMIC_LOAD16_U => return c"i64.atomic.load16_u".as_ptr(),
            EXPR_I64_ATOMIC_LOAD32_U => return c"i64.atomic.load32_u".as_ptr(),
            EXPR_I32_ATOMIC_STORE => return c"i32.atomic.store".as_ptr(),
            EXPR_I64_ATOMIC_STORE => return c"i64.atomic.store".as_ptr(),
            EXPR_I32_ATOMIC_STORE8_U => return c"i32.atomic.store8".as_ptr(),
            EXPR_I32_ATOMIC_STORE16_U => return c"i32.atomic.store16".as_ptr(),
            EXPR_I64_ATOMIC_STORE8_U => return c"i64.atomic.store8".as_ptr(),
            EXPR_I64_ATOMIC_STORE16_U => return c"i64.atomic.store16".as_ptr(),
            EXPR_I64_ATOMIC_STORE32_U => return c"i64.atomic.store32".as_ptr(),
            EXPR_I32_ATOMIC_ADD => return c"i32.atomic.rmw.add".as_ptr(),
            EXPR_I64_ATOMIC_ADD => return c"i64.atomic.rmw.add".as_ptr(),
            EXPR_I32_ATOMIC_ADD8_U => return c"i32.atomic.rmw8.add_u".as_ptr(),
            EXPR_I32_ATOMIC_ADD16_U => return c"i32.atomic.rmw16.add_u".as_ptr(),
            EXPR_I64_ATOMIC_ADD8_U => return c"i64.atomic.rmw8.add_u".as_ptr(),
            EXPR_I64_ATOMIC_ADD16_U => return c"i64.atomic.rmw16.add_u".as_ptr(),
            EXPR_I64_ATOMIC_ADD32_U => return c"i64.atomic.rmw32.add_u".as_ptr(),
            EXPR_I32_ATOMIC_SUB => return c"i32.atomic.rmw.sub".as_ptr(),
            EXPR_I64_ATOMIC_SUB => return c"i64.atomic.rmw.sub".as_ptr(),
            EXPR_I32_ATOMIC_SUB8_U => return c"i32.atomic.rmw8.sub_u".as_ptr(),
            EXPR_I32_ATOMIC_SUB16_U => return c"i32.atomic.rmw16.sub_u".as_ptr(),
            EXPR_I64_ATOMIC_SUB8_U => return c"i64.atomic.rmw8.sub_u".as_ptr(),
            EXPR_I64_ATOMIC_SUB16_U => return c"i64.atomic.rmw16.sub_u".as_ptr(),
            EXPR_I64_ATOMIC_SUB32_U => return c"i64.atomic.rmw32.sub_u".as_ptr(),
            EXPR_I32_ATOMIC_AND => return c"i32.atomic.rmw.and".as_ptr(),
            EXPR_I64_ATOMIC_AND => return c"i64.atomic.rmw.and".as_ptr(),
            EXPR_I32_ATOMIC_AND8_U => return c"i32.atomic.rmw8.and_u".as_ptr(),
            EXPR_I32_ATOMIC_AND16_U => return c"i32.atomic.rmw16.and_u".as_ptr(),
            EXPR_I64_ATOMIC_AND8_U => return c"i64.atomic.rmw8.and_u".as_ptr(),
            EXPR_I64_ATOMIC_AND16_U => return c"i64.atomic.rmw16.and_u".as_ptr(),
            EXPR_I64_ATOMIC_AND32_U => return c"i64.atomic.rmw32.and_u".as_ptr(),
            EXPR_I32_ATOMIC_OR => return c"i32.atomic.rmw.or".as_ptr(),
            EXPR_I64_ATOMIC_OR => return c"i64.atomic.rmw.or".as_ptr(),
            EXPR_I32_ATOMIC_OR8_U => return c"i32.atomic.rmw8.or_u".as_ptr(),
            EXPR_I32_ATOMIC_OR16_U => return c"i32.atomic.rmw16.or_u".as_ptr(),
            EXPR_I64_ATOMIC_OR8_U => return c"i64.atomic.rmw8.or_u".as_ptr(),
            EXPR_I64_ATOMIC_OR16_U => return c"i64.atomic.rmw16.or_u".as_ptr(),
            EXPR_I64_ATOMIC_OR32_U => return c"i64.atomic.rmw32.or_u".as_ptr(),
            EXPR_I32_ATOMIC_XOR => return c"i32.atomic.rmw.xor".as_ptr(),
            EXPR_I64_ATOMIC_XOR => return c"i64.atomic.rmw.xor".as_ptr(),
            EXPR_I32_ATOMIC_XOR8_U => return c"i32.atomic.rmw8.xor_u".as_ptr(),
            EXPR_I32_ATOMIC_XOR16_U => return c"i32.atomic.rmw16.xor_u".as_ptr(),
            EXPR_I64_ATOMIC_XOR8_U => return c"i64.atomic.rmw8.xor_u".as_ptr(),
            EXPR_I64_ATOMIC_XOR16_U => return c"i64.atomic.rmw16.xor_u".as_ptr(),
            EXPR_I64_ATOMIC_XOR32_U => return c"i64.atomic.rmw32.xor_u".as_ptr(),
            EXPR_I32_ATOMIC_EXCHANGE => return c"i32.atomic.rmw.xchg".as_ptr(),
            EXPR_I64_ATOMIC_EXCHANGE => return c"i64.atomic.rmw.xchg".as_ptr(),
            EXPR_I32_ATOMIC_EXCHANGE8_U => return c"i32.atomic.rmw8.xchg_u".as_ptr(),
            EXPR_I32_ATOMIC_EXCHANGE16_U => return c"i32.atomic.rmw16.xchg_u".as_ptr(),
            EXPR_I64_ATOMIC_EXCHANGE8_U => return c"i64.atomic.rmw8.xchg_u".as_ptr(),
            EXPR_I64_ATOMIC_EXCHANGE16_U => return c"i64.atomic.rmw16.xchg_u".as_ptr(),
            EXPR_I64_ATOMIC_EXCHANGE32_U => return c"i64.atomic.rmw32.xchg_u".as_ptr(),
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE => return c"i32.atomic.rmw.cmpxchg".as_ptr(),
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE => return c"i64.atomic.rmw.cmpxchg".as_ptr(),
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => return c"i32.atomic.rmw8.cmpxchg_u".as_ptr(),
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => return c"i32.atomic.rmw16.cmpxchg_u".as_ptr(),
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => return c"i64.atomic.rmw8.cmpxchg_u".as_ptr(),
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => return c"i64.atomic.rmw16.cmpxchg_u".as_ptr(),
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => return c"i64.atomic.rmw32.cmpxchg_u".as_ptr(),
            EXPR_ATOMIC_FENCE => return c"atomic.fence".as_ptr(),
            EXPR_I32_S_CONVERT_SAT_F32 => return c"i32.trunc_sat_f32_s".as_ptr(),
            EXPR_I32_U_CONVERT_SAT_F32 => return c"i32.trunc_sat_f32_u".as_ptr(),
            EXPR_I32_S_CONVERT_SAT_F64 => return c"i32.trunc_sat_f64_s".as_ptr(),
            EXPR_I32_U_CONVERT_SAT_F64 => return c"i32.trunc_sat_f64_u".as_ptr(),
            EXPR_I64_S_CONVERT_SAT_F32 => return c"i64.trunc_sat_f32_s".as_ptr(),
            EXPR_I64_U_CONVERT_SAT_F32 => return c"i64.trunc_sat_f32_u".as_ptr(),
            EXPR_I64_S_CONVERT_SAT_F64 => return c"i64.trunc_sat_f64_s".as_ptr(),
            EXPR_I64_U_CONVERT_SAT_F64 => return c"i64.trunc_sat_f64_u".as_ptr(),
            EXPR_DATA_DROP => return c"data.drop".as_ptr(),
            EXPR_TABLE_INIT => return c"table.init".as_ptr(),
            EXPR_ELEM_DROP => return c"elem.drop".as_ptr(),
            EXPR_TABLE_COPY => return c"table.copy".as_ptr(),
            EXPR_TABLE_SIZE => return c"table.size".as_ptr(),
            EXPR_I64_ADD128 => return c"i64.add128".as_ptr(),
            EXPR_I64_SUB128 => return c"i64.sub128".as_ptr(),
            EXPR_I64_MUL_WIDE_S => return c"i64.mul_wide_s".as_ptr(),
            EXPR_I64_MUL_WIDE_U => return c"i64.mul_wide_u".as_ptr(),
            EXPR_MEMORY_INIT => return c"memory.init".as_ptr(),
            EXPR_MEMORY_COPY => return c"memory.copy".as_ptr(),
            EXPR_MEMORY_FILL => return c"memory.fill".as_ptr(),
            EXPR_TABLE_GROW => return c"table.grow".as_ptr(),
            EXPR_TABLE_FILL => return c"table.fill".as_ptr(),
            EXPR_STRUCT_NEW => return c"struct.new".as_ptr(),
            EXPR_STRUCT_NEW_DEFAULT => return c"struct.new_default".as_ptr(),
            EXPR_STRUCT_GET => return c"struct.get".as_ptr(),
            EXPR_STRUCT_GET_S => return c"struct.get_s".as_ptr(),
            EXPR_STRUCT_GET_U => return c"struct.get_u".as_ptr(),
            EXPR_STRUCT_SET => return c"struct.set".as_ptr(),
            EXPR_ARRAY_NEW => return c"array.new".as_ptr(),
            EXPR_ARRAY_NEW_DEFAULT => return c"array.new_default".as_ptr(),
            EXPR_ARRAY_NEW_FIXED => return c"array.new_fixed".as_ptr(),
            EXPR_ARRAY_NEW_DATA => return c"array.new_data".as_ptr(),
            EXPR_ARRAY_NEW_ELEM => return c"array.new_elem".as_ptr(),
            EXPR_ARRAY_GET => return c"array.get".as_ptr(),
            EXPR_ARRAY_GET_S => return c"array.get_s".as_ptr(),
            EXPR_ARRAY_GET_U => return c"array.get_u".as_ptr(),
            EXPR_ARRAY_SET => return c"array.set".as_ptr(),
            EXPR_ARRAY_LEN => return c"array.len".as_ptr(),
            EXPR_ARRAY_FILL => return c"array.fill".as_ptr(),
            EXPR_ARRAY_COPY => return c"array.copy".as_ptr(),
            EXPR_ARRAY_INIT_DATA => return c"array.init_data".as_ptr(),
            EXPR_ARRAY_INIT_ELEM => return c"array.init_elem".as_ptr(),
            EXPR_REF_TEST => return c"ref.test".as_ptr(),
            EXPR_REF_TEST_NULL => return c"ref.test null".as_ptr(),
            EXPR_REF_CAST => return c"ref.cast".as_ptr(),
            EXPR_REF_CAST_NULL => return c"ref.cast null".as_ptr(),
            EXPR_BR_ON_CAST => return c"br_on_cast".as_ptr(),
            EXPR_BR_ON_CAST_FAIL => return c"br_on_cast_fail".as_ptr(),
            EXPR_ANY_CONVERT_EXTERN => return c"any.convert_extern".as_ptr(),
            EXPR_EXTERN_CONVERT_ANY => return c"extern.convert_any".as_ptr(),
            EXPR_REF_I31 => return c"ref.i31".as_ptr(),
            EXPR_I31_GET_S => return c"i31.get_s".as_ptr(),
            EXPR_I31_GET_U => return c"i31.get_u".as_ptr(),
            EXPR_REF_I31_SHARED => return c"ref.i31_shared".as_ptr(),
            EXPR_STRUCT_NEW_DESC => return c"struct.new_desc".as_ptr(),
            EXPR_STRUCT_NEW_DEFAULT_DESC => return c"struct.new_default_desc".as_ptr(),
            EXPR_REF_GET_DESC => return c"ref.get_desc".as_ptr(),
            EXPR_REF_CAST_DESC_EQ => return c"ref.cast_desc_eq".as_ptr(),
            EXPR_REF_CAST_DESC_EQ_NULL => return c"ref.cast_desc_eq null".as_ptr(),
            EXPR_BR_ON_CAST_DESC_EQ => return c"br_on_cast_desc_eq".as_ptr(),
            EXPR_BR_ON_CAST_DESC_EQ_FAIL => return c"br_on_cast_desc_eq_fail".as_ptr(),
            EXPR_REF_CAST_NOP => return c"ref.cast_nop".as_ptr(),
            EXPR_STRING_NEW_UTF8 => return c"string.new_utf8".as_ptr(),
            EXPR_STRING_NEW_WTF16 => return c"string.new_wtf16".as_ptr(),
            EXPR_STRING_CONST => return c"string.const".as_ptr(),
            EXPR_STRING_MEASURE_UTF8 => return c"string.measure_utf8".as_ptr(),
            EXPR_STRING_MEASURE_WTF8 => return c"string.measure_wtf8".as_ptr(),
            EXPR_STRING_MEASURE_WTF16 => return c"string.measure_wtf16".as_ptr(),
            EXPR_STRING_ENCODE_UTF8 => return c"string.encode_utf8".as_ptr(),
            EXPR_STRING_ENCODE_WTF16 => return c"string.encode_wtf16".as_ptr(),
            EXPR_STRING_CONCAT => return c"string.concat".as_ptr(),
            EXPR_STRING_EQ => return c"string.eq".as_ptr(),
            EXPR_STRING_IS_USV_SEQUENCE => return c"string.is_usv_sequence".as_ptr(),
            EXPR_STRING_NEW_LOSSY_UTF8 => return c"string.new_lossy_utf8".as_ptr(),
            EXPR_STRING_NEW_WTF8 => return c"string.new_wtf8".as_ptr(),
            EXPR_STRING_ENCODE_LOSSY_UTF8 => return c"string.encode_lossy_utf8".as_ptr(),
            EXPR_STRING_ENCODE_WTF8 => return c"string.encode_wtf8".as_ptr(),
            EXPR_STRING_NEW_UTF8_TRY => return c"string.new_utf8_try".as_ptr(),
            EXPR_STRING_AS_WTF8 => return c"string.as_wtf8".as_ptr(),
            EXPR_STRING_VIEW_WTF8_ADVANCE => return c"stringview_wtf8.advance".as_ptr(),
            EXPR_STRING_VIEW_WTF8_ENCODE_UTF8 => return c"stringview_wtf8.encode_utf8".as_ptr(),
            EXPR_STRING_VIEW_WTF8_SLICE => return c"stringview_wtf8.slice".as_ptr(),
            EXPR_STRING_VIEW_WTF8_ENCODE_LOSSY_UTF8 => return c"stringview_wtf8.encode_lossy_utf8".as_ptr(),
            EXPR_STRING_VIEW_WTF8_ENCODE_WTF8 => return c"stringview_wtf8.encode_wtf8".as_ptr(),
            EXPR_STRING_AS_WTF16 => return c"string.as_wtf16".as_ptr(),
            EXPR_STRING_VIEW_WTF16_LENGTH => return c"stringview_wtf16.length".as_ptr(),
            EXPR_STRING_VIEW_WTF16_GET_CODEUNIT => return c"stringview_wtf16.get_codeunit".as_ptr(),
            EXPR_STRING_VIEW_WTF16_ENCODE => return c"stringview_wtf16.encode".as_ptr(),
            EXPR_STRING_VIEW_WTF16_SLICE => return c"stringview_wtf16.slice".as_ptr(),
            EXPR_STRING_AS_ITER => return c"string.as_iter".as_ptr(),
            EXPR_STRING_VIEW_ITER_NEXT => return c"stringview_iter.next".as_ptr(),
            EXPR_STRING_VIEW_ITER_ADVANCE => return c"stringview_iter.advance".as_ptr(),
            EXPR_STRING_VIEW_ITER_REWIND => return c"stringview_iter.rewind".as_ptr(),
            EXPR_STRING_VIEW_ITER_SLICE => return c"stringview_iter.slice".as_ptr(),
            EXPR_STRING_COMPARE => return c"string.compare".as_ptr(),
            EXPR_STRING_FROM_CODE_POINT => return c"string.from_code_point".as_ptr(),
            EXPR_STRING_HASH => return c"string.hash".as_ptr(),
            EXPR_STRING_NEW_UTF8_ARRAY => return c"string.new_utf8_array".as_ptr(),
            EXPR_STRING_NEW_WTF16_ARRAY => return c"string.new_wtf16_array".as_ptr(),
            EXPR_STRING_ENCODE_UTF8_ARRAY => return c"string.encode_utf8_array".as_ptr(),
            EXPR_STRING_ENCODE_WTF16_ARRAY => return c"string.encode_wtf16_array".as_ptr(),
            EXPR_STRING_NEW_LOSSY_UTF8_ARRAY => return c"string.new_lossy_utf8_array".as_ptr(),
            EXPR_STRING_NEW_WTF8_ARRAY => return c"string.new_wtf8_array".as_ptr(),
            EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY => return c"string.encode_lossy_utf8_array".as_ptr(),
            EXPR_STRING_ENCODE_WTF8_ARRAY => return c"string.encode_wtf8_array".as_ptr(),
            EXPR_STRING_NEW_UTF8_ARRAY_TRY => return c"string.new_utf8_array_try".as_ptr(),
            EXPR_PAUSE => return c"pause".as_ptr(),
            EXPR_STRUCT_WAIT => return c"struct.wait".as_ptr(),
            EXPR_WAITQUEUE_NOTIFY => return c"waitqueue.notify".as_ptr(),
            EXPR_WAITQUEUE_NEW => return c"waitqueue.new".as_ptr(),
            EXPR_ARRAY_WAIT => return c"array.wait".as_ptr(),
            EXPR_PUBLISH => return c"publish".as_ptr(),
            EXPR_STRUCT_ATOMIC_GET => return c"struct.atomic.get".as_ptr(),
            EXPR_STRUCT_ATOMIC_GET_S => return c"struct.atomic.get_s".as_ptr(),
            EXPR_STRUCT_ATOMIC_GET_U => return c"struct.atomic.get_u".as_ptr(),
            EXPR_STRUCT_ATOMIC_SET => return c"struct.atomic.set".as_ptr(),
            EXPR_STRUCT_ATOMIC_ADD => return c"struct.atomic.rmw.add".as_ptr(),
            EXPR_STRUCT_ATOMIC_SUB => return c"struct.atomic.rmw.sub".as_ptr(),
            EXPR_STRUCT_ATOMIC_AND => return c"struct.atomic.rmw.and".as_ptr(),
            EXPR_STRUCT_ATOMIC_OR => return c"struct.atomic.rmw.or".as_ptr(),
            EXPR_STRUCT_ATOMIC_XOR => return c"struct.atomic.rmw.xor".as_ptr(),
            EXPR_STRUCT_ATOMIC_EXCHANGE => return c"struct.atomic.rmw.xchg".as_ptr(),
            EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE => return c"struct.atomic.rmw.cmpxchg".as_ptr(),
            EXPR_ARRAY_ATOMIC_GET => return c"array.atomic.get".as_ptr(),
            EXPR_ARRAY_ATOMIC_GET_S => return c"array.atomic.get_s".as_ptr(),
            EXPR_ARRAY_ATOMIC_GET_U => return c"array.atomic.get_u".as_ptr(),
            EXPR_ARRAY_ATOMIC_SET => return c"array.atomic.set".as_ptr(),
            EXPR_ARRAY_ATOMIC_ADD => return c"array.atomic.rmw.add".as_ptr(),
            EXPR_ARRAY_ATOMIC_SUB => return c"array.atomic.rmw.sub".as_ptr(),
            EXPR_ARRAY_ATOMIC_AND => return c"array.atomic.rmw.and".as_ptr(),
            EXPR_ARRAY_ATOMIC_OR => return c"array.atomic.rmw.or".as_ptr(),
            EXPR_ARRAY_ATOMIC_XOR => return c"array.atomic.rmw.xor".as_ptr(),
            EXPR_ARRAY_ATOMIC_EXCHANGE => return c"array.atomic.rmw.xchg".as_ptr(),
            EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => return c"array.atomic.rmw.cmpxchg".as_ptr(),
            EXPR_I32_S_EXTEND_I8 => return c"i32.extend8_s".as_ptr(),
            EXPR_I32_S_EXTEND_I16 => return c"i32.extend16_s".as_ptr(),
            EXPR_I64_S_EXTEND_I8 => return c"i64.extend8_s".as_ptr(),
            EXPR_I64_S_EXTEND_I16 => return c"i64.extend16_s".as_ptr(),
            EXPR_I64_S_EXTEND_I32 => return c"i64.extend32_s".as_ptr(),
            EXPR_CONT_NEW => return c"cont.new".as_ptr(),
            EXPR_CONT_BIND => return c"cont.bind".as_ptr(),
            EXPR_SUSPEND => return c"suspend".as_ptr(),
            EXPR_RESUME => return c"resume".as_ptr(),
            EXPR_RESUME_THROW => return c"resume_throw".as_ptr(),
            EXPR_RESUME_THROW_REF => return c"resume_throw_ref".as_ptr(),
            EXPR_SWITCH => return c"switch".as_ptr(),
            NUMERIC_PREFIX | SIMD_PREFIX | ATOMIC_PREFIX | GC_PREFIX => return c"unknown".as_ptr(),
            _ => {}
        }
        // Even though the switch above handles all well-defined enum values,
        // random modules (e.g. fuzzer generated) can call this function with
        // random (invalid) opcodes. Handle those here:
        c"invalid opcode".as_ptr()
    }

    #[inline]
    pub unsafe fn is_prefix_opcode(opcode: WasmOpcode) -> bool {
        match opcode {
            GC_PREFIX | NUMERIC_PREFIX | SIMD_PREFIX | ATOMIC_PREFIX => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn is_breakable(opcode: WasmOpcode) -> bool {
        match opcode {
            EXPR_BLOCK | EXPR_TRY | EXPR_CATCH | EXPR_LOOP | EXPR_ELSE => false,
            _ => true,
        }
    }

    #[inline]
    pub unsafe fn is_relaxed_simd_opcode(opcode: WasmOpcode) -> bool {
        // Relaxed SIMD opcodes have the SIMD prefix (0xfd) shifted by 12 bits, and
        // nibble 3 must be 0x1. I.e. their encoded opcode is in [0xfd100, 0xfd1ff].
        const { assert!(SIMD_PREFIX as i32 == 0xfd) };
        (opcode & 0xfff00) == 0xfd100
    }

    #[inline]
    pub unsafe fn is_fp16_simd_opcode(opcode: WasmOpcode) -> bool {
        (opcode as i32 >= EXPR_F16X8_SPLAT as i32 && opcode as i32 <= EXPR_F16X8_REPLACE_LANE as i32)
            || (opcode as i32 >= EXPR_F16X8_ABS as i32 && opcode as i32 <= EXPR_F16X8_QFMS as i32)
    }

    #[inline]
    pub unsafe fn is_atomic_rmw_opcode(opcode: WasmOpcode) -> bool {
        // Read-modify-write operations are the atomic binary operations
        // (add, sub, and, or, xor, xchg) and compare-exchange.
        opcode as i32 >= EXPR_I32_ATOMIC_ADD as i32 && opcode as i32 <= EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U as i32
    }

    /// Extract the prefix byte (or 0x00) from a {WasmOpcode}.
    #[inline]
    pub unsafe fn extract_prefix(opcode: WasmOpcode) -> u8 {
        // See comment on {WasmOpcode} for the encoding.
        (if opcode as i32 > 0xffff { opcode as i32 >> 12 } else { opcode as i32 >> 8 }) as u8
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmOpcodeSig {
    SigEnum_None,
    SigEnum_s_s,
    SigEnum_s_f,
    SigEnum_s_d,
    SigEnum_s_ss,
    SigEnum_s_i,
    SigEnum_s_l,
    SigEnum_s_si,
    SigEnum_i_s,
    SigEnum_v_is,
    SigEnum_s_sss,
    SigEnum_s_is,
    SigEnum_d_d,
    SigEnum_d_dd,
    SigEnum_d_f,
    SigEnum_d_i,
    SigEnum_d_id,
    SigEnum_d_l,
    SigEnum_f_d,
    SigEnum_f_f,
    SigEnum_f_ff,
    SigEnum_f_i,
    SigEnum_f_if,
    SigEnum_f_l,
    SigEnum_i_a,
    SigEnum_i_ci,
    SigEnum_i_d,
    SigEnum_i_dd,
    SigEnum_i_f,
    SigEnum_i_ff,
    SigEnum_i_i,
    SigEnum_i_ii,
    SigEnum_i_iii,
    SigEnum_i_iil,
    SigEnum_i_ill,
    SigEnum_i_l,
    SigEnum_i_li,
    SigEnum_i_lii,
    SigEnum_i_lil,
    SigEnum_i_lll,
    SigEnum_i_ll,
    SigEnum_i_qq,
    SigEnum_i_v,
    SigEnum_l_d,
    SigEnum_l_f,
    SigEnum_l_i,
    SigEnum_l_il,
    SigEnum_l_ill,
    SigEnum_l_l,
    SigEnum_l_ll,
    SigEnum_l_lll,
    SigEnum_v_id,
    SigEnum_v_if,
    SigEnum_v_i,
    SigEnum_v_ii,
    SigEnum_v_iii,
    SigEnum_v_il,
    SigEnum_v_li,
    SigEnum_v_ll,
    SigEnum_v_v,
}

pub static SIG_D_D: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_D_D.p() as *const ValueType,
});

pub static SIG_D_DD: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_D_DD.p() as *const ValueType,
});

pub static SIG_D_F: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_D_F.p() as *const ValueType,
});

pub static SIG_D_I: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_D_I.p() as *const ValueType,
});

pub static SIG_D_ID: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_D_ID.p() as *const ValueType,
});

pub static SIG_D_L: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_D_L.p() as *const ValueType,
});

pub static SIG_F_D: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_F_D.p() as *const ValueType,
});

pub static SIG_F_F: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_F_F.p() as *const ValueType,
});

pub static SIG_F_FF: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_F_FF.p() as *const ValueType,
});

pub static SIG_F_I: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_F_I.p() as *const ValueType,
});

pub static SIG_F_IF: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_F_IF.p() as *const ValueType,
});

pub static SIG_F_L: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_F_L.p() as *const ValueType,
});

pub static SIG_I_A: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_I_A.p() as *const ValueType,
});

pub static SIG_I_CI: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_CI.p() as *const ValueType,
});

pub static SIG_I_D: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_I_D.p() as *const ValueType,
});

pub static SIG_I_DD: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_DD.p() as *const ValueType,
});

pub static SIG_I_F: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_I_F.p() as *const ValueType,
});

pub static SIG_I_FF: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_FF.p() as *const ValueType,
});

pub static SIG_I_I: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_I_I.p() as *const ValueType,
});

pub static SIG_I_II: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_II.p() as *const ValueType,
});

pub static SIG_I_III: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_I_III.p() as *const ValueType,
});

pub static SIG_I_IIL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_I_IIL.p() as *const ValueType,
});

pub static SIG_I_ILL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_I_ILL.p() as *const ValueType,
});

pub static SIG_I_L: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_I_L.p() as *const ValueType,
});

pub static SIG_I_LI: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_LI.p() as *const ValueType,
});

pub static SIG_I_LII: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_I_LII.p() as *const ValueType,
});

pub static SIG_I_LIL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_I_LIL.p() as *const ValueType,
});

pub static SIG_I_LL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_LL.p() as *const ValueType,
});

pub static SIG_I_LLL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_I_LLL.p() as *const ValueType,
});

pub static SIG_I_QQ: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_I_QQ.p() as *const ValueType,
});

pub static SIG_I_S: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_I_S.p() as *const ValueType,
});

pub static SIG_I_V: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 0,
    reps: TYPES_I_V.p() as *const ValueType,
});

pub static SIG_L_D: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_L_D.p() as *const ValueType,
});

pub static SIG_L_F: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_L_F.p() as *const ValueType,
});

pub static SIG_L_I: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_L_I.p() as *const ValueType,
});

pub static SIG_L_IL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_L_IL.p() as *const ValueType,
});

pub static SIG_L_ILL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_L_ILL.p() as *const ValueType,
});

pub static SIG_L_L: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_L_L.p() as *const ValueType,
});

pub static SIG_L_LL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_L_LL.p() as *const ValueType,
});

pub static SIG_L_LLL: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_L_LLL.p() as *const ValueType,
});

pub static SIG_S_D: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_S_D.p() as *const ValueType,
});

pub static SIG_S_F: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_S_F.p() as *const ValueType,
});

pub static SIG_S_I: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_S_I.p() as *const ValueType,
});

pub static SIG_S_IS: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_S_IS.p() as *const ValueType,
});

pub static SIG_S_L: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_S_L.p() as *const ValueType,
});

pub static SIG_S_S: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TYPES_S_S.p() as *const ValueType,
});

pub static SIG_S_SI: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_S_SI.p() as *const ValueType,
});

pub static SIG_S_SS: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 2,
    reps: TYPES_S_SS.p() as *const ValueType,
});

pub static SIG_S_SSS: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 3,
    reps: TYPES_S_SSS.p() as *const ValueType,
});

pub static SIG_V_I: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 1, reps: (TYPES_V_I.p() as *const ValueType).add(1) }
});

pub static SIG_V_ID: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_ID.p() as *const ValueType).add(1) }
});

pub static SIG_V_IF: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_IF.p() as *const ValueType).add(1) }
});

pub static SIG_V_II: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_II.p() as *const ValueType).add(1) }
});

pub static SIG_V_III: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 3, reps: (TYPES_V_III.p() as *const ValueType).add(1) }
});

pub static SIG_V_IL: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_IL.p() as *const ValueType).add(1) }
});

pub static SIG_V_IS: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_IS.p() as *const ValueType).add(1) }
});

pub static SIG_V_LI: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_LI.p() as *const ValueType).add(1) }
});

pub static SIG_V_LL: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 2, reps: (TYPES_V_LL.p() as *const ValueType).add(1) }
});

pub static SIG_V_V: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count: 0, parameter_count: 0, reps: (TYPES_V_V.p() as *const ValueType).add(1) }
});

pub static TYPES_D_D: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_D_DD: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_D_F: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_D_I: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_D_ID: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_D_L: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_F_D: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_F_F: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_F_FF: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_F_I: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_F_IF: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_F_L: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_A: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 5653 } },
]);

pub static TYPES_I_CI: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 5189 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_I_D: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_I_DD: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_I_F: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_I_FF: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_I_I: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_I_II: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_I_III: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_I_IIL: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_ILL: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_L: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_LI: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_I_LII: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_I_LIL: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_LL: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_LLL: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_I_QQ: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 8213 } },
    ValueType { base: ValueTypeBase { bit_field: 8213 } },
]);

pub static TYPES_I_S: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static TYPES_I_V: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 11808 } }]);

pub static TYPES_L_D: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_L_F: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_L_I: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_L_IL: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_L_ILL: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_L_L: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_L_LL: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_L_LLL: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_S_D: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_S_F: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_S_I: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_S_IS: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static TYPES_S_L: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_S_S: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static TYPES_S_SI: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_S_SS: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static TYPES_S_SSS: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static TYPES_V_I: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_V_ID: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static TYPES_V_IF: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
]);

pub static TYPES_V_II: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_V_III: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_V_IL: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_V_IS: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static TYPES_V_LI: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static TYPES_V_LL: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 2 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
]);

pub static TYPES_V_V: rt::Const<[ValueType; 1]> = rt::Const::new([ValueType { base: ValueTypeBase { bit_field: 2 } }]);

pub static CACHED_SIGS: rt::Const<[*const Signature<ValueType>; 60]> = rt::Const::new([
    std::ptr::null::<Signature<ValueType>>(),
    SIG_S_S.p(),
    SIG_S_F.p(),
    SIG_S_D.p(),
    SIG_S_SS.p(),
    SIG_S_I.p(),
    SIG_S_L.p(),
    SIG_S_SI.p(),
    SIG_I_S.p(),
    SIG_V_IS.p(),
    SIG_S_SSS.p(),
    SIG_S_IS.p(),
    SIG_D_D.p(),
    SIG_D_DD.p(),
    SIG_D_F.p(),
    SIG_D_I.p(),
    SIG_D_ID.p(),
    SIG_D_L.p(),
    SIG_F_D.p(),
    SIG_F_F.p(),
    SIG_F_FF.p(),
    SIG_F_I.p(),
    SIG_F_IF.p(),
    SIG_F_L.p(),
    SIG_I_A.p(),
    SIG_I_CI.p(),
    SIG_I_D.p(),
    SIG_I_DD.p(),
    SIG_I_F.p(),
    SIG_I_FF.p(),
    SIG_I_I.p(),
    SIG_I_II.p(),
    SIG_I_III.p(),
    SIG_I_IIL.p(),
    SIG_I_ILL.p(),
    SIG_I_L.p(),
    SIG_I_LI.p(),
    SIG_I_LII.p(),
    SIG_I_LIL.p(),
    SIG_I_LLL.p(),
    SIG_I_LL.p(),
    SIG_I_QQ.p(),
    SIG_I_V.p(),
    SIG_L_D.p(),
    SIG_L_F.p(),
    SIG_L_I.p(),
    SIG_L_IL.p(),
    SIG_L_ILL.p(),
    SIG_L_L.p(),
    SIG_L_LL.p(),
    SIG_L_LLL.p(),
    SIG_V_ID.p(),
    SIG_V_IF.p(),
    SIG_V_I.p(),
    SIG_V_II.p(),
    SIG_V_III.p(),
    SIG_V_IL.p(),
    SIG_V_LI.p(),
    SIG_V_LL.p(),
    SIG_V_V.p(),
]);

pub static SHORT_SIG_TABLE: rt::Const<array<WasmOpcodeSig, 256>> = rt::Const::new(array::<WasmOpcodeSig, 256> {
    __elems: [
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_i_i,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_l,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ll,
        WasmOpcodeSig::SigEnum_i_ff,
        WasmOpcodeSig::SigEnum_i_ff,
        WasmOpcodeSig::SigEnum_i_ff,
        WasmOpcodeSig::SigEnum_i_ff,
        WasmOpcodeSig::SigEnum_i_ff,
        WasmOpcodeSig::SigEnum_i_ff,
        WasmOpcodeSig::SigEnum_i_dd,
        WasmOpcodeSig::SigEnum_i_dd,
        WasmOpcodeSig::SigEnum_i_dd,
        WasmOpcodeSig::SigEnum_i_dd,
        WasmOpcodeSig::SigEnum_i_dd,
        WasmOpcodeSig::SigEnum_i_dd,
        WasmOpcodeSig::SigEnum_i_i,
        WasmOpcodeSig::SigEnum_i_i,
        WasmOpcodeSig::SigEnum_i_i,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_i_ii,
        WasmOpcodeSig::SigEnum_l_l,
        WasmOpcodeSig::SigEnum_l_l,
        WasmOpcodeSig::SigEnum_l_l,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_l_ll,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_f,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_f_ff,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_d,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_d_dd,
        WasmOpcodeSig::SigEnum_i_l,
        WasmOpcodeSig::SigEnum_i_f,
        WasmOpcodeSig::SigEnum_i_f,
        WasmOpcodeSig::SigEnum_i_d,
        WasmOpcodeSig::SigEnum_i_d,
        WasmOpcodeSig::SigEnum_l_i,
        WasmOpcodeSig::SigEnum_l_i,
        WasmOpcodeSig::SigEnum_l_f,
        WasmOpcodeSig::SigEnum_l_f,
        WasmOpcodeSig::SigEnum_l_d,
        WasmOpcodeSig::SigEnum_l_d,
        WasmOpcodeSig::SigEnum_f_i,
        WasmOpcodeSig::SigEnum_f_i,
        WasmOpcodeSig::SigEnum_f_l,
        WasmOpcodeSig::SigEnum_f_l,
        WasmOpcodeSig::SigEnum_f_d,
        WasmOpcodeSig::SigEnum_d_i,
        WasmOpcodeSig::SigEnum_d_i,
        WasmOpcodeSig::SigEnum_d_l,
        WasmOpcodeSig::SigEnum_d_l,
        WasmOpcodeSig::SigEnum_d_f,
        WasmOpcodeSig::SigEnum_i_f,
        WasmOpcodeSig::SigEnum_l_d,
        WasmOpcodeSig::SigEnum_f_i,
        WasmOpcodeSig::SigEnum_d_l,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
    ],
});

pub static SIMD_EXPR_SIG_TABLE: rt::Const<array<WasmOpcodeSig, 256>> = rt::Const::new(array::<WasmOpcodeSig, 256> {
    __elems: [
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_v_is,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_l,
        WasmOpcodeSig::SigEnum_s_f,
        WasmOpcodeSig::SigEnum_s_d,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_sss,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_s_is,
        WasmOpcodeSig::SigEnum_s_is,
        WasmOpcodeSig::SigEnum_s_is,
        WasmOpcodeSig::SigEnum_s_is,
        WasmOpcodeSig::SigEnum_v_is,
        WasmOpcodeSig::SigEnum_v_is,
        WasmOpcodeSig::SigEnum_v_is,
        WasmOpcodeSig::SigEnum_v_is,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_i,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_i_s,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_si,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_ss,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
        WasmOpcodeSig::SigEnum_s_s,
    ],
});

pub static RELAXED_SIMD_EXPR_SIG_TABLE: rt::Const<array<WasmOpcodeSig, 256>> =
    rt::Const::new(array::<WasmOpcodeSig, 256> {
        __elems: [
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_s_f,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_ss,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_s_s,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_s_sss,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
        ],
    });

pub static ATOMIC_EXPR_SIG_TABLE_MEM32: rt::Const<array<WasmOpcodeSig, 256>> =
    rt::Const::new(array::<WasmOpcodeSig, 256> {
        __elems: [
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_iil,
            WasmOpcodeSig::SigEnum_i_ill,
            WasmOpcodeSig::SigEnum_v_v,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_i_i,
            WasmOpcodeSig::SigEnum_l_i,
            WasmOpcodeSig::SigEnum_i_i,
            WasmOpcodeSig::SigEnum_i_i,
            WasmOpcodeSig::SigEnum_l_i,
            WasmOpcodeSig::SigEnum_l_i,
            WasmOpcodeSig::SigEnum_l_i,
            WasmOpcodeSig::SigEnum_v_ii,
            WasmOpcodeSig::SigEnum_v_il,
            WasmOpcodeSig::SigEnum_v_ii,
            WasmOpcodeSig::SigEnum_v_ii,
            WasmOpcodeSig::SigEnum_v_il,
            WasmOpcodeSig::SigEnum_v_il,
            WasmOpcodeSig::SigEnum_v_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_i_ii,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_l_il,
            WasmOpcodeSig::SigEnum_i_iii,
            WasmOpcodeSig::SigEnum_l_ill,
            WasmOpcodeSig::SigEnum_i_iii,
            WasmOpcodeSig::SigEnum_i_iii,
            WasmOpcodeSig::SigEnum_l_ill,
            WasmOpcodeSig::SigEnum_l_ill,
            WasmOpcodeSig::SigEnum_l_ill,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
        ],
    });

pub static ATOMIC_EXPR_SIG_TABLE_MEM64: rt::Const<array<WasmOpcodeSig, 256>> =
    rt::Const::new(array::<WasmOpcodeSig, 256> {
        __elems: [
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_lil,
            WasmOpcodeSig::SigEnum_i_lll,
            WasmOpcodeSig::SigEnum_v_v,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_i_l,
            WasmOpcodeSig::SigEnum_l_l,
            WasmOpcodeSig::SigEnum_i_l,
            WasmOpcodeSig::SigEnum_i_l,
            WasmOpcodeSig::SigEnum_l_l,
            WasmOpcodeSig::SigEnum_l_l,
            WasmOpcodeSig::SigEnum_l_l,
            WasmOpcodeSig::SigEnum_v_li,
            WasmOpcodeSig::SigEnum_v_ll,
            WasmOpcodeSig::SigEnum_v_li,
            WasmOpcodeSig::SigEnum_v_li,
            WasmOpcodeSig::SigEnum_v_ll,
            WasmOpcodeSig::SigEnum_v_ll,
            WasmOpcodeSig::SigEnum_v_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_i_li,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_l_ll,
            WasmOpcodeSig::SigEnum_i_lii,
            WasmOpcodeSig::SigEnum_l_lll,
            WasmOpcodeSig::SigEnum_i_lii,
            WasmOpcodeSig::SigEnum_i_lii,
            WasmOpcodeSig::SigEnum_l_lll,
            WasmOpcodeSig::SigEnum_l_lll,
            WasmOpcodeSig::SigEnum_l_lll,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
            WasmOpcodeSig::SigEnum_None,
        ],
    });

pub static NUMERIC_EXPR_SIG_TABLE: rt::Const<array<WasmOpcodeSig, 256>> = rt::Const::new(array::<WasmOpcodeSig, 256> {
    __elems: [
        WasmOpcodeSig::SigEnum_i_f,
        WasmOpcodeSig::SigEnum_i_f,
        WasmOpcodeSig::SigEnum_i_d,
        WasmOpcodeSig::SigEnum_i_d,
        WasmOpcodeSig::SigEnum_l_f,
        WasmOpcodeSig::SigEnum_l_f,
        WasmOpcodeSig::SigEnum_l_d,
        WasmOpcodeSig::SigEnum_l_d,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_v_v,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_v_iii,
        WasmOpcodeSig::SigEnum_v_v,
        WasmOpcodeSig::SigEnum_v_iii,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_i_v,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
        WasmOpcodeSig::SigEnum_None,
    ],
});

impl WasmOpcodes {
    #[inline]
    pub unsafe fn signature(opcode: WasmOpcode) -> *const Signature<ValueType> {
        match Self::extract_prefix(opcode) as WasmOpcode {
            0 => *(CACHED_SIGS.p() as *const *const Signature<ValueType>)
                .offset(*array::<WasmOpcodeSig, 256>::index_const(SHORT_SIG_TABLE.p(), opcode as usize) as isize),
            SIMD_PREFIX => {
                // Handle SIMD MVP opcodes (in [0xfd00, 0xfdff]).
                if opcode as i32 <= 0xfdff {
                    return *(CACHED_SIGS.p() as *const *const Signature<ValueType>).offset(
                        *array::<WasmOpcodeSig, 256>::index_const(
                            SIMD_EXPR_SIG_TABLE.p(),
                            (opcode & 0xff) as i32 as usize,
                        ) as isize,
                    );
                }
                // Handle relaxed SIMD opcodes (in [0xfd100, 0xfd1ff]).
                if Self::is_relaxed_simd_opcode(opcode) {
                    return *(CACHED_SIGS.p() as *const *const Signature<ValueType>).offset(
                        *array::<WasmOpcodeSig, 256>::index_const(
                            RELAXED_SIMD_EXPR_SIG_TABLE.p(),
                            (opcode & 0xff) as i32 as usize,
                        ) as isize,
                    );
                }
                std::ptr::null::<Signature<ValueType>>()
            }
            NUMERIC_PREFIX => *(CACHED_SIGS.p() as *const *const Signature<ValueType>).offset(
                *array::<WasmOpcodeSig, 256>::index_const(NUMERIC_EXPR_SIG_TABLE.p(), (opcode & 0xff) as i32 as usize)
                    as isize,
            ),
            _ => {
                // invalid prefix.
                unreachable!()
            }
        }
    }

    #[inline]
    pub unsafe fn signature_for_atomic_op(opcode: WasmOpcode, is_memory64: bool) -> *const Signature<ValueType> {
        if is_memory64 {
            *(CACHED_SIGS.p() as *const *const Signature<ValueType>).offset(*array::<WasmOpcodeSig, 256>::index_const(
                ATOMIC_EXPR_SIG_TABLE_MEM64.p(),
                (opcode & 0xff) as i32 as usize,
            ) as isize)
        } else {
            *(CACHED_SIGS.p() as *const *const Signature<ValueType>).offset(*array::<WasmOpcodeSig, 256>::index_const(
                ATOMIC_EXPR_SIG_TABLE_MEM32.p(),
                (opcode & 0xff) as i32 as usize,
            ) as isize)
        }
    }
}

pub unsafe fn print_function_sig(os: *mut basic_ostream, sig: *const Signature<ValueType>) -> *mut basic_ostream {
    if Signature::<ValueType>::return_count(sig) == 0 {
        print_str(os, c"v".as_ptr());
    }
    let range = Signature::<ValueType>::returns(sig);
    for ret_ in rt::values(range.begin(), range.end()) {
        print_i8(os, ret_.base.short_name());
    }
    print_str(os, c"_".as_ptr());
    if Signature::<ValueType>::parameter_count(sig) == 0 {
        print_str(os, c"v".as_ptr());
    }
    let range_2 = Signature::<ValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        print_i8(os, param.base.short_name());
    }
    os
}

pub unsafe fn is_js_compatible_signature(sig: *const CanonicalSig) -> bool {
    let range = Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>);
    for type_ in rt::values(range.begin(), range.end()) {
        if WASM_S128.eq_canonical_value_type(type_) {
            return false;
        }
        if type_.base.is_ref() && !type_.base.has_index() {
            match type_.base.generic_kind() {
                generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::CONT
                | generic_kind::NO_CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE => return false,
                _ => {}
            }
        } else if type_.base.has_index() && matches!(type_.base.ref_type_kind(), RefTypeKind::Cont) {
            return false;
        }
    }
    true
}
