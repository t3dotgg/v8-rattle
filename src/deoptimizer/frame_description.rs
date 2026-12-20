// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/frame-description.h

use crate::src::base::memory::write_unaligned_value_i8;
use crate::src::base::platform::memory::{free, malloc};
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::register_base::NUM_REGISTERS;
use crate::src::common::globals::{SIMD128_SIZE, SYSTEM_POINTER_SIZE};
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
    pub registers: [isize; 16],
    pub simd128_registers: [Simd128; 16],
}
// Generated code writes directly into the following array, make sure the
// element size matches what the machine instructions expect.
const _: () = assert!(size_of::<Simd128>() == SIMD128_SIZE as usize, "size mismatch");

impl RegisterValues {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).simd128_registers as *mut Simd128,
            rt::len(&raw const (*this).simd128_registers),
            |e_1| *e_1 = Simd128::new(),
        );
    }

    #[inline]
    pub unsafe fn get_register(this: *const Self, n: u32) -> isize {
        *(&raw const (*this).registers as *const isize).offset(n as isize)
    }

    #[inline]
    pub unsafe fn get_simd128_register(this: *const Self, n: u32) -> Simd128 {
        *(&raw const (*this).simd128_registers as *const Simd128).offset(n as isize)
    }

    #[inline]
    pub unsafe fn set_register(this: *mut Self, n: u32, value: isize) {
        *(&raw mut (*this).registers as *mut isize).offset(n as isize) = value;
    }

    #[inline]
    pub unsafe fn set_simd128_register(this: *mut Self, n: u32, value: Simd128) {
        *(&raw mut (*this).simd128_registers as *mut Simd128).offset(n as isize) = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameDescription {
    /// Frame_size_ must hold a uint32_t value.  It is only a uintptr_t to
    /// keep the variable-size array frame_content of type intptr_t at
    /// the end of the structure aligned.
    /// Number of bytes.
    pub frame_size: usize,
    pub parameter_count: i32,
    pub register_values: RegisterValues,
    pub top: isize,
    pub pc: isize,
    pub fp: isize,
    pub constant_pool: isize,
    pub caller_pc: isize,
    pub isolate: *mut Isolate,
    /// Continuation is the PC where the execution continues after
    /// deoptimizing.
    pub continuation: isize,
    /// This must be at the end of the object as the object is allocated larger
    /// than its definition indicates to extend this array.
    pub frame_content: [isize; 1],
}

impl FrameDescription {
    #[inline]
    pub unsafe fn create(frame_size: u32, parameter_count: i32, isolate: *mut Isolate) -> *mut Self {
        let p = Self::operator_new(size_of::<Self>(), frame_size) as *mut Self;
        Self::construct(p, frame_size, parameter_count, isolate);
        p
    }

    #[inline]
    pub unsafe fn operator_delete(description: *mut rt::c_void) { free(description); }

    #[inline]
    // DCHECK(static_cast<uint32_t>(frame_size) == frame_size);
    pub unsafe fn get_frame_size(this: *const Self) -> u32 { (*this).frame_size as u32 }

    #[inline]
    pub unsafe fn get_frame_slot(this: *mut Self, offset: u32) -> isize { *Self::get_frame_slot_pointer(this, offset) }

    #[inline]
    pub unsafe fn get_last_argument_slot_offset(this: *mut Self, pad_arguments: bool) -> u32 {
        let mut parameter_slots = Self::parameter_count(this);
        if pad_arguments {
            parameter_slots = add_argument_padding_slots(parameter_slots);
        }
        Self::get_frame_size(this).wrapping_sub(parameter_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as u32)
    }

    #[inline]
    pub unsafe fn get_frame_pointer_address(this: *mut Self) -> usize {
        // We should not pad arguments in the bottom frame, since this
        // already contains a padding if necessary and it might contain
        // extra arguments (actual argument count > parameter count).
        let pad_arguments_bottom_frame = false;
        let fp_offset = (Self::get_last_argument_slot_offset(this, pad_arguments_bottom_frame) as i32)
            .wrapping_sub(CommonFrameConstants::CALLER_SP_OFFSET);
        Self::get_frame_slot_pointer(this, fp_offset as u32) as usize
    }

    #[inline]
    pub unsafe fn get_register_values(this: *mut Self) -> *mut RegisterValues { &raw mut (*this).register_values }

    #[inline]
    pub unsafe fn set_frame_slot(this: *mut Self, offset: u32, value: isize) {
        *Self::get_frame_slot_pointer(this, offset) = value;
    }

    /// Same as set_frame_slot but only writes 32 bits. This is needed as liftoff
    /// has 32 bit frame slots.
    #[inline]
    pub unsafe fn set_liftoff_frame_slot32(this: *mut Self, offset: u32, value: i32) {
        write_unaligned_value_i8(Self::get_frame_slot_pointer(this, offset) as *mut i8, value);
    }

    /// Same as set_frame_slot but also supports the offset to be unaligned (4 Byte
    /// aligned) as liftoff doesn't align frame slots if they aren't references.
    #[inline]
    pub unsafe fn set_liftoff_frame_slot64(this: *mut Self, offset: u32, value: isize) {
        write_unaligned_value_i8(Self::get_frame_slot_pointer(this, offset) as *mut i8, value);
    }

    #[inline]
    pub unsafe fn set_liftoff_frame_slot_pointer(this: *mut Self, offset: u32, value: isize) {
        Self::set_liftoff_frame_slot64(this, offset, value);
    }

    #[inline]
    pub unsafe fn get_register(this: *const Self, n: u32) -> isize {
        RegisterValues::get_register(&raw const (*this).register_values, n)
    }

    #[inline]
    pub unsafe fn get_double_register(this: *const Self, n: u32) -> Float64 {
        RegisterValues::get_double_register(&raw const (*this).register_values, n)
    }

    #[inline]
    pub unsafe fn get_float_register(this: *const Self, n: u32) -> Float32 {
        RegisterValues::get_float_register(&raw const (*this).register_values, n)
    }

    #[inline]
    pub unsafe fn set_register(this: *mut Self, n: u32, value: isize) {
        RegisterValues::set_register(&raw mut (*this).register_values, n, value);
    }

    #[inline]
    pub unsafe fn set_double_register(this: *mut Self, n: u32, value: Float64) {
        RegisterValues::set_double_register(&raw mut (*this).register_values, n, value);
    }

    #[inline]
    pub unsafe fn set_simd128_register(this: *mut Self, n: u32, value: Simd128) {
        RegisterValues::set_simd128_register(&raw mut (*this).register_values, n, value);
    }

    #[inline]
    pub unsafe fn get_top(this: *const Self) -> isize { (*this).top }

    #[inline]
    pub unsafe fn set_top(this: *mut Self, top: isize) { (*this).top = top; }

    #[inline]
    pub unsafe fn get_pc(this: *const Self) -> isize { (*this).pc }

    #[inline]
    pub unsafe fn get_fp(this: *const Self) -> isize { (*this).fp }

    #[inline]
    pub unsafe fn set_fp(this: *mut Self, frame_pointer: isize) { (*this).fp = frame_pointer; }

    #[inline]
    pub unsafe fn set_continuation(this: *mut Self, pc: isize) { (*this).continuation = pc; }

    /// Argument count, including receiver.
    #[inline]
    pub unsafe fn parameter_count(this: *mut Self) -> i32 { (*this).parameter_count }

    #[inline]
    pub unsafe fn registers_offset() -> i32 { offset_of!(Self, register_values.registers) as i32 }

    #[inline]
    pub unsafe fn simd128_registers_offset() -> i32 { offset_of!(Self, register_values.simd128_registers) as i32 }

    #[inline]
    pub unsafe fn frame_size_offset() -> i32 { offset_of!(Self, frame_size) as i32 }

    #[inline]
    pub unsafe fn pc_offset() -> i32 { offset_of!(Self, pc) as i32 }

    #[inline]
    pub unsafe fn continuation_offset() -> i32 { offset_of!(Self, continuation) as i32 }

    #[inline]
    pub unsafe fn frame_content_offset() -> i32 { offset_of!(Self, frame_content) as i32 }

    #[inline]
    pub unsafe fn construct(this: *mut Self, frame_size: u32, parameter_count: i32, isolate: *mut Isolate) {
        (*this).frame_size = frame_size as usize;
        (*this).parameter_count = parameter_count;
        RegisterValues::construct(&raw mut (*this).register_values);
        (*this).top = Self::ZAP_UINT32 as isize;
        (*this).pc = Self::ZAP_UINT32 as isize;
        (*this).fp = Self::ZAP_UINT32 as isize;
        (*this).constant_pool = Self::ZAP_UINT32 as isize;
        (*this).caller_pc = 0;
        (*this).isolate = isolate;
        // Zap all the registers.
        for r in 0..NUM_REGISTERS as i32 {
            Self::set_register(this, r as u32, Self::ZAP_UINT32 as isize);
        }
        // Zap all the slots.
        let mut o: u32 = 0;
        while o < frame_size {
            Self::set_frame_slot(this, o, Self::ZAP_UINT32 as isize);
            o = o.wrapping_add(SYSTEM_POINTER_SIZE as u32);
        }
    }

    #[inline]
    pub unsafe fn operator_new(size: usize, frame_size: u32) -> *mut rt::c_void {
        // Subtracts SYSTEM_POINTER_SIZE, as the member frame_content already
        // supplies the first element of the area to store the frame.
        malloc(size.wrapping_add(frame_size as usize).wrapping_sub(SYSTEM_POINTER_SIZE as usize))
    }

    pub const ZAP_UINT32: u32 = 0xbeeddead;

    #[inline]
    // DCHECK(offset < frame_size);
    pub unsafe fn get_frame_slot_pointer(this: *mut Self, offset: u32) -> *mut isize {
        (this as usize).wrapping_add(Self::frame_content_offset() as usize).wrapping_add(offset as usize) as *mut isize
    }
}
