// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/frame-elider.cc, src/compiler/backend/frame-elider.h

use crate::lib::iterator::ne;
use crate::src::compiler::backend::instruction::{
    ImmediateOperand, Instruction, InstructionBlock, InstructionSequence, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::copies::base::iterator::reversed_instruction_blocks;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone_containers::InstructionBlocks;
use rt::{Place as _, Ptr, Text as _};

/// Determine which instruction blocks need a frame and where frames must be
/// constructed/deconstructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameElider {
    pub code: Ptr<InstructionSequence>,
    pub has_dummy_end_block: bool,
    pub is_wasm_to_js: bool,
}

impl FrameElider {
    pub unsafe fn construct(&self, code: Ptr<InstructionSequence>, has_dummy_end_block: bool, is_wasm_to_js: bool) {
        self.m().code = code;
        self.m().has_dummy_end_block = has_dummy_end_block;
        self.m().is_wasm_to_js = is_wasm_to_js;
    }

    pub unsafe fn run(&self) {
        if V8_FLAGS.turbo_elide_frames.to_value() {
            self.mark_blocks();
            self.propagate_marks();
        }
        self.mark_de_construction();
    }

    pub unsafe fn mark_blocks(&self) {
        let range = self.instruction_blocks();
        for block in rt::values(range.begin(), range.end()) {
            if block.needs_frame() {
                continue;
            }
            let mut i = block.code_start();
            while i < block.code_end() {
                let instr = self.instruction_at(i);
                if instr.is_call()
                    || instr.is_deoptimize_call()
                    || matches!(instr.arch_opcode(), ArchOpcode::ArchStackPointerGreaterThan)
                    || matches!(instr.arch_opcode(), ArchOpcode::ArchFramePointer)
                {
                    block.mark_needs_frame();
                    break;
                }
                if matches!(instr.arch_opcode(), ArchOpcode::ArchStackSlot)
                    && ((instr.input_at(0).is_immediate()
                        && self.code.get_immediate(ImmediateOperand::cast(instr.input_at(0))).to_int32() > 0)
                        || self.is_wasm_to_js)
                {
                    // We shouldn't allow accesses to the stack below the current stack
                    // pointer (indicated by positive slot indices).
                    // This is in particular because signal handlers (which could, of
                    // course, be triggered at any point in time) will overwrite this
                    // memory.
                    // Additionally wasm-to-JS code always requires a frame to address
                    // stack slots, because the stack pointer may switch to the central
                    // stack at the beginning of the code.
                    block.mark_needs_frame();
                    break;
                }
                i += 1;
            }
        }
    }

    pub unsafe fn propagate_marks(&self) { while self.propagate_in_order() || self.propagate_reversed() {} }

    pub unsafe fn mark_de_construction(&self) {
        let range = self.instruction_blocks();
        for block in rt::values(range.begin(), range.end()) {
            if block.needs_frame() {
                // Special case: The start block needs a frame.
                if block.predecessors_mut().empty() {
                    block.mark_must_construct_frame();
                    if block.successor_count() == 0 {
                        // We only have a single block, so the block also needs to be marked
                        // to deconstruct the frame.
                        let last = self.instruction_at(block.last_instruction_index());
                        // The only cases when we need to deconstruct are ret and jump.
                        if last.is_ret() || last.is_jump() {
                            block.mark_must_deconstruct_frame();
                        }
                    }
                }
                // Find "frame -> no frame" transitions, inserting frame
                // deconstructions.
                let range_2 = block.successors_mut();
                for succ in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                    if !self.instruction_block_at(*succ).needs_frame() {
                        rt::dcheck!(1 == block.successor_count());
                        let last = self.instruction_at(block.last_instruction_index());
                        if last.is_tail_call() || last.is_deoptimize_call() {
                            // We need to keep the frame if we exit the block through any
                            // of these.
                            continue;
                        }
                        // The only cases when we need to deconstruct are ret and jump.
                        rt::dcheck!(last.is_ret() || last.is_jump());
                        block.mark_must_deconstruct_frame();
                    }
                }
                if block.successor_count() == 0 {
                    let last = self.instruction_at(block.last_instruction_index());
                    // The only cases when we need to deconstruct are ret and jump.
                    if last.is_ret() || last.is_jump() {
                        block.mark_must_deconstruct_frame();
                    }
                }
            } else {
                // Find "no frame -> frame" transitions, inserting frame constructions.
                let range_2 = block.successors_mut();
                for succ in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                    if self.instruction_block_at(*succ).needs_frame() {
                        rt::dcheck!(1 != block.successor_count());
                        self.instruction_block_at(*succ).mark_must_construct_frame();
                    }
                }
            }
        }
    }

    pub unsafe fn propagate_in_order(&self) -> bool {
        let mut changed = false;
        let range = self.instruction_blocks();
        for block in rt::values(range.begin(), range.end()) {
            changed |= self.propagate_into_block(block);
        }
        changed
    }

    pub unsafe fn propagate_reversed(&self) -> bool {
        let mut changed = false;
        let range = reversed_instruction_blocks(self.instruction_blocks());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let block = *begin.deref();
            changed |= self.propagate_into_block(block);
            begin.inc();
        }
        changed
    }

    pub unsafe fn propagate_into_block(&self, block: Ptr<InstructionBlock>) -> bool {
        // Already marked, nothing to do...
        if block.needs_frame() {
            return false;
        }
        // Turbofan does have an empty dummy end block, which we need to ignore here.
        // However, Turboshaft does not have such a block.
        if self.has_dummy_end_block {
            // Never mark the dummy end node, otherwise we might incorrectly decide to
            // put frame deconstruction code there later,
            if block.successors_mut().empty() {
                return false;
            }
        }
        // Propagate towards the end ("downwards") if there is a predecessor needing
        // a frame, but don't "bleed" from deferred code to non-deferred code.
        let range = block.predecessors_mut();
        for pred in rt::each(range.begin_mut(), range.end_mut()) {
            if self.instruction_block_at(*pred).needs_frame()
                && (!self.instruction_block_at(*pred).is_deferred() || block.is_deferred())
            {
                block.mark_needs_frame();
                return true;
            }
        }
        // Propagate towards start ("upwards")
        let mut need_frame_successors = false;
        if block.successor_count() == 1 {
            // For single successors, propagate the needs_frame information.
            need_frame_successors = self.instruction_block_at(*block.successors_mut().index_mut(0)).needs_frame();
        } else {
            // For multiple successors, each successor must only have a single
            // predecessor (because the graph is in edge-split form), so each successor
            // can independently create/dismantle a frame if needed. Given this
            // independent control, only propagate needs_frame if all non-deferred
            // blocks need a frame.
            let range_2 = block.successors_mut();
            for succ in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                let successor_block = self.instruction_block_at(*succ);
                rt::dcheck!(1 == successor_block.predecessor_count());
                if !successor_block.is_deferred() {
                    if successor_block.needs_frame() {
                        need_frame_successors = true;
                    } else {
                        return false;
                    }
                }
            }
        }
        if need_frame_successors {
            block.mark_needs_frame();
            true
        } else {
            false
        }
    }

    pub unsafe fn instruction_blocks(&self) -> Ptr<InstructionBlocks> { self.code.instruction_blocks() }

    pub unsafe fn instruction_block_at(&self, rpo_number: RpoNumber) -> Ptr<InstructionBlock> {
        self.code.instruction_block_at_mut(rpo_number)
    }

    pub unsafe fn instruction_at(&self, index: i32) -> Ptr<Instruction> { self.code.instruction_at(index) }
}
