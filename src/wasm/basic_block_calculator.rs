// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/basic-block-calculator.cc, src/wasm/basic-block-calculator.h

use crate::src::base::vector::{Vector_const_WasmCodeRange, Vector_const_u8};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder::{BodyLocalDecls, BytecodeIterator, OpcodeLength};
use crate::src::wasm::wasm_opcodes::{
    kExprBr, kExprBrIf, kExprBrOnCast, kExprBrOnCastDescEq, kExprBrOnCastDescEqFail, kExprBrOnCastFail,
    kExprBrOnNonNull, kExprBrOnNull, kExprBrTable, kExprCallFunction, kExprCallIndirect, kExprCallRef, kExprCatch,
    kExprCatchAll, kExprDelegate, kExprElse, kExprEnd, kExprIf, kExprLoop, kExprRethrow, kExprReturn, kExprReturnCall,
    kExprReturnCallIndirect, kExprReturnCallRef, kExprThrow, kExprThrowRef, kExprUnreachable,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_WasmCodeRange;

impl BasicBlockCalculator {
    pub unsafe fn StartNewBlock(this: *mut Self, decoder: *mut Decoder) {
        (*this).current_basic_block_ = (*this).current_basic_block_.wrapping_add(1);
        (*this).current_basic_block_start_pos_ = Decoder::position(decoder);
    }

    pub unsafe fn EndCurrentBlock(this: *mut Self, decoder: *mut Decoder) {
        let final_instruction_length = OpcodeLength(Decoder::pc(decoder), Decoder::end(decoder)) as i32;
        ZoneVector_WasmCodeRange::emplace_back_u32_ref_u32(
            &raw mut (*this).basic_block_ranges_,
            &raw mut (*this).current_basic_block_start_pos_,
            &mut Decoder::position(decoder).wrapping_add(final_instruction_length as u32).wrapping_sub(1),
        );
    }

    pub unsafe fn ComputeBasicBlocks(this: *mut Self) {
        let mut locals = BodyLocalDecls::new();
        let mut iterator = rt::room!(BytecodeIterator);
        BytecodeIterator::ctor_BodyLocalDecls_ptr(
            &raw mut iterator,
            (*this).start_,
            (*this).end_,
            &raw mut locals,
            (*this).zone_,
        );
        let _iterator = rt::guard(&raw mut iterator);
        // Start function.
        (*this).current_basic_block_ = 0;
        (*this).current_basic_block_start_pos_ = 0;
        let mut at_block_end: bool = false;
        while BytecodeIterator::has_next(&raw const iterator) {
            let opcode = BytecodeIterator::current(&raw mut iterator);
            if at_block_end {
                Self::StartNewBlock(this, &raw mut iterator as *mut Decoder);
                at_block_end = false;
            }
            match opcode {
                kExprLoop => {
                    if Decoder::position(&raw const iterator.base) > (*this).current_basic_block_start_pos_ {
                        ZoneVector_WasmCodeRange::emplace_back_u32_ref_u32(
                            &raw mut (*this).basic_block_ranges_,
                            &raw mut (*this).current_basic_block_start_pos_,
                            &mut Decoder::position(&raw const iterator.base).wrapping_sub(1),
                        );
                        Self::StartNewBlock(this, &raw mut iterator as *mut Decoder);
                    }
                }
                kExprEnd
                | kExprIf
                | kExprElse
                | kExprUnreachable
                | kExprBr
                | kExprBrTable
                | kExprReturn
                | kExprDelegate
                | kExprRethrow
                | kExprThrow
                | kExprThrowRef
                | kExprCatch
                | kExprCatchAll
                | kExprBrIf
                | kExprBrOnNull
                | kExprBrOnNonNull
                | kExprBrOnCast
                | kExprBrOnCastFail
                | kExprBrOnCastDescEq
                | kExprBrOnCastDescEqFail
                | kExprReturnCall
                | kExprReturnCallIndirect
                | kExprReturnCallRef
                | kExprCallFunction
                | kExprCallIndirect
                | kExprCallRef => {
                    Self::EndCurrentBlock(this, &raw mut iterator as *mut Decoder);
                    at_block_end = true;
                }
                _ => {}
            }
            BytecodeIterator::next(&raw mut iterator);
        }
        if !at_block_end {
            ZoneVector_WasmCodeRange::emplace_back_u32_ref_u32(
                &raw mut (*this).basic_block_ranges_,
                &raw mut (*this).current_basic_block_start_pos_,
                &mut Decoder::position(&raw const iterator.base).wrapping_sub(1),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCalculator {
    pub zone_: *mut Zone,
    pub start_: *const u8,
    pub end_: *const u8,
    pub current_basic_block_: i32,
    pub current_basic_block_start_pos_: u32,
    pub basic_block_ranges_: ZoneVector_WasmCodeRange,
}

impl BasicBlockCalculator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, func_code: Vector_const_u8) -> Self {
        Self {
            zone_: zone,
            start_: func_code.begin(),
            end_: func_code.end(),
            current_basic_block_: -1,
            current_basic_block_start_pos_: 0,
            basic_block_ranges_: ZoneVector_WasmCodeRange::new(zone),
        }
    }

    #[inline]
    pub unsafe fn GetCodeRanges(this: *const Self) -> Vector_const_WasmCodeRange {
        Vector_const_WasmCodeRange::new_WasmCodeRange_ptr(
            ZoneVector_WasmCodeRange::begin(&raw const (*this).basic_block_ranges_),
            ZoneVector_WasmCodeRange::size(&raw const (*this).basic_block_ranges_),
        )
    }
}
