// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/osr.cc, src/compiler/osr.h

use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::frame::Frame;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::objects::bytecode_array::BytecodeArray;

/// Encapsulates logic relating to OSR compilations as well has handles some
/// details of the frame layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsrHelper {
    pub parameter_count: usize,
    pub stack_slot_count: usize,
}

impl OsrHelper {
    /// Returns the number of unoptimized frame slots for this OSR.
    #[inline]
    pub unsafe fn unoptimized_frame_slots(this: *mut Self) -> usize { (*this).stack_slot_count }

    /// Returns the environment index of the first stack slot.
    #[inline]
    pub unsafe fn first_stack_slot_index(parameter_count: i32) -> i32 {
        // TurboFan environments do not contain the context.
        // receiver + params
        1i32.wrapping_add(parameter_count)
    }

    pub unsafe fn construct(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        (*this).parameter_count =
            BytecodeArray::parameter_count(OptimizedCompilationInfo::bytecode_array(info).arrow().arrow()) as usize;
        (*this).stack_slot_count = UnoptimizedFrameConstants::register_stack_slot_count(BytecodeArray::register_count(
            OptimizedCompilationInfo::bytecode_array(info).arrow().arrow(),
        ))
        .wrapping_add(UnoptimizedFrameConstants::EXTRA_SLOT_COUNT) as usize;
    }

    pub unsafe fn setup_frame(this: *mut Self, frame: *mut Frame) {
        // The optimized frame will subsume the unoptimized frame. Do so by reserving
        // the first spill slots.
        Frame::reserve_spill_slots(frame, Self::unoptimized_frame_slots(this));
    }
}
