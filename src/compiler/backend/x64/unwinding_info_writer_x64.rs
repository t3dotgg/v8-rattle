// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/unwinding-info-writer-x64.cc, src/compiler/backend/x64/unwinding-info-writer-x64.h

use std::ptr;
use crate::src::codegen::x64::register_x64::{RBP, RSP, Register};
use crate::src::common::globals::INT64_SIZE;
use crate::src::compiler::backend::instruction::InstructionBlock;
use crate::src::diagnostics::eh_frame::EhFrameWriter;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwindingInfoWriter {
    pub zone: *mut Zone,
    pub eh_frame_writer: EhFrameWriter,
    pub tracking_fp: bool,
    pub block_will_exit: bool,
    pub block_initial_states: ZoneVector<*const BlockInitialState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInitialState {
    pub register: Register,
    pub offset: i32,
    pub tracking_fp: bool,
}

impl BlockInitialState {
    #[inline]
    pub unsafe fn new(reg: Register, offset: i32, tracking_fp: bool) -> Self {
        Self { register: reg, offset, tracking_fp }
    }
}

impl UnwindingInfoWriter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        EhFrameWriter::construct(&raw mut (*this).eh_frame_writer, zone);
        (*this).tracking_fp = false;
        (*this).block_will_exit = false;
        (*this).block_initial_states = ZoneVector::new(zone);
        if Self::enabled(this) {
            EhFrameWriter::initialize(&raw mut (*this).eh_frame_writer);
        }
    }

    #[inline]
    pub unsafe fn maybe_increase_base_offset_at(this: *mut Self, pc_offset: i32, base_delta: i32) {
        if Self::enabled(this) && !(*this).tracking_fp {
            EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_offset);
            EhFrameWriter::increase_base_address_offset(&raw mut (*this).eh_frame_writer, base_delta);
        }
    }

    #[inline]
    pub unsafe fn set_number_of_instruction_blocks(this: *mut Self, number: i32) {
        if Self::enabled(this) {
            ZoneVector::<*const BlockInitialState>::resize_usize(
                &raw mut (*this).block_initial_states,
                number as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn mark_block_will_exit(this: *mut Self) { (*this).block_will_exit = true; }

    #[inline]
    pub unsafe fn finish(this: *mut Self, code_size: i32) {
        if Self::enabled(this) {
            EhFrameWriter::finish(&raw mut (*this).eh_frame_writer, code_size);
        }
    }

    #[inline]
    pub unsafe fn eh_frame_writer(this: *mut Self) -> *mut EhFrameWriter {
        if Self::enabled(this) { &raw mut (*this).eh_frame_writer } else { ptr::null_mut() }
    }

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { V8_FLAGS.perf_prof_unwinding_info.to_value() }

    pub unsafe fn begin_instruction_block(this: *mut Self, pc_offset: i32, block: *const InstructionBlock) {
        if !Self::enabled(this) {
            return;
        }
        (*this).block_will_exit = false;
        // DCHECK_LT(block->rpo_number().to_int(), static_cast<int>(block_initial_states.size()));
        let initial_state = *ZoneVector::index_mut(
            &raw mut (*this).block_initial_states,
            InstructionBlock::rpo_number(block).to_int() as usize,
        );
        if initial_state.is_null() {
            return;
        }
        if (*initial_state).register.base.ne(EhFrameWriter::base_register(&raw const (*this).eh_frame_writer).base)
            && (*initial_state).offset != EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer)
        {
            EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_offset);
            EhFrameWriter::set_base_address_register_and_offset(
                &raw mut (*this).eh_frame_writer,
                (*initial_state).register,
                (*initial_state).offset,
            );
        } else if (*initial_state)
            .register
            .base
            .ne(EhFrameWriter::base_register(&raw const (*this).eh_frame_writer).base)
        {
            EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_offset);
            EhFrameWriter::set_base_address_register(&raw mut (*this).eh_frame_writer, (*initial_state).register);
        } else if (*initial_state).offset != EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer) {
            EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_offset);
            EhFrameWriter::set_base_address_offset(&raw mut (*this).eh_frame_writer, (*initial_state).offset);
        }
        (*this).tracking_fp = (*initial_state).tracking_fp;
    }

    pub unsafe fn end_instruction_block(this: *mut Self, block: *const InstructionBlock) {
        if !Self::enabled(this) || (*this).block_will_exit {
            return;
        }
        let range = InstructionBlock::successors(block);
        for successor in rt::each(ZoneVector::begin(range), ZoneVector::end(range)) {
            let successor_index = (*successor).to_int();
            // DCHECK_LT(successor_index, static_cast<int>(block_initial_states.size()));
            let existing_state =
                *ZoneVector::index_mut(&raw mut (*this).block_initial_states, successor_index as usize);
            // If we already had an entry for this BB, check that the values are the
            // same we are trying to insert.
            // DCHECK(existing_state->register == eh_frame_writer.base_register());
            // DCHECK_EQ(existing_state->offset, eh_frame_writer.base_offset());
            // DCHECK_EQ(existing_state->tracking_fp, tracking_fp);
            if existing_state.is_null() {
                *ZoneVector::index_mut(&raw mut (*this).block_initial_states, successor_index as usize) = Zone::make(
                    (*this).zone,
                    BlockInitialState::new(
                        EhFrameWriter::base_register(&raw const (*this).eh_frame_writer),
                        EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer),
                        (*this).tracking_fp,
                    ),
                );
            }
        }
    }

    pub unsafe fn mark_frame_constructed(this: *mut Self, pc_base: i32) {
        if !Self::enabled(this) {
            return;
        }
        // push rbp
        EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_base.wrapping_add(1));
        EhFrameWriter::increase_base_address_offset(&raw mut (*this).eh_frame_writer, INT64_SIZE);
        // <base address> points at the bottom of the current frame on x64 and
        // <base register> is rsp, which points to the top of the frame by definition.
        // Thus, the distance between <base address> and the top is -<base offset>.
        let top_of_stack = EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer).wrapping_neg();
        EhFrameWriter::record_register_saved_to_stack(&raw mut (*this).eh_frame_writer, RBP, top_of_stack);
        // mov rbp, rsp
        EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_base.wrapping_add(4));
        EhFrameWriter::set_base_address_register(&raw mut (*this).eh_frame_writer, RBP);
        (*this).tracking_fp = true;
    }

    pub unsafe fn mark_frame_deconstructed(this: *mut Self, pc_base: i32) {
        if !Self::enabled(this) {
            return;
        }
        // mov rsp, rbp
        EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_base.wrapping_add(3));
        EhFrameWriter::set_base_address_register(&raw mut (*this).eh_frame_writer, RSP);
        // pop rbp
        EhFrameWriter::advance_location(&raw mut (*this).eh_frame_writer, pc_base.wrapping_add(4));
        EhFrameWriter::increase_base_address_offset(&raw mut (*this).eh_frame_writer, -INT64_SIZE);
        (*this).tracking_fp = false;
    }
}
