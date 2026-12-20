// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/x64/frame-constants-x64.cc, src/execution/x64/frame-constants-x64.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, rbp, rsi};
use crate::src::common::globals::{kSimd128Size, kSystemPointerSize};
use crate::src::copies::base::bits::CountPopulation_u32;
use crate::src::execution::frame_constants::{
    BuiltinContinuationFrameConstants, StandardFrameConstants, TypedFrameConstants, UnoptimizedFrameConstants,
};
use crate::src::execution::frames::{JavaScriptFrame, MaglevFrame};

impl JavaScriptFrame {
    /// Architecture-specific register description.
    pub unsafe fn fp_register() -> Register { rbp }

    pub unsafe fn context_register() -> Register { rsi }

    pub unsafe fn constant_pool_pointer_register() -> Register { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl UnoptimizedFrameConstants {
    /// Returns the number of stack slots needed for 'register_count' registers.
    /// This is needed because some architectures must pad the stack frame with
    /// additional stack slots to ensure the stack pointer is aligned.
    pub unsafe fn RegisterStackSlotCount(register_count: i32) -> i32 { register_count }
}

impl BuiltinContinuationFrameConstants {
    /// Returns the number of padding stack slots needed when we have
    /// 'register_count' register slots.
    /// This is needed on some architectures to ensure the stack pointer is
    /// aligned.
    pub unsafe fn PaddingSlotCount(register_count: i32) -> i32 { 0 }
}

impl MaglevFrame {
    pub unsafe fn StackGuardFrameSize(register_input_count: i32) -> isize {
        // Include one extra slot for the single argument into StackGuardWithGap +
        // register input count.
        StandardFrameConstants::kFixedFrameSizeFromFp
            .wrapping_add(1i32.wrapping_add(register_input_count).wrapping_mul(kSystemPointerSize)) as isize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrameConstants {
    pub _empty: u8,
}

impl EntryFrameConstants {
    /// This is the offset to where JSEntry pushes the current value of
    /// Isolate::c_entry_fp onto the stack.
    /// On x64, there are 5 pushq() and 3 Push() calls between setting up rbp and
    /// pushing the c_entry_fp.
    pub const kNextExitFrameFPOffset: i32 = -3 * kSystemPointerSize + -5 * kSystemPointerSize;

    /// This are the offsets to where JSEntry pushes the current values of
    /// IsolateData::fast_c_call_caller_fp and IsolateData::fast_c_call_caller_pc.
    pub const kNextFastCallFrameFPOffset: i32 = Self::kNextExitFrameFPOffset - kSystemPointerSize;

    pub const kNextFastCallFramePCOffset: i32 = Self::kNextFastCallFrameFPOffset - kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrameConstants {
    pub _empty: u8,
}

impl WasmLiftoffSetupFrameConstants {
    /// Number of gp parameters, without the instance.
    pub const kNumberOfSavedGpParamRegs: i32 = 5;

    /// There's one spilled value (which doesn't need visiting) below the instance.
    pub const kCallingPCOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kInstanceSpillOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;
}

pub static WasmLiftoffSetupFrameConstants_kParameterSpillsOffset: rt::Const<[i32; 5]> = rt::Const::new([
    TypedFrameConstants::kFirstPushedFrameValueOffset - 2 * kSystemPointerSize,
    TypedFrameConstants::kFirstPushedFrameValueOffset - 3 * kSystemPointerSize,
    TypedFrameConstants::kFirstPushedFrameValueOffset - 4 * kSystemPointerSize,
    TypedFrameConstants::kFirstPushedFrameValueOffset - 5 * kSystemPointerSize,
    TypedFrameConstants::kFirstPushedFrameValueOffset - 6 * kSystemPointerSize,
]);

impl WasmLiftoffSetupFrameConstants {
    /// SP-relative.
    pub const kWasmInstanceDataOffset: i32 = 2 * kSystemPointerSize;

    pub const kDeclaredFunctionIndexOffset: i32 = 1 * kSystemPointerSize;

    pub const kNativeModuleOffset: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffFrameConstants {
    pub _empty: u8,
}

impl WasmLiftoffFrameConstants {
    pub const kFeedbackVectorOffset: i32 = 3 * kSystemPointerSize;

    pub const kInstanceDataOffset: i32 = 2 * kSystemPointerSize;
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
    pub const kPushedGpRegs: RegListBase<Register> =
        RegListBase::<Register> { regs_: 37839, _of: std::marker::PhantomData };
}

pub static WasmDebugBreakFrameConstants_kPushedGpRegs_: rt::Const<RegListBase<Register>> =
    rt::Const::new(WasmDebugBreakFrameConstants::kPushedGpRegs);

impl WasmDebugBreakFrameConstants {
    pub const kPushedFpRegs: RegListBase<XMMRegister> =
        RegListBase::<XMMRegister> { regs_: 255, _of: std::marker::PhantomData };
}

pub static WasmDebugBreakFrameConstants_kPushedFpRegs_: rt::Const<RegListBase<XMMRegister>> =
    rt::Const::new(WasmDebugBreakFrameConstants::kPushedFpRegs);

impl WasmDebugBreakFrameConstants {
    pub const kNumPushedGpRegisters: i32 = 10;

    pub const kNumPushedFpRegisters: i32 = 8;

    pub const kLastPushedGpRegisterOffset: i32 =
        -TypedFrameConstants::kFixedFrameSizeFromFp - Self::kNumPushedGpRegisters * kSystemPointerSize;

    pub const kLastPushedFpRegisterOffset: i32 =
        Self::kLastPushedGpRegisterOffset - Self::kNumPushedFpRegisters * kSimd128Size;

    /// Offsets are fp-relative.
    #[inline]
    pub unsafe fn GetPushedGpRegisterOffset(reg_code: i32) -> i32 {
        let lower_regs = Self::kPushedGpRegs.bits() as u32 & 1u32.wrapping_shl(reg_code as u32).wrapping_sub(1);
        Self::kLastPushedGpRegisterOffset
            .wrapping_add((CountPopulation_u32(lower_regs) as i32).wrapping_mul(kSystemPointerSize))
    }

    #[inline]
    pub unsafe fn GetPushedFpRegisterOffset(reg_code: i32) -> i32 {
        let lower_regs = Self::kPushedFpRegs.bits() as u32 & 1u32.wrapping_shl(reg_code as u32).wrapping_sub(1);
        Self::kLastPushedFpRegisterOffset
            .wrapping_add((CountPopulation_u32(lower_regs) as i32).wrapping_mul(kSimd128Size))
    }
}
