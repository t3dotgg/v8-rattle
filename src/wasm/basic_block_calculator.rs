// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/basic-block-calculator.cc, src/wasm/basic-block-calculator.h

use crate::src::base::vector::base_Vector_d161b;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder::{BodyLocalDecls, BytecodeIterator, OpcodeLength};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_opcodes::{
    kExprBr, kExprBrIf, kExprBrOnCast, kExprBrOnCastDescEq, kExprBrOnCastDescEqFail, kExprBrOnCastFail,
    kExprBrOnNonNull, kExprBrOnNull, kExprBrTable, kExprCallFunction, kExprCallIndirect, kExprCallRef, kExprCatch,
    kExprCatchAll, kExprDelegate, kExprElse, kExprEnd, kExprIf, kExprLoop, kExprRethrow, kExprReturn, kExprReturnCall,
    kExprReturnCallIndirect, kExprReturnCallRef, kExprThrow, kExprThrowRef, kExprUnreachable,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl BasicBlockCalculator {
    pub unsafe fn StartNewBlock(this: *mut Self, decoder: *mut Decoder) {
        (*this).current_basic_block_ = (*this).current_basic_block_.wrapping_add(1);
        (*this).current_basic_block_start_pos_ = Decoder::position(decoder);
    }

    pub unsafe fn EndCurrentBlock(this: *mut Self, decoder: *mut Decoder) {
        let final_instruction_length = OpcodeLength(Decoder::pc(decoder), Decoder::end(decoder)) as i32;
        ZoneVector::<WasmCodeRange>::emplace_back_u32_ref_u32(
            &raw mut (*this).basic_block_ranges_,
            &raw mut (*this).current_basic_block_start_pos_,
            &mut Decoder::position(decoder).wrapping_add(final_instruction_length as u32).wrapping_sub(1),
        );
    }

    pub unsafe fn ComputeBasicBlocks(this: *mut Self) {
        // Basic block rules.
        // ------------------
        // 1. The first basic block starts at function offset 0.
        // 2. The 'else' instructions and the 'end' instructions end the current
        // block. They are the last instruction in the basic block and the next
        // instruction will start a new block. Likewise, all branch, call, tail-call,
        // 'unreachable', 'return', 'if' and throw instructions end the current block.
        // 3. The 'loop' instructions end the current block and start a new block.
        // 4. The first instruction after the end of a block starts a new block.
        // There can be unreachable instructions in between, which are not part of
        // any block.
        // 5. The last basic block ends at the offset of the final function 'end'
        // instruction.

        let mut locals = BodyLocalDecls::new();
        rt::local!(iterator, BytecodeIterator);
        BytecodeIterator::ctor_BodyLocalDecls_ptr(
            iterator,
            (*this).start_,
            (*this).end_,
            &raw mut locals,
            (*this).zone_,
        );
        let _iterator = rt::guard(iterator);
        // Start function.
        (*this).current_basic_block_ = 0;
        (*this).current_basic_block_start_pos_ = 0;
        let mut at_block_end = false;
        while BytecodeIterator::has_next(iterator) {
            let opcode = BytecodeIterator::current(iterator);
            if at_block_end {
                Self::StartNewBlock(this, iterator as *mut Decoder);
                at_block_end = false;
            }
            match opcode {
                kExprLoop => {
                    if Decoder::position(iterator as *const Decoder) > (*this).current_basic_block_start_pos_ {
                        ZoneVector::<WasmCodeRange>::emplace_back_u32_ref_u32(
                            &raw mut (*this).basic_block_ranges_,
                            &raw mut (*this).current_basic_block_start_pos_,
                            &mut Decoder::position(iterator as *const Decoder).wrapping_sub(1),
                        );
                        Self::StartNewBlock(this, iterator as *mut Decoder);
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
                    Self::EndCurrentBlock(this, iterator as *mut Decoder);
                    at_block_end = true;
                }
                _ => {}
            }
            BytecodeIterator::next(iterator);
        }
        if !at_block_end {
            ZoneVector::<WasmCodeRange>::emplace_back_u32_ref_u32(
                &raw mut (*this).basic_block_ranges_,
                &raw mut (*this).current_basic_block_start_pos_,
                &mut Decoder::position(iterator as *const Decoder).wrapping_sub(1),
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
    pub basic_block_ranges_: ZoneVector<WasmCodeRange>,
}

impl BasicBlockCalculator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, func_code: base_Vector_d161b<u8>) -> Self {
        Self {
            zone_: zone,
            start_: func_code.begin(),
            end_: func_code.end(),
            current_basic_block_: -1,
            current_basic_block_start_pos_: 0,
            basic_block_ranges_: ZoneVector::<WasmCodeRange>::new(zone),
        }
    }

    #[inline]
    pub unsafe fn GetCodeRanges(this: *const Self) -> base_Vector_d161b<WasmCodeRange> {
        base_Vector_d161b::<WasmCodeRange>::new_T_usize(
            ZoneVector::<WasmCodeRange>::begin_const(&raw const (*this).basic_block_ranges_),
            ZoneVector::<WasmCodeRange>::size(&raw const (*this).basic_block_ranges_),
        )
    }
}
