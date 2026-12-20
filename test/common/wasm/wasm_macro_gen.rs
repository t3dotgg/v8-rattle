// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-macro-gen.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_constants::ValueTypeCode;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprF32LoadMem, kExprF32StoreMem, kExprF64LoadMem, kExprF64StoreMem, kExprI32LoadMem,
    kExprI32LoadMem16S, kExprI32LoadMem16U, kExprI32LoadMem8S, kExprI32LoadMem8U, kExprI32StoreMem, kExprI32StoreMem16,
    kExprI32StoreMem8, kExprI64LoadMem, kExprI64StoreMem, kExprS128LoadMem, kExprS128StoreMem,
};

#[inline]
pub unsafe fn ToByte(x: i32) -> u8 { x as u8 }

#[inline]
pub unsafe fn ToByte_ValueTypeCode(type_code: ValueTypeCode) -> u8 { type_code }

#[inline]
pub unsafe fn ToByte_ModuleTypeIndex(type_index: ModuleTypeIndex) -> u8 { type_index.base.index as u8 }

#[inline]
pub unsafe fn LoadStoreOpcodeOf(type_: MachineType, store: bool) -> WasmOpcode {
    match type_.representation() {
        machine_representation::kWord8 => {
            if store {
                kExprI32StoreMem8
            } else if type_.IsSigned() {
                kExprI32LoadMem8S
            } else {
                kExprI32LoadMem8U
            }
        }
        machine_representation::kWord16 => {
            if store {
                kExprI32StoreMem16
            } else if type_.IsSigned() {
                kExprI32LoadMem16S
            } else {
                kExprI32LoadMem16U
            }
        }
        machine_representation::kWord32 => {
            if store {
                kExprI32StoreMem
            } else {
                kExprI32LoadMem
            }
        }
        machine_representation::kWord64 => {
            if store {
                kExprI64StoreMem
            } else {
                kExprI64LoadMem
            }
        }
        machine_representation::kFloat32 => {
            if store {
                kExprF32StoreMem
            } else {
                kExprF32LoadMem
            }
        }
        machine_representation::kFloat64 => {
            if store {
                kExprF64StoreMem
            } else {
                kExprF64LoadMem
            }
        }
        machine_representation::kSimd128 => {
            if store {
                kExprS128StoreMem
            } else {
                kExprS128LoadMem
            }
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

/// See comment on {WasmOpcode} for the encoding.
/// This method handles opcodes with decoded length up to 3 bytes. Update if we
/// exceed that opcode length.
#[inline]
pub unsafe fn ExtractPrefixedOpcodeBytes(opcode: WasmOpcode) -> u16 {
    (if opcode as i32 > 0xffff { (opcode & 0x0fff) as i32 } else { (opcode & 0xff) as i32 }) as u16
}
