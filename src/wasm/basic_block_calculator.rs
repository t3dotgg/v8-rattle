// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/basic-block-calculator.cc, src/wasm/basic-block-calculator.h

use crate::src::base::vector::Vector;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder::{BodyLocalDecls, BytecodeIterator, opcode_length};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BR, EXPR_BR_IF, EXPR_BR_ON_CAST, EXPR_BR_ON_CAST_DESC_EQ, EXPR_BR_ON_CAST_DESC_EQ_FAIL, EXPR_BR_ON_CAST_FAIL,
    EXPR_BR_ON_NON_NULL, EXPR_BR_ON_NULL, EXPR_BR_TABLE, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CALL_REF,
    EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DELEGATE, EXPR_ELSE, EXPR_END, EXPR_IF, EXPR_LOOP, EXPR_RETHROW, EXPR_RETURN,
    EXPR_RETURN_CALL, EXPR_RETURN_CALL_INDIRECT, EXPR_RETURN_CALL_REF, EXPR_THROW, EXPR_THROW_REF, EXPR_UNREACHABLE,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCalculator {
    pub zone: Ptr<Zone>,
    pub start: Ptr<u8>,
    pub end: Ptr<u8>,
    pub current_basic_block: i32,
    pub current_basic_block_start_pos: u32,
    pub basic_block_ranges: ZoneVector<WasmCodeRange>,
}

impl BasicBlockCalculator {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, func_code: Vector<u8>) -> Self {
        Self {
            zone,
            start: func_code.begin(),
            end: func_code.end(),
            current_basic_block: -1,
            current_basic_block_start_pos: 0,
            basic_block_ranges: ZoneVector::new(zone),
        }
    }

    #[inline]
    pub unsafe fn get_code_ranges(&self) -> Vector<WasmCodeRange> {
        Vector::with_data(self.basic_block_ranges.begin(), self.basic_block_ranges.size())
    }

    pub unsafe fn start_new_block(&self, decoder: Ptr<Decoder>) {
        self.m().current_basic_block = self.current_basic_block.wrapping_add(1);
        self.m().current_basic_block_start_pos = decoder.position();
    }

    pub unsafe fn end_current_block(&self, decoder: Ptr<Decoder>) {
        rt::dcheck!(self.current_basic_block >= 0);
        rt::dcheck!(decoder.position() >= self.current_basic_block_start_pos);
        let final_instruction_length = opcode_length(decoder.pc(), decoder.end()) as i32;
        self.basic_block_ranges.emplace_back_wasm_code_range(
            self.current_basic_block_start_pos.p(),
            Ptr::to(&mut decoder.position().wrapping_add(final_instruction_length as u32).wrapping_sub(1)),
        );
    }

    pub unsafe fn compute_basic_blocks(&self) {
        // DCHECK(basic_block_ranges.empty());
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
        rt::object!(iterator = BytecodeIterator::construct_with_decls(self.start, self.end, locals.p(), self.zone));
        rt::dcheck!(0 < locals.encoded_size);
        // Start function.
        self.m().current_basic_block = 0;
        self.m().current_basic_block_start_pos = 0;
        let mut at_block_end = false;
        while iterator.has_next() {
            let opcode = iterator.current();
            if at_block_end {
                self.start_new_block(iterator.cast());
                at_block_end = false;
            }
            match opcode {
                EXPR_LOOP => {
                    rt::dcheck!(self.current_basic_block >= 0);
                    if iterator.position() > self.current_basic_block_start_pos {
                        self.basic_block_ranges.emplace_back_wasm_code_range(
                            self.current_basic_block_start_pos.p(),
                            Ptr::to(&mut iterator.position().wrapping_sub(1)),
                        );
                        self.start_new_block(iterator.cast());
                    }
                }
                EXPR_END
                | EXPR_IF
                | EXPR_ELSE
                | EXPR_UNREACHABLE
                | EXPR_BR
                | EXPR_BR_TABLE
                | EXPR_RETURN
                | EXPR_DELEGATE
                | EXPR_RETHROW
                | EXPR_THROW
                | EXPR_THROW_REF
                | EXPR_CATCH
                | EXPR_CATCH_ALL
                | EXPR_BR_IF
                | EXPR_BR_ON_NULL
                | EXPR_BR_ON_NON_NULL
                | EXPR_BR_ON_CAST
                | EXPR_BR_ON_CAST_FAIL
                | EXPR_BR_ON_CAST_DESC_EQ
                | EXPR_BR_ON_CAST_DESC_EQ_FAIL
                | EXPR_RETURN_CALL
                | EXPR_RETURN_CALL_INDIRECT
                | EXPR_RETURN_CALL_REF
                | EXPR_CALL_FUNCTION
                | EXPR_CALL_INDIRECT
                | EXPR_CALL_REF => {
                    self.end_current_block(iterator.cast());
                    at_block_end = true;
                }
                _ => {}
            }
            iterator.next();
        }
        if !at_block_end {
            self.basic_block_ranges.emplace_back_wasm_code_range(
                self.current_basic_block_start_pos.p(),
                Ptr::to(&mut iterator.position().wrapping_sub(1)),
            );
        }
    }
}
