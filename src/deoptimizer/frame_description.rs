// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/frame-description.h

use crate::src::base::memory::WriteUnalignedValue_i8_ptr;
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::codegen::register::AddArgumentPaddingSlots;
use crate::src::codegen::register_base::kNumRegisters;
use crate::src::common::globals::{kSimd128Size, kSystemPointerSize};
use crate::src::common::simd128::Simd128;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::boxed_float::{Float32, Float64};
use rt::offset_of;

// Classes in this file describe the physical stack frame state.
//
// RegisterValues: stores gp and fp register values. Can be filled in either by
// the DeoptimizationEntry builtin (which fills in the input state of the
// optimized frame); or by the FrameWriter (fills in the output state of the
// interpreted frame).
//
// - FrameDescription: contains RegisterValues and other things.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterValues {
    pub registers_: [isize; 16],
    pub simd128_registers_: [Simd128; 16],
}
// Generated code writes directly into the following array, make sure the
// element size matches what the machine instructions expect.
const _: () = assert!(size_of::<Simd128>() == kSimd128Size as usize, "size mismatch");

impl RegisterValues {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).simd128_registers_ as *mut Simd128,
            rt::len(&raw const (*this).simd128_registers_),
            |e_1| *e_1 = Simd128::new(),
        );
    }

    #[inline]
    pub unsafe fn GetRegister(this: *const Self, n: u32) -> isize {
        *(&raw const (*this).registers_ as *const isize).offset(n as isize)
    }

    #[inline]
    pub unsafe fn GetSimd128Register(this: *const Self, n: u32) -> Simd128 {
        *(&raw const (*this).simd128_registers_ as *const Simd128).offset(n as isize)
    }

    #[inline]
    pub unsafe fn SetRegister(this: *mut Self, n: u32, value: isize) {
        *(&raw mut (*this).registers_ as *mut isize).offset(n as isize) = value;
    }

    #[inline]
    pub unsafe fn SetSimd128Register(this: *mut Self, n: u32, value: Simd128) {
        *(&raw mut (*this).simd128_registers_ as *mut Simd128).offset(n as isize) = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameDescription {
    /// Frame_size_ must hold a uint32_t value.  It is only a uintptr_t to
    /// keep the variable-size array frame_content_ of type intptr_t at
    /// the end of the structure aligned.
    /// Number of bytes.
    pub frame_size_: usize,
    pub parameter_count_: i32,
    pub register_values_: RegisterValues,
    pub top_: isize,
    pub pc_: isize,
    pub fp_: isize,
    pub constant_pool_: isize,
    pub caller_pc_: isize,
    pub isolate_: *mut Isolate,
    /// Continuation is the PC where the execution continues after
    /// deoptimizing.
    pub continuation_: isize,
    /// This must be at the end of the object as the object is allocated larger
    /// than its definition indicates to extend this array.
    pub frame_content_: [isize; 1],
}

impl FrameDescription {
    #[inline]
    pub unsafe fn Create(frame_size: u32, parameter_count: i32, isolate: *mut Isolate) -> *mut Self {
        let p_1 = Self::op_new(size_of::<Self>(), frame_size) as *mut Self;
        Self::ctor(p_1, frame_size, parameter_count, isolate);
        p_1
    }

    #[inline]
    pub unsafe fn op_delete(description: *mut rt::c_void) { Free(description); }

    #[inline]
    pub unsafe fn GetFrameSize(this: *const Self) -> u32 { (*this).frame_size_ as u32 }

    #[inline]
    pub unsafe fn GetFrameSlot(this: *mut Self, offset: u32) -> isize { *Self::GetFrameSlotPointer(this, offset) }

    #[inline]
    pub unsafe fn GetLastArgumentSlotOffset(this: *mut Self, pad_arguments: bool) -> u32 {
        let mut parameter_slots = Self::parameter_count(this);
        if pad_arguments {
            parameter_slots = AddArgumentPaddingSlots(parameter_slots);
        }
        Self::GetFrameSize(this).wrapping_sub(parameter_slots.wrapping_mul(kSystemPointerSize) as u32)
    }

    #[inline]
    pub unsafe fn GetFramePointerAddress(this: *mut Self) -> usize {
        // We should not pad arguments in the bottom frame, since this
        // already contains a padding if necessary and it might contain
        // extra arguments (actual argument count > parameter count).
        let pad_arguments_bottom_frame = false;
        let fp_offset = (Self::GetLastArgumentSlotOffset(this, pad_arguments_bottom_frame) as i32)
            .wrapping_sub(CommonFrameConstants::kCallerSPOffset);
        Self::GetFrameSlotPointer(this, fp_offset as u32) as usize
    }

    #[inline]
    pub unsafe fn GetRegisterValues(this: *mut Self) -> *mut RegisterValues { &raw mut (*this).register_values_ }

    #[inline]
    pub unsafe fn SetFrameSlot(this: *mut Self, offset: u32, value: isize) {
        *Self::GetFrameSlotPointer(this, offset) = value;
    }

    /// Same as SetFrameSlot but only writes 32 bits. This is needed as liftoff
    /// has 32 bit frame slots.
    #[inline]
    pub unsafe fn SetLiftoffFrameSlot32(this: *mut Self, offset: u32, value: i32) {
        WriteUnalignedValue_i8_ptr::<i32>(Self::GetFrameSlotPointer(this, offset) as *mut i8, value);
    }

    /// Same as SetFrameSlot but also supports the offset to be unaligned (4 Byte
    /// aligned) as liftoff doesn't align frame slots if they aren't references.
    #[inline]
    pub unsafe fn SetLiftoffFrameSlot64(this: *mut Self, offset: u32, value: isize) {
        WriteUnalignedValue_i8_ptr::<isize>(Self::GetFrameSlotPointer(this, offset) as *mut i8, value);
    }

    #[inline]
    pub unsafe fn SetLiftoffFrameSlotPointer(this: *mut Self, offset: u32, value: isize) {
        Self::SetLiftoffFrameSlot64(this, offset, value);
    }

    #[inline]
    pub unsafe fn GetRegister(this: *const Self, n: u32) -> isize {
        RegisterValues::GetRegister(&raw const (*this).register_values_, n)
    }

    #[inline]
    pub unsafe fn GetDoubleRegister(this: *const Self, n: u32) -> Float64 {
        RegisterValues::GetDoubleRegister(&raw const (*this).register_values_, n)
    }

    #[inline]
    pub unsafe fn GetFloatRegister(this: *const Self, n: u32) -> Float32 {
        RegisterValues::GetFloatRegister(&raw const (*this).register_values_, n)
    }

    #[inline]
    pub unsafe fn SetRegister(this: *mut Self, n: u32, value: isize) {
        RegisterValues::SetRegister(&raw mut (*this).register_values_, n, value);
    }

    #[inline]
    pub unsafe fn SetDoubleRegister(this: *mut Self, n: u32, value: Float64) {
        RegisterValues::SetDoubleRegister(&raw mut (*this).register_values_, n, value);
    }

    #[inline]
    pub unsafe fn SetSimd128Register(this: *mut Self, n: u32, value: Simd128) {
        RegisterValues::SetSimd128Register(&raw mut (*this).register_values_, n, value);
    }

    #[inline]
    pub unsafe fn GetTop(this: *const Self) -> isize { (*this).top_ }

    #[inline]
    pub unsafe fn SetTop(this: *mut Self, top: isize) { (*this).top_ = top; }

    #[inline]
    pub unsafe fn GetPc(this: *const Self) -> isize { (*this).pc_ }

    #[inline]
    pub unsafe fn GetFp(this: *const Self) -> isize { (*this).fp_ }

    #[inline]
    pub unsafe fn SetFp(this: *mut Self, frame_pointer: isize) { (*this).fp_ = frame_pointer; }

    #[inline]
    pub unsafe fn SetContinuation(this: *mut Self, pc: isize) { (*this).continuation_ = pc; }

    /// Argument count, including receiver.
    #[inline]
    pub unsafe fn parameter_count(this: *mut Self) -> i32 { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn registers_offset() -> i32 { offset_of!(Self, register_values_.registers_) as i32 }

    #[inline]
    pub unsafe fn simd128_registers_offset() -> i32 { offset_of!(Self, register_values_.simd128_registers_) as i32 }

    #[inline]
    pub unsafe fn frame_size_offset() -> i32 { offset_of!(Self, frame_size_) as i32 }

    #[inline]
    pub unsafe fn pc_offset() -> i32 { offset_of!(Self, pc_) as i32 }

    #[inline]
    pub unsafe fn continuation_offset() -> i32 { offset_of!(Self, continuation_) as i32 }

    #[inline]
    pub unsafe fn frame_content_offset() -> i32 { offset_of!(Self, frame_content_) as i32 }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, frame_size: u32, parameter_count: i32, isolate: *mut Isolate) {
        (*this).frame_size_ = frame_size as usize;
        (*this).parameter_count_ = parameter_count;
        RegisterValues::ctor(&raw mut (*this).register_values_);
        (*this).top_ = Self::kZapUint32 as isize;
        (*this).pc_ = Self::kZapUint32 as isize;
        (*this).fp_ = Self::kZapUint32 as isize;
        (*this).constant_pool_ = Self::kZapUint32 as isize;
        (*this).caller_pc_ = 0;
        (*this).isolate_ = isolate;
        // Zap all the registers.
        for r in 0..kNumRegisters as i32 {
            Self::SetRegister(this, r as u32, Self::kZapUint32 as isize);
        }
        // Zap all the slots.
        let mut o: u32 = 0;
        while o < frame_size {
            Self::SetFrameSlot(this, o, Self::kZapUint32 as isize);
            o = o.wrapping_add(kSystemPointerSize as u32);
        }
    }

    #[inline]
    pub unsafe fn op_new(size: usize, frame_size: u32) -> *mut rt::c_void {
        // Subtracts kSystemPointerSize, as the member frame_content_ already
        // supplies the first element of the area to store the frame.
        Malloc(size.wrapping_add(frame_size as usize).wrapping_sub(kSystemPointerSize as usize))
    }

    pub const kZapUint32: u32 = 0xbeeddead;

    #[inline]
    pub unsafe fn GetFrameSlotPointer(this: *mut Self, offset: u32) -> *mut isize {
        (this as usize).wrapping_add(Self::frame_content_offset() as usize).wrapping_add(offset as usize) as *mut isize
    }
}
