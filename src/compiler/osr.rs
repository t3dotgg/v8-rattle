// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/osr.cc, src/compiler/osr.h

use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::frame::Frame;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::objects::bytecode_array::BytecodeArray;

impl OsrHelper {
    pub unsafe fn ctor(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        (*this).parameter_count_ = BytecodeArray::parameter_count(
            OptimizedCompilationInfo::bytecode_array(info).internal_op_arrow_const_e867b().op_arrow(),
        ) as usize;
        (*this).stack_slot_count_ = UnoptimizedFrameConstants::RegisterStackSlotCount(BytecodeArray::register_count(
            OptimizedCompilationInfo::bytecode_array(info).internal_op_arrow_const_e867b().op_arrow(),
        ))
        .wrapping_add(UnoptimizedFrameConstants::kExtraSlotCount) as usize;
    }

    pub unsafe fn SetupFrame(this: *mut Self, frame: *mut Frame) {
        // The optimized frame will subsume the unoptimized frame. Do so by reserving
        // the first spill slots.
        Frame::ReserveSpillSlots(frame, Self::UnoptimizedFrameSlots(this));
    }
}

/// Encapsulates logic relating to OSR compilations as well has handles some
/// details of the frame layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsrHelper {
    pub parameter_count_: usize,
    pub stack_slot_count_: usize,
}

impl OsrHelper {
    /// Returns the number of unoptimized frame slots for this OSR.
    #[inline]
    pub unsafe fn UnoptimizedFrameSlots(this: *mut Self) -> usize { (*this).stack_slot_count_ }

    /// Returns the environment index of the first stack slot.
    #[inline]
    pub unsafe fn FirstStackSlotIndex(parameter_count: i32) -> i32 {
        // TurboFan environments do not contain the context.
        // receiver + params
        1i32.wrapping_add(parameter_count)
    }
}
