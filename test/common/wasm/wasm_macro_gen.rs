// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-macro-gen.h

use crate::src::base::logging::unreachable;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_constants::ValueTypeCode;
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32_LOAD_MEM, EXPR_F32_STORE_MEM, EXPR_F64_LOAD_MEM, EXPR_F64_STORE_MEM, EXPR_I32_LOAD_MEM,
    EXPR_I32_LOAD_MEM16_S, EXPR_I32_LOAD_MEM16_U, EXPR_I32_LOAD_MEM8_S, EXPR_I32_LOAD_MEM8_U, EXPR_I32_STORE_MEM,
    EXPR_I32_STORE_MEM16, EXPR_I32_STORE_MEM8, EXPR_I64_LOAD_MEM, EXPR_I64_STORE_MEM, EXPR_S128_LOAD_MEM,
    EXPR_S128_STORE_MEM, WasmOpcode,
};

#[inline]
pub unsafe fn to_byte(x: i32) -> u8 { x as u8 }

#[inline]
pub unsafe fn to_byte_value_type_code(type_code: ValueTypeCode) -> u8 { type_code }

#[inline]
pub unsafe fn to_byte_module_type_index(type_index: ModuleTypeIndex) -> u8 { type_index.base.index as u8 }

macro_rules! sig_index {
    () => {
        0 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use sig_index;

macro_rules! func_index {
    () => {
        0 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use func_index;

macro_rules! entry_count {
    () => {
        1 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use entry_count;

macro_rules! entry_count_2 {
    () => {
        /* -- */
        1 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use entry_count_2;

// The table index field in an element segment was repurposed as a flags field.
// To specify a table index, we have to set the flag value to 2, followed by
// the table index.
macro_rules! table_index0 {
    () => {
        /* element for table 0 */
        0
    };
}
pub(crate) use table_index0;

macro_rules! br_target {
    () => {
        0 & (1u8 << 7).wrapping_sub(1)
    };
    ($v:expr) => {
        ($v & (1u32 << 7).wrapping_sub(1)) as u8
    };
}
pub(crate) use br_target;

macro_rules! br_target_2 {
    () => {
        1 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use br_target_2;

macro_rules! u32v_1 {
    () => {
        1 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use u32v_1;

macro_rules! u32v_1_2 {
    () => {
        /* locals count */
        0 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use u32v_1_2;

macro_rules! u32v_1_3 {
    () => {
        0 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use u32v_1_3;

macro_rules! u32v_1_4 {
    () => {
        /* !!! invalid body size !!! */
        4 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use u32v_1_4;

macro_rules! wasm_heap_type {
    ($heap_type:expr) => {
        (crate::src::wasm::value_type::HeapType::code(&raw const $heap_type) & 0x7f) as u8 as i32
    };
}
pub(crate) use wasm_heap_type;

#[inline]
pub unsafe fn load_store_opcode_of(type_: MachineType, store: bool) -> WasmOpcode {
    match type_.representation() {
        MachineRepresentation::Word8 => {
            if store {
                EXPR_I32_STORE_MEM8
            } else if type_.IsSigned() {
                EXPR_I32_LOAD_MEM8_S
            } else {
                EXPR_I32_LOAD_MEM8_U
            }
        }
        MachineRepresentation::Word16 => {
            if store {
                EXPR_I32_STORE_MEM16
            } else if type_.IsSigned() {
                EXPR_I32_LOAD_MEM16_S
            } else {
                EXPR_I32_LOAD_MEM16_U
            }
        }
        MachineRepresentation::Word32 => {
            if store {
                EXPR_I32_STORE_MEM
            } else {
                EXPR_I32_LOAD_MEM
            }
        }
        MachineRepresentation::Word64 => {
            if store {
                EXPR_I64_STORE_MEM
            } else {
                EXPR_I64_LOAD_MEM
            }
        }
        MachineRepresentation::Float32 => {
            if store {
                EXPR_F32_STORE_MEM
            } else {
                EXPR_F32_LOAD_MEM
            }
        }
        MachineRepresentation::Float64 => {
            if store {
                EXPR_F64_STORE_MEM
            } else {
                EXPR_F64_LOAD_MEM
            }
        }
        MachineRepresentation::Simd128 => {
            if store {
                EXPR_S128_STORE_MEM
            } else {
                EXPR_S128_LOAD_MEM
            }
        }
        _ => unreachable!(),
    }
}

/// See comment on {WasmOpcode} for the encoding.
/// This method handles opcodes with decoded length up to 3 bytes. Update if we
/// exceed that opcode length.
#[inline]
pub unsafe fn extract_prefixed_opcode_bytes(opcode: WasmOpcode) -> u16 {
    (if opcode as i32 > 0xffff { (opcode & 0x0fff) as i32 } else { (opcode & 0xff) as i32 }) as u16
}

macro_rules! lane {
    ($ptr:expr, $index:expr) => {
        *crate::lib::array::array::<i8, 16>::index_mut($ptr, $index)
    };
}
pub(crate) use lane;

macro_rules! lane_2 {
    ($ptr:expr, $index:expr) => {
        *crate::lib::array::array::<i32, 4>::index_mut($ptr, $index)
    };
}
pub(crate) use lane_2;

macro_rules! lane_3 {
    ($ptr:expr, $index:expr) => {
        *crate::lib::array::array::<i16, 8>::index_mut($ptr, $index)
    };
}
pub(crate) use lane_3;

// wasm_gc type definitions.
macro_rules! field_count {
    () => {
        1 & (1u8 << 7).wrapping_sub(1)
    };
}
pub(crate) use field_count;
