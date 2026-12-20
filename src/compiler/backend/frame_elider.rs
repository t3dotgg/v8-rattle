// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/frame-elider.cc, src/compiler/backend/frame-elider.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_31f13, reverse_iterator};
use crate::src::compiler::backend::instruction::{
    ImmediateOperand, Instruction, InstructionBlock, InstructionSequence, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{kArchFramePointer, kArchStackPointerGreaterThan, kArchStackSlot};
use crate::src::copies::base::iterator::Reversed_302a;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone_containers::ZoneVector;

impl FrameElider {
    pub unsafe fn ctor(
        this: *mut Self,
        code: *mut InstructionSequence,
        has_dummy_end_block: bool,
        is_wasm_to_js: bool,
    ) {
        (*this).code_ = code;
        (*this).has_dummy_end_block_ = has_dummy_end_block;
        (*this).is_wasm_to_js_ = is_wasm_to_js;
    }

    pub unsafe fn Run(this: *mut Self) {
        if (*v8_flags.p()).turbo_elide_frames.to_bool() {
            Self::MarkBlocks(this);
            Self::PropagateMarks(this);
        }
        Self::MarkDeConstruction(this);
    }

    pub unsafe fn MarkBlocks(this: *mut Self) {
        let range_1 = Self::instruction_blocks(this);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            if InstructionBlock::needs_frame(block) {
                continue;
            }
            let mut i = InstructionBlock::code_start(block);
            while i < InstructionBlock::code_end(block) {
                let instr = Self::InstructionAt(this, i) as *const Instruction;
                if Instruction::IsCall(instr)
                    || Instruction::IsDeoptimizeCall(instr)
                    || Instruction::arch_opcode(instr) == kArchStackPointerGreaterThan
                    || Instruction::arch_opcode(instr) == kArchFramePointer
                {
                    InstructionBlock::mark_needs_frame(block);
                    break;
                }
                if Instruction::arch_opcode(instr) == kArchStackSlot
                    && (((*Instruction::InputAt_const(instr, 0)).IsImmediate()
                        && InstructionSequence::GetImmediate(
                            (*this).code_,
                            ImmediateOperand::compiler_cast_InstructionOperand_ptr_888c7(Instruction::InputAt_const(
                                instr, 0,
                            )),
                        )
                        .ToInt32()
                            > 0)
                        || (*this).is_wasm_to_js_)
                {
                    // We shouldn't allow accesses to the stack below the current stack
                    // pointer (indicated by positive slot indices).
                    // This is in particular because signal handlers (which could, of
                    // course, be triggered at any point in time) will overwrite this
                    // memory.
                    // Additionally wasm-to-JS code always requires a frame to address
                    // stack slots, because the stack pointer may switch to the central
                    // stack at the beginning of the code.
                    InstructionBlock::mark_needs_frame(block);
                    break;
                }
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn PropagateMarks(this: *mut Self) {
        while Self::PropagateInOrder(this) || Self::PropagateReversed(this) {}
    }

    pub unsafe fn MarkDeConstruction(this: *mut Self) {
        let range_1 = Self::instruction_blocks(this);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            if InstructionBlock::needs_frame(block) {
                // Special case: The start block needs a frame.
                if ZoneVector::<RpoNumber>::empty(InstructionBlock::predecessors(block)) {
                    InstructionBlock::mark_must_construct_frame(block);
                    if InstructionBlock::SuccessorCount(block) == 0 {
                        // We only have a single block, so the block also needs to be marked
                        // to deconstruct the frame.
                        let last = Self::InstructionAt(this, InstructionBlock::last_instruction_index(block))
                            as *const Instruction;
                        // The only cases when we need to deconstruct are ret and jump.
                        if Instruction::IsRet(last) || Instruction::IsJump(last) {
                            InstructionBlock::mark_must_deconstruct_frame(block);
                        }
                    }
                }
                // Find "frame -> no frame" transitions, inserting frame
                // deconstructions.
                let range_2 = InstructionBlock::successors(block);
                for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                    if !InstructionBlock::needs_frame(Self::InstructionBlockAt(this, *succ)) {
                        let last = Self::InstructionAt(this, InstructionBlock::last_instruction_index(block))
                            as *const Instruction;
                        if Instruction::IsTailCall(last) || Instruction::IsDeoptimizeCall(last) {
                            // We need to keep the frame if we exit the block through any
                            // of these.
                            continue;
                        }
                        // The only cases when we need to deconstruct are ret and jump.
                        InstructionBlock::mark_must_deconstruct_frame(block);
                    }
                }
                if InstructionBlock::SuccessorCount(block) == 0 {
                    let last = Self::InstructionAt(this, InstructionBlock::last_instruction_index(block))
                        as *const Instruction;
                    // The only cases when we need to deconstruct are ret and jump.
                    if Instruction::IsRet(last) || Instruction::IsJump(last) {
                        InstructionBlock::mark_must_deconstruct_frame(block);
                    }
                }
            } else {
                // Find "no frame -> frame" transitions, inserting frame constructions.
                let range_3 = InstructionBlock::successors(block);
                for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_3), ZoneVector::<RpoNumber>::end(range_3)) {
                    if InstructionBlock::needs_frame(Self::InstructionBlockAt(this, *succ)) {
                        InstructionBlock::mark_must_construct_frame(Self::InstructionBlockAt(this, *succ));
                    }
                }
            }
        }
    }

    pub unsafe fn PropagateInOrder(this: *mut Self) -> bool {
        let mut changed = false;
        let range_1 = Self::instruction_blocks(this);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            changed |= Self::PropagateIntoBlock(this, block);
        }
        changed
    }

    pub unsafe fn PropagateReversed(this: *mut Self) -> bool {
        let mut changed = false;
        let range_1 = Reversed_302a(Self::instruction_blocks(this));
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_31f13::<*mut InstructionBlock>(begin_1, end_1) {
            let block = *begin_1.__Cr_op_deref_const_6831b();
            changed |= Self::PropagateIntoBlock(this, block);
            reverse_iterator::<*const *mut InstructionBlock>::__Cr_op_inc_f7f1b(&raw mut begin_1);
        }
        changed
    }

    pub unsafe fn PropagateIntoBlock(this: *mut Self, block: *mut InstructionBlock) -> bool {
        // Already marked, nothing to do...
        if InstructionBlock::needs_frame(block) {
            return false;
        }
        // Turbofan does have an empty dummy end block, which we need to ignore here.
        // However, Turboshaft does not have such a block.
        if (*this).has_dummy_end_block_ {
            // Never mark the dummy end node, otherwise we might incorrectly decide to
            // put frame deconstruction code there later,
            if ZoneVector::<RpoNumber>::empty(InstructionBlock::successors(block)) {
                return false;
            }
        }
        // Propagate towards the end ("downwards") if there is a predecessor needing
        // a frame, but don't "bleed" from deferred code to non-deferred code.
        let range_1 = InstructionBlock::predecessors(block);
        for pred in rt::each(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1)) {
            if InstructionBlock::needs_frame(Self::InstructionBlockAt(this, *pred))
                && (!InstructionBlock::IsDeferred(Self::InstructionBlockAt(this, *pred))
                    || InstructionBlock::IsDeferred(block))
            {
                InstructionBlock::mark_needs_frame(block);
                return true;
            }
        }
        // Propagate towards start ("upwards")
        let mut need_frame_successors = false;
        if InstructionBlock::SuccessorCount(block) == 1 {
            // For single successors, propagate the needs_frame information.
            need_frame_successors = InstructionBlock::needs_frame(Self::InstructionBlockAt(
                this,
                *ZoneVector::<RpoNumber>::op_index(InstructionBlock::successors(block), 0),
            ));
        } else {
            // For multiple successors, each successor must only have a single
            // predecessor (because the graph is in edge-split form), so each successor
            // can independently create/dismantle a frame if needed. Given this
            // independent control, only propagate needs_frame if all non-deferred
            // blocks need a frame.
            let range_2 = InstructionBlock::successors(block);
            for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                let successor_block = Self::InstructionBlockAt(this, *succ);
                if !InstructionBlock::IsDeferred(successor_block) {
                    if InstructionBlock::needs_frame(successor_block) {
                        need_frame_successors = true;
                    } else {
                        return false;
                    }
                }
            }
        }
        if need_frame_successors {
            InstructionBlock::mark_needs_frame(block);
            true
        } else {
            false
        }
    }

    pub unsafe fn instruction_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> {
        InstructionSequence::instruction_blocks((*this).code_)
    }

    pub unsafe fn InstructionBlockAt(this: *const Self, rpo_number: RpoNumber) -> *mut InstructionBlock {
        InstructionSequence::InstructionBlockAt((*this).code_, rpo_number)
    }

    pub unsafe fn InstructionAt(this: *const Self, index: i32) -> *mut Instruction {
        InstructionSequence::InstructionAt((*this).code_, index)
    }
}

/// Determine which instruction blocks need a frame and where frames must be
/// constructed/deconstructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameElider {
    pub code_: *mut InstructionSequence,
    pub has_dummy_end_block_: bool,
    pub is_wasm_to_js_: bool,
}
