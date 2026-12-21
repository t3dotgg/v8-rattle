// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/x64/frame-constants-x64.cc, src/execution/x64/frame-constants-x64.h

use crate::src::base::logging::unreachable;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{RBP, RSI, Register, XMMRegister};
use crate::src::common::globals::{SIMD128_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::bits::count_population_u32;
use crate::src::execution::frame_constants::{
    BuiltinContinuationFrameConstants, StandardFrameConstants, TypedFrameConstants, UnoptimizedFrameConstants,
};
use crate::src::execution::frames::{JavaScriptFrame, MaglevFrame};
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrameConstants {
    pub _empty: u8,
}

impl EntryFrameConstants {
    /// This is the offset to where js_entry pushes the current value of
    /// Isolate::c_entry_fp onto the stack.
    /// On x64, there are 5 pushq() and 3 Push() calls between setting up rbp and
    /// pushing the c_entry_fp.
    pub const NEXT_EXIT_FRAME_FP_OFFSET: i32 = -3 * SYSTEM_POINTER_SIZE + -5 * SYSTEM_POINTER_SIZE;

    /// This are the offsets to where js_entry pushes the current values of
    /// IsolateData::fast_c_call_caller_fp and IsolateData::fast_c_call_caller_pc.
    pub const NEXT_FAST_CALL_FRAME_FP_OFFSET: i32 = Self::NEXT_EXIT_FRAME_FP_OFFSET - SYSTEM_POINTER_SIZE;

    pub const NEXT_FAST_CALL_FRAME_PC_OFFSET: i32 = Self::NEXT_FAST_CALL_FRAME_FP_OFFSET - SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrameConstants {
    pub _empty: u8,
}

impl WasmLiftoffSetupFrameConstants {
    /// Number of gp parameters, without the instance.
    pub const NUMBER_OF_SAVED_GP_PARAM_REGS: i32 = 5;

    /// There's one spilled value (which doesn't need visiting) below the instance.
    pub const CALLING_PC_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const INSTANCE_SPILL_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;
}

pub static PARAMETER_SPILLS_OFFSET: rt::Const<[i32; 5]> = rt::Const::new([
    TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 2 * SYSTEM_POINTER_SIZE,
    TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 3 * SYSTEM_POINTER_SIZE,
    TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 4 * SYSTEM_POINTER_SIZE,
    TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 5 * SYSTEM_POINTER_SIZE,
    TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 6 * SYSTEM_POINTER_SIZE,
]);

impl WasmLiftoffSetupFrameConstants {
    /// SP-relative.
    pub const WASM_INSTANCE_DATA_OFFSET: i32 = 2 * SYSTEM_POINTER_SIZE;

    pub const DECLARED_FUNCTION_INDEX_OFFSET: i32 = 1 * SYSTEM_POINTER_SIZE;

    pub const NATIVE_MODULE_OFFSET: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffFrameConstants {
    pub _empty: u8,
}

impl WasmLiftoffFrameConstants {
    pub const FEEDBACK_VECTOR_OFFSET: i32 = 3 * SYSTEM_POINTER_SIZE;

    pub const INSTANCE_DATA_OFFSET: i32 = 2 * SYSTEM_POINTER_SIZE;
}

/// Frame constructed by the {WasmDebugBreak} builtin.
/// After pushing the frame type marker, the builtin pushes all Liftoff cache
/// registers (see liftoff-assembler-defs.h).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugBreakFrameConstants {
    pub _empty: u8,
}

impl WasmDebugBreakFrameConstants {
    pub const PUSHED_GP_REGS: RegListBase<Register> = RegListBase::<Register> { regs: 37839, _of: PhantomData };
}

pub static PUSHED_GP_REGS_STATIC: rt::Const<RegListBase<Register>> =
    rt::Const::new(WasmDebugBreakFrameConstants::PUSHED_GP_REGS);

impl WasmDebugBreakFrameConstants {
    pub const PUSHED_FP_REGS: RegListBase<XMMRegister> = RegListBase::<XMMRegister> { regs: 255, _of: PhantomData };
}

pub static PUSHED_FP_REGS_STATIC: rt::Const<RegListBase<XMMRegister>> =
    rt::Const::new(WasmDebugBreakFrameConstants::PUSHED_FP_REGS);

impl WasmDebugBreakFrameConstants {
    pub const NUM_PUSHED_GP_REGISTERS: i32 = 10;

    pub const NUM_PUSHED_FP_REGISTERS: i32 = 8;

    pub const LAST_PUSHED_GP_REGISTER_OFFSET: i32 =
        -TypedFrameConstants::FIXED_FRAME_SIZE_FROM_FP - Self::NUM_PUSHED_GP_REGISTERS * SYSTEM_POINTER_SIZE;

    pub const LAST_PUSHED_FP_REGISTER_OFFSET: i32 =
        Self::LAST_PUSHED_GP_REGISTER_OFFSET - Self::NUM_PUSHED_FP_REGISTERS * SIMD128_SIZE;

    /// Offsets are fp-relative.
    #[inline]
    pub unsafe fn get_pushed_gp_register_offset(reg_code: i32) -> i32 {
        // DCHECK_NE(0, PUSHED_GP_REGS.bits() & (1 << reg_code));
        let lower_regs = Self::PUSHED_GP_REGS.bits() as u32 & 1u32.wrapping_shl(reg_code as u32).wrapping_sub(1);
        Self::LAST_PUSHED_GP_REGISTER_OFFSET
            .wrapping_add((count_population_u32(lower_regs) as i32).wrapping_mul(SYSTEM_POINTER_SIZE))
    }

    #[inline]
    pub unsafe fn get_pushed_fp_register_offset(reg_code: i32) -> i32 {
        // DCHECK_NE(0, PUSHED_FP_REGS.bits() & (1 << reg_code));
        let lower_regs = Self::PUSHED_FP_REGS.bits() as u32 & 1u32.wrapping_shl(reg_code as u32).wrapping_sub(1);
        Self::LAST_PUSHED_FP_REGISTER_OFFSET
            .wrapping_add((count_population_u32(lower_regs) as i32).wrapping_mul(SIMD128_SIZE))
    }
}

impl JavaScriptFrame {
    /// Architecture-specific register description.
    pub unsafe fn fp_register() -> Register { RBP }

    pub unsafe fn context_register() -> Register { RSI }

    pub unsafe fn constant_pool_pointer_register() -> Register { unreachable!() }
}

impl UnoptimizedFrameConstants {
    /// Returns the number of stack slots needed for 'register_count' registers.
    /// This is needed because some architectures must pad the stack frame with
    /// additional stack slots to ensure the stack pointer is aligned.
    pub unsafe fn register_stack_slot_count(register_count: i32) -> i32 { register_count }
}

impl BuiltinContinuationFrameConstants {
    /// Returns the number of padding stack slots needed when we have
    /// 'register_count' register slots.
    /// This is needed on some architectures to ensure the stack pointer is
    /// aligned.
    pub unsafe fn padding_slot_count(register_count: i32) -> i32 { 0 }
}

impl MaglevFrame {
    pub unsafe fn stack_guard_frame_size(register_input_count: i32) -> isize {
        // Include one extra slot for the single argument into StackGuardWithGap +
        // register input count.
        StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP
            .wrapping_add(1i32.wrapping_add(register_input_count).wrapping_mul(SYSTEM_POINTER_SIZE)) as isize
    }
}
