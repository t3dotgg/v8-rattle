// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/unwinding-info-writer-x64.cc, src/compiler/backend/x64/unwinding-info-writer-x64.h

use crate::src::codegen::x64::register_x64::{RBP, RSP, Register};
use crate::src::common::globals::INT64_SIZE;
use crate::src::compiler::backend::instruction::InstructionBlock;
use crate::src::diagnostics::eh_frame::EhFrameWriter;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwindingInfoWriter {
    pub zone: Ptr<Zone>,
    pub eh_frame_writer: EhFrameWriter,
    pub tracking_fp: bool,
    pub block_will_exit: bool,
    pub block_initial_states: ZoneVector<Ptr<BlockInitialState>>,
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
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.eh_frame_writer.construct(zone);
        self.m().tracking_fp = false;
        self.m().block_will_exit = false;
        self.m().block_initial_states = ZoneVector::<Ptr<BlockInitialState>>::new(zone);
        if self.enabled() {
            self.eh_frame_writer.initialize();
        }
    }

    #[inline]
    pub unsafe fn maybe_increase_base_offset_at(&self, pc_offset: i32, base_delta: i32) {
        if self.enabled() && !self.tracking_fp {
            self.eh_frame_writer.advance_location(pc_offset);
            self.eh_frame_writer.increase_base_address_offset(base_delta);
        }
    }

    #[inline]
    pub unsafe fn set_number_of_instruction_blocks(&self, number: i32) {
        if self.enabled() {
            self.block_initial_states.resize_usize(number as usize);
        }
    }

    #[inline]
    pub unsafe fn mark_block_will_exit(&self) { self.m().block_will_exit = true; }

    #[inline]
    pub unsafe fn finish(&self, code_size: i32) {
        if self.enabled() {
            self.eh_frame_writer.finish(code_size);
        }
    }

    #[inline]
    pub unsafe fn eh_frame_writer(&self) -> Ptr<EhFrameWriter> {
        if self.enabled() { self.eh_frame_writer.p() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn enabled(&self) -> bool { V8_FLAGS.perf_prof_unwinding_info.to_value() }

    pub unsafe fn begin_instruction_block(&self, pc_offset: i32, block: Ptr<InstructionBlock>) {
        if !self.enabled() {
            return;
        }
        self.m().block_will_exit = false;
        // DCHECK_LT(block->rpo_number().to_int(), static_cast<int>(block_initial_states.size()));
        let initial_state = *self.block_initial_states.index_mut(block.rpo_number().to_int() as usize);
        if initial_state.is_null() {
            return;
        }
        if initial_state.register.ne(self.eh_frame_writer.base_register().base)
            && initial_state.offset != self.eh_frame_writer.base_offset()
        {
            self.eh_frame_writer.advance_location(pc_offset);
            self.eh_frame_writer.set_base_address_register_and_offset(initial_state.register, initial_state.offset);
        } else if initial_state.register.ne(self.eh_frame_writer.base_register().base) {
            self.eh_frame_writer.advance_location(pc_offset);
            self.eh_frame_writer.set_base_address_register(initial_state.register);
        } else if initial_state.offset != self.eh_frame_writer.base_offset() {
            self.eh_frame_writer.advance_location(pc_offset);
            self.eh_frame_writer.set_base_address_offset(initial_state.offset);
        }
        self.m().tracking_fp = initial_state.tracking_fp;
    }

    pub unsafe fn end_instruction_block(&self, block: Ptr<InstructionBlock>) {
        if !self.enabled() || self.block_will_exit {
            return;
        }
        let range = block.successors();
        for successor in rt::each(range.begin(), range.end()) {
            let successor_index = successor.to_int();
            // DCHECK_LT(successor_index, static_cast<int>(block_initial_states.size()));
            let existing_state = *self.block_initial_states.index_mut(successor_index as usize);
            // If we already had an entry for this BB, check that the values are the
            // same we are trying to insert.
            // DCHECK(existing_state->register == eh_frame_writer.base_register());
            // DCHECK_EQ(existing_state->offset, eh_frame_writer.base_offset());
            // DCHECK_EQ(existing_state->tracking_fp, tracking_fp);
            if existing_state.is_null() {
                *self.block_initial_states.index_mut(successor_index as usize).m() =
                    self.zone.make(BlockInitialState::new(
                        self.eh_frame_writer.base_register(),
                        self.eh_frame_writer.base_offset(),
                        self.tracking_fp,
                    ));
            }
        }
    }

    pub unsafe fn mark_frame_constructed(&self, pc_base: i32) {
        if !self.enabled() {
            return;
        }
        // push rbp
        self.eh_frame_writer.advance_location(pc_base.wrapping_add(1));
        self.eh_frame_writer.increase_base_address_offset(INT64_SIZE);
        // <base address> points at the bottom of the current frame on x64 and
        // <base register> is rsp, which points to the top of the frame by definition.
        // Thus, the distance between <base address> and the top is -<base offset>.
        let top_of_stack = self.eh_frame_writer.base_offset().wrapping_neg();
        self.eh_frame_writer.record_register_saved_to_stack(RBP, top_of_stack);
        // mov rbp, rsp
        self.eh_frame_writer.advance_location(pc_base.wrapping_add(4));
        self.eh_frame_writer.set_base_address_register(RBP);
        self.m().tracking_fp = true;
    }

    pub unsafe fn mark_frame_deconstructed(&self, pc_base: i32) {
        if !self.enabled() {
            return;
        }
        // mov rsp, rbp
        self.eh_frame_writer.advance_location(pc_base.wrapping_add(3));
        self.eh_frame_writer.set_base_address_register(RSP);
        // pop rbp
        self.eh_frame_writer.advance_location(pc_base.wrapping_add(4));
        self.eh_frame_writer.increase_base_address_offset(-INT64_SIZE);
        self.m().tracking_fp = false;
    }
}
