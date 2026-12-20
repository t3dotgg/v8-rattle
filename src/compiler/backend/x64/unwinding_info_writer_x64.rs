// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/unwinding-info-writer-x64.cc, src/compiler/backend/x64/unwinding-info-writer-x64.h

use crate::src::codegen::x64::register_x64::{Register, rbp, rsp};
use crate::src::common::globals::kInt64Size;
use crate::src::compiler::backend::instruction::{InstructionBlock, RpoNumber};
use crate::src::diagnostics::eh_frame::EhFrameWriter;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl UnwindingInfoWriter {
    pub unsafe fn BeginInstructionBlock(this: *mut Self, pc_offset: i32, block: *const InstructionBlock) {
        if !Self::enabled(this) {
            return;
        }
        (*this).block_will_exit_ = false;
        let initial_state = *ZoneVector::<*const UnwindingInfoWriter_BlockInitialState>::op_index(
            &raw mut (*this).block_initial_states_,
            InstructionBlock::rpo_number(block).ToInt() as usize,
        );
        if initial_state.is_null() {
            return;
        }
        if (*initial_state).register_.base.op_ne(EhFrameWriter::base_register(&raw const (*this).eh_frame_writer_).base)
            && (*initial_state).offset_ != EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer_)
        {
            EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_offset);
            EhFrameWriter::SetBaseAddressRegisterAndOffset(
                &raw mut (*this).eh_frame_writer_,
                (*initial_state).register_,
                (*initial_state).offset_,
            );
        } else if (*initial_state)
            .register_
            .base
            .op_ne(EhFrameWriter::base_register(&raw const (*this).eh_frame_writer_).base)
        {
            EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_offset);
            EhFrameWriter::SetBaseAddressRegister(&raw mut (*this).eh_frame_writer_, (*initial_state).register_);
        } else if (*initial_state).offset_ != EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer_) {
            EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_offset);
            EhFrameWriter::SetBaseAddressOffset(&raw mut (*this).eh_frame_writer_, (*initial_state).offset_);
        }
        (*this).tracking_fp_ = (*initial_state).tracking_fp_;
    }

    pub unsafe fn EndInstructionBlock(this: *mut Self, block: *const InstructionBlock) {
        if !Self::enabled(this) || (*this).block_will_exit_ {
            return;
        }
        let range_1 = InstructionBlock::successors_const(block);
        for successor in
            rt::each(ZoneVector::<RpoNumber>::begin_const(range_1), ZoneVector::<RpoNumber>::end_const(range_1))
        {
            let successor_index = (*successor).ToInt();
            let existing_state = *ZoneVector::<*const UnwindingInfoWriter_BlockInitialState>::op_index(
                &raw mut (*this).block_initial_states_,
                successor_index as usize,
            );
            // If we already had an entry for this BB, check that the values are the
            // same we are trying to insert.
            if existing_state.is_null() {
                *ZoneVector::<*const UnwindingInfoWriter_BlockInitialState>::op_index(
                    &raw mut (*this).block_initial_states_,
                    successor_index as usize,
                ) = Zone::internal_New_T_102_41a51::<UnwindingInfoWriter_BlockInitialState>(
                    (*this).zone_,
                    UnwindingInfoWriter_BlockInitialState::new(
                        EhFrameWriter::base_register(&raw const (*this).eh_frame_writer_),
                        EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer_),
                        (*this).tracking_fp_,
                    ),
                );
            }
        }
    }

    pub unsafe fn MarkFrameConstructed(this: *mut Self, pc_base: i32) {
        if !Self::enabled(this) {
            return;
        }
        // push rbp
        EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_base.wrapping_add(1));
        EhFrameWriter::IncreaseBaseAddressOffset(&raw mut (*this).eh_frame_writer_, kInt64Size);
        // <base address> points at the bottom of the current frame on x64 and
        // <base register> is rsp, which points to the top of the frame by definition.
        // Thus, the distance between <base address> and the top is -<base offset>.
        let top_of_stack = EhFrameWriter::base_offset(&raw const (*this).eh_frame_writer_).wrapping_neg();
        EhFrameWriter::RecordRegisterSavedToStack_Register(&raw mut (*this).eh_frame_writer_, rbp, top_of_stack);
        // mov rbp, rsp
        EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_base.wrapping_add(4));
        EhFrameWriter::SetBaseAddressRegister(&raw mut (*this).eh_frame_writer_, rbp);
        (*this).tracking_fp_ = true;
    }

    pub unsafe fn MarkFrameDeconstructed(this: *mut Self, pc_base: i32) {
        if !Self::enabled(this) {
            return;
        }
        // mov rsp, rbp
        EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_base.wrapping_add(3));
        EhFrameWriter::SetBaseAddressRegister(&raw mut (*this).eh_frame_writer_, rsp);
        // pop rbp
        EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_base.wrapping_add(4));
        EhFrameWriter::IncreaseBaseAddressOffset(&raw mut (*this).eh_frame_writer_, -kInt64Size);
        (*this).tracking_fp_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwindingInfoWriter {
    pub zone_: *mut Zone,
    pub eh_frame_writer_: EhFrameWriter,
    pub tracking_fp_: bool,
    pub block_will_exit_: bool,
    pub block_initial_states_: ZoneVector<*const UnwindingInfoWriter_BlockInitialState>,
}

impl UnwindingInfoWriter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        EhFrameWriter::ctor(&raw mut (*this).eh_frame_writer_, zone);
        (*this).tracking_fp_ = false;
        (*this).block_will_exit_ = false;
        (*this).block_initial_states_ = ZoneVector::<*const UnwindingInfoWriter_BlockInitialState>::new(zone);
        if Self::enabled(this) {
            EhFrameWriter::Initialize(&raw mut (*this).eh_frame_writer_);
        }
    }

    #[inline]
    pub unsafe fn MaybeIncreaseBaseOffsetAt(this: *mut Self, pc_offset: i32, base_delta: i32) {
        if Self::enabled(this) && !(*this).tracking_fp_ {
            EhFrameWriter::AdvanceLocation(&raw mut (*this).eh_frame_writer_, pc_offset);
            EhFrameWriter::IncreaseBaseAddressOffset(&raw mut (*this).eh_frame_writer_, base_delta);
        }
    }

    #[inline]
    pub unsafe fn SetNumberOfInstructionBlocks(this: *mut Self, number: i32) {
        if Self::enabled(this) {
            ZoneVector::<*const UnwindingInfoWriter_BlockInitialState>::internal_resize_usize_edcb1(
                &raw mut (*this).block_initial_states_,
                number as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn MarkBlockWillExit(this: *mut Self) { (*this).block_will_exit_ = true; }

    #[inline]
    pub unsafe fn Finish(this: *mut Self, code_size: i32) {
        if Self::enabled(this) {
            EhFrameWriter::Finish(&raw mut (*this).eh_frame_writer_, code_size);
        }
    }

    #[inline]
    pub unsafe fn eh_frame_writer(this: *mut Self) -> *mut EhFrameWriter {
        if Self::enabled(this) { &raw mut (*this).eh_frame_writer_ } else { std::ptr::null_mut::<EhFrameWriter>() }
    }

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { (*v8_flags.p()).perf_prof_unwinding_info.to_bool() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwindingInfoWriter_BlockInitialState {
    pub register_: Register,
    pub offset_: i32,
    pub tracking_fp_: bool,
}

impl UnwindingInfoWriter_BlockInitialState {
    #[inline]
    pub unsafe fn new(reg: Register, offset: i32, tracking_fp: bool) -> Self {
        Self { register_: reg, offset_: offset, tracking_fp_: tracking_fp }
    }
}
