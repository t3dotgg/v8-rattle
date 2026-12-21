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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        rt::construct_array(self.simd128_registers.p().cast::<Simd128>(), rt::len(self.simd128_registers.p()), |e_1| {
            *e_1.m() = Simd128::new()
        });
    }

    #[inline]
    pub unsafe fn get_register(&self, n: u32) -> isize { *self.registers.p().cast::<isize>().offset(n as isize) }

    #[inline]
    pub unsafe fn get_simd128_register(&self, n: u32) -> Simd128 {
        *self.simd128_registers.p().cast::<Simd128>().offset(n as isize)
    }

    #[inline]
    pub unsafe fn set_register(&self, n: u32, value: isize) {
        *self.registers.p().cast::<isize>().offset(n as isize).m() = value;
    }

    #[inline]
    pub unsafe fn set_simd128_register(&self, n: u32, value: Simd128) {
        *self.simd128_registers.p().cast::<Simd128>().offset(n as isize).m() = value;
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
    pub isolate: Ptr<Isolate>,
    /// Continuation is the PC where the execution continues after
    /// deoptimizing.
    pub continuation: isize,
    /// This must be at the end of the object as the object is allocated larger
    /// than its definition indicates to extend this array.
    pub frame_content: [isize; 1],
}

impl FrameDescription {
    #[inline]
    pub unsafe fn create(frame_size: u32, parameter_count: i32, isolate: Ptr<Isolate>) -> Ptr<Self> {
        let p = Self::operator_new(size_of::<Self>(), frame_size).cast::<Self>();
        p.construct(frame_size, parameter_count, isolate);
        p
    }

    #[inline]
    pub unsafe fn operator_delete(description: Ptr<rt::c_void>) { free(description); }

    #[inline]
    // DCHECK(static_cast<uint32_t>(frame_size) == frame_size);
    pub unsafe fn get_frame_size(&self) -> u32 { self.frame_size as u32 }

    #[inline]
    pub unsafe fn get_frame_slot(&self, offset: u32) -> isize { *self.get_frame_slot_pointer(offset) }

    #[inline]
    pub unsafe fn get_last_argument_slot_offset(&self, pad_arguments: bool) -> u32 {
        let mut parameter_slots = self.parameter_count();
        if pad_arguments {
            parameter_slots = add_argument_padding_slots(parameter_slots);
        }
        self.get_frame_size().wrapping_sub(parameter_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as u32)
    }

    #[inline]
    pub unsafe fn get_frame_pointer_address(&self) -> usize {
        // We should not pad arguments in the bottom frame, since this
        // already contains a padding if necessary and it might contain
        // extra arguments (actual argument count > parameter count).
        let pad_arguments_bottom_frame = false;
        let fp_offset = (self.get_last_argument_slot_offset(pad_arguments_bottom_frame) as i32)
            .wrapping_sub(CommonFrameConstants::CALLER_SP_OFFSET);
        self.get_frame_slot_pointer(fp_offset as u32).raw() as usize
    }

    #[inline]
    pub unsafe fn get_register_values(&self) -> Ptr<RegisterValues> { self.register_values.p() }

    #[inline]
    pub unsafe fn set_frame_slot(&self, offset: u32, value: isize) { *self.get_frame_slot_pointer(offset).m() = value; }

    /// Same as set_frame_slot but only writes 32 bits. This is needed as liftoff
    /// has 32 bit frame slots.
    #[inline]
    pub unsafe fn set_liftoff_frame_slot32(&self, offset: u32, value: i32) {
        write_unaligned_value_i8(self.get_frame_slot_pointer(offset).cast(), value);
    }

    /// Same as set_frame_slot but also supports the offset to be unaligned (4 Byte
    /// aligned) as liftoff doesn't align frame slots if they aren't references.
    #[inline]
    pub unsafe fn set_liftoff_frame_slot64(&self, offset: u32, value: isize) {
        write_unaligned_value_i8(self.get_frame_slot_pointer(offset).cast(), value);
    }

    #[inline]
    pub unsafe fn set_liftoff_frame_slot_pointer(&self, offset: u32, value: isize) {
        self.set_liftoff_frame_slot64(offset, value);
    }

    #[inline]
    pub unsafe fn get_register(&self, n: u32) -> isize { self.register_values.get_register(n) }

    #[inline]
    pub unsafe fn get_double_register(&self, n: u32) -> Float64 { self.register_values.get_double_register(n) }

    #[inline]
    pub unsafe fn get_float_register(&self, n: u32) -> Float32 { self.register_values.get_float_register(n) }

    #[inline]
    pub unsafe fn set_register(&self, n: u32, value: isize) { self.register_values.set_register(n, value); }

    #[inline]
    pub unsafe fn set_double_register(&self, n: u32, value: Float64) {
        self.register_values.set_double_register(n, value);
    }

    #[inline]
    pub unsafe fn set_simd128_register(&self, n: u32, value: Simd128) {
        self.register_values.set_simd128_register(n, value);
    }

    #[inline]
    pub unsafe fn get_top(&self) -> isize { self.top }

    #[inline]
    pub unsafe fn set_top(&self, top: isize) { self.m().top = top; }

    #[inline]
    pub unsafe fn get_pc(&self) -> isize { self.pc }

    #[inline]
    pub unsafe fn get_fp(&self) -> isize { self.fp }

    #[inline]
    pub unsafe fn set_fp(&self, frame_pointer: isize) { self.m().fp = frame_pointer; }

    #[inline]
    pub unsafe fn set_continuation(&self, pc: isize) { self.m().continuation = pc; }

    /// Argument count, including receiver.
    #[inline]
    pub unsafe fn parameter_count(&self) -> i32 { self.parameter_count }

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
    pub unsafe fn construct(&self, frame_size: u32, parameter_count: i32, isolate: Ptr<Isolate>) {
        self.m().frame_size = frame_size as usize;
        self.m().parameter_count = parameter_count;
        self.register_values.construct();
        self.m().top = Self::ZAP_UINT32 as isize;
        self.m().pc = Self::ZAP_UINT32 as isize;
        self.m().fp = Self::ZAP_UINT32 as isize;
        self.m().constant_pool = Self::ZAP_UINT32 as isize;
        self.m().caller_pc = 0;
        self.m().isolate = isolate;
        // Zap all the registers.
        for r in 0..NUM_REGISTERS as i32 {
            self.set_register(r as u32, Self::ZAP_UINT32 as isize);
        }
        // Zap all the slots.
        let mut o: u32 = 0;
        while o < frame_size {
            self.set_frame_slot(o, Self::ZAP_UINT32 as isize);
            o = o.wrapping_add(SYSTEM_POINTER_SIZE as u32);
        }
    }

    #[inline]
    pub unsafe fn operator_new(size: usize, frame_size: u32) -> Ptr<rt::c_void> {
        // Subtracts SYSTEM_POINTER_SIZE, as the member frame_content already
        // supplies the first element of the area to store the frame.
        malloc(size.wrapping_add(frame_size as usize).wrapping_sub(SYSTEM_POINTER_SIZE as usize))
    }

    pub const ZAP_UINT32: u32 = 0xbeeddead;

    #[inline]
    // DCHECK(offset < frame_size);
    pub unsafe fn get_frame_slot_pointer(&self, offset: u32) -> Ptr<isize> {
        Ptr::new(
            (self.p().raw() as usize).wrapping_add(Self::frame_content_offset() as usize).wrapping_add(offset as usize)
                as *mut isize,
        )
    }
}
