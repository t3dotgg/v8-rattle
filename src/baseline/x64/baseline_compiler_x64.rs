// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-compiler-x64-inl.h

use crate::src::baseline::baseline_assembler::BaselineAssembler;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::baseline::x64::baseline_assembler_x64::BaselineAssembler_ScratchRegisterScope;
use crate::src::codegen::assembler::{BuiltinCallJumpMode, builtin_call_jump_mode};
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate, greater};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    kContextRegister, kInterpreterAccumulatorRegister, kJSFunctionRegister, kJavaScriptCallArgCountRegister,
    kJavaScriptCallNewTargetRegister, kScratchRegister, rbp, rsp,
};
use crate::src::common::globals::kMaxInt;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{Handle, handle_ReadOnly_Undefined};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::ReadOnly;
use crate::src::roots::roots::ReadOnlyRoots;

/// A builtin call/jump mode that is used then short builtin calls feature is
/// not enabled.
pub const kFallbackBuiltinCallJumpModeForBaseline: BuiltinCallJumpMode = builtin_call_jump_mode::kIndirect;

impl BaselineCompiler {
    pub unsafe fn Prologue(this: *mut Self) {
        let max_frame_size =
            BytecodeArray::max_frame_size((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow());
        Self::CallBuiltin_97_Register_e015(
            this,
            kContextRegister,
            kJSFunctionRegister,
            kJavaScriptCallArgCountRegister,
            max_frame_size,
            kJavaScriptCallNewTargetRegister,
            (*this).bytecode_,
        );
        Self::PrologueFillFrame(this);
    }

    pub unsafe fn PrologueFillFrame(this: *mut Self) {
        // Inlined register frame fill
        let new_target_or_generator_register = BytecodeArray::incoming_new_target_or_generator_register(
            (*this).bytecode_.internal_op_arrow_const_e867b().op_arrow(),
        );
        if FlagValues::debug_code.to_bool() {
            MacroAssembler::Cmp_Handle_Object(
                BaselineAssembler::masm(&raw mut (*this).basm_),
                kInterpreterAccumulatorRegister,
                Handle::<Object>::new_T_172::<ReadOnly<Undefined>>(handle_ReadOnly_Undefined(
                    ReadOnlyRoots::new_LocalIsolate_ptr((*this).local_isolate_).undefined_value(),
                    (*this).local_isolate_,
                )),
            );
        }
        let mut register_count =
            BytecodeArray::register_count((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow());
        // Magic value
        let kLoopUnrollSize: i32 = 8;
        let new_target_index = new_target_or_generator_register.index();
        let has_new_target = new_target_index != kMaxInt;
        if has_new_target {
            for _ in 0..new_target_index {
                BaselineAssembler::baseline_Push_Register_Register_482_1706e(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                );
            }
            // Push new_target_or_generator.
            BaselineAssembler::baseline_Push_Register_Register_482_1706e(
                &raw mut (*this).basm_,
                kJavaScriptCallNewTargetRegister,
            );
            register_count = register_count.wrapping_sub(new_target_index.wrapping_add(1));
        }
        if register_count < 2i32.wrapping_mul(kLoopUnrollSize) {
            // If the frame is small enough, just unroll the frame fill completely.
            for _ in 0..register_count {
                BaselineAssembler::baseline_Push_Register_Register_482_1706e(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                );
            }
        } else {
            // Extract the first few registers to round to the unroll size.
            let first_registers = register_count % kLoopUnrollSize;
            for _ in 0..first_registers {
                BaselineAssembler::baseline_Push_Register_Register_482_1706e(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                );
            }
            rt::local!(scope, BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(scope, &raw mut (*this).basm_);
            let _scope = rt::guard(scope);
            let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope);
            BaselineAssembler::Move(&raw mut (*this).basm_, scratch, register_count / kLoopUnrollSize);
            // We enter the loop unconditionally, so make sure we need to loop at least
            // once.
            let mut loop_ = Label::new();
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut loop_);
            for _ in 0..kLoopUnrollSize {
                BaselineAssembler::baseline_Push_Register_Register_482_1706e(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                );
            }
            Assembler::decl_Register(BaselineAssembler::masm(&raw mut (*this).basm_) as *mut Assembler, scratch);
            Assembler::j_Label_ptr(
                BaselineAssembler::masm(&raw mut (*this).basm_) as *mut Assembler,
                greater,
                &raw mut loop_,
                Label::kFar,
            );
        }
    }

    pub unsafe fn VerifyFrameSize(this: *mut Self) {
        BaselineAssembler::baseline_Move_Register_Register_d40a7(&raw mut (*this).basm_, kScratchRegister, rsp);
        Assembler::addq_Register_Immediate(
            BaselineAssembler::masm(&raw mut (*this).basm_) as *mut Assembler,
            kScratchRegister,
            Immediate::new(RoundUp_i32(
                UnoptimizedFrameConstants::kFixedFrameSizeFromFp.wrapping_add(BytecodeArray::frame_size(
                    (*this).bytecode_.internal_op_arrow_const_e867b().op_arrow(),
                )),
                1,
            )),
        );
        Assembler::cmpq_Register_Register(
            BaselineAssembler::masm(&raw mut (*this).basm_) as *mut Assembler,
            kScratchRegister,
            rbp,
        );
    }
}
