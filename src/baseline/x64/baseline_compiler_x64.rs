// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-compiler-x64-inl.h

use crate::builtin_definitions::builtin;
use crate::src::baseline::baseline_assembler::BaselineAssembler;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::baseline::x64::baseline_assembler_x64::{PushHelper, ScratchRegisterScope};
use crate::src::codegen::assembler::BuiltinCallJumpMode;
use crate::src::codegen::interface_descriptors::BaselineOutOfLinePrologueDescriptor;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, INTERPRETER_ACCUMULATOR_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
    JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, JS_FUNCTION_REGISTER, RBP, RSP, Register, SCRATCH_REGISTER,
};
use crate::src::common::globals::MAX_INT;
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{Handle, handle_local_isolate};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedReadOnly};
use crate::src::roots::roots::ReadOnlyRoots;

/// A builtin call/jump mode that is used then short builtin calls feature is
/// not enabled.
pub const FALLBACK_BUILTIN_CALL_JUMP_MODE_FOR_BASELINE: BuiltinCallJumpMode = BuiltinCallJumpMode::Indirect;

impl BaselineCompiler {
    pub unsafe fn prologue(this: *mut Self) {
        let max_frame_size = BytecodeArray::max_frame_size((*this).bytecode.arrow().arrow());
        Self::call_builtin_4::<
            Register,
            Register,
            Register,
            i32,
            Register,
            Handle<BytecodeArray>,
            BaselineOutOfLinePrologueDescriptor,
            0,
            0,
            { BaselineOutOfLinePrologueDescriptor::NO_CONTEXT },
            { builtin::BaselineOutOfLinePrologue },
        >(
            this,
            CONTEXT_REGISTER,
            JS_FUNCTION_REGISTER,
            JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
            max_frame_size,
            JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER,
            (*this).bytecode,
        );
        Self::prologue_fill_frame(this);
    }

    pub unsafe fn prologue_fill_frame(this: *mut Self) {
        // Inlined register frame fill
        let new_target_or_generator_register =
            BytecodeArray::incoming_new_target_or_generator_register((*this).bytecode.arrow().arrow());
        if FlagValues::DEBUG_CODE.to_bool() {
            MacroAssembler::cmp_object(
                BaselineAssembler::masm(&raw mut (*this).basm),
                INTERPRETER_ACCUMULATOR_REGISTER,
                Handle::<Object>::from_handle::<ReadOnly<Undefined>>(handle_local_isolate::<
                    TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
                    ReadOnly<Undefined>,
                >(
                    ReadOnlyRoots::from_local_isolate((*this).local_isolate).undefined_value(),
                    (*this).local_isolate,
                )),
            );
        }
        let mut register_count = BytecodeArray::register_count((*this).bytecode.arrow().arrow());
        // Magic value
        let loop_unroll_size: i32 = 8;
        let new_target_index = new_target_or_generator_register.index();
        let has_new_target = new_target_index != MAX_INT;
        if has_new_target {
            for _ in 0..new_target_index {
                BaselineAssembler::push::<Register, PushHelper<Register>>(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                );
            }
            // Push new_target_or_generator.
            BaselineAssembler::push::<Register, PushHelper<Register>>(
                &raw mut (*this).basm,
                JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER,
            );
            register_count = register_count.wrapping_sub(new_target_index.wrapping_add(1));
        }
        if register_count < 2 * loop_unroll_size {
            // If the frame is small enough, just unroll the frame fill completely.
            for _ in 0..register_count {
                BaselineAssembler::push::<Register, PushHelper<Register>>(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                );
            }
        } else {
            // Extract the first few registers to round to the unroll size.
            let first_registers = register_count % loop_unroll_size;
            for _ in 0..first_registers {
                BaselineAssembler::push::<Register, PushHelper<Register>>(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                );
            }
            rt::object!(scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
            let scratch = ScratchRegisterScope::acquire_scratch(scope);
            BaselineAssembler::move_i32(&raw mut (*this).basm, scratch, register_count / loop_unroll_size);
            // We enter the loop unconditionally, so make sure we need to loop at least
            // once.
            let mut loop_ = Label::new();
            BaselineAssembler::bind(&raw mut (*this).basm, &raw mut loop_);
            for _ in 0..loop_unroll_size {
                BaselineAssembler::push::<Register, PushHelper<Register>>(
                    &raw mut (*this).basm,
                    INTERPRETER_ACCUMULATOR_REGISTER,
                );
            }
            Assembler::decl::<Register>(BaselineAssembler::masm(&raw mut (*this).basm) as *mut Assembler, scratch);
            Assembler::j(
                BaselineAssembler::masm(&raw mut (*this).basm) as *mut Assembler,
                Condition::Greater,
                &raw mut loop_,
                LabelDistance::Far,
            );
        }
    }

    pub unsafe fn verify_frame_size(this: *mut Self) {
        BaselineAssembler::move__2(&raw mut (*this).basm, SCRATCH_REGISTER, RSP);
        Assembler::addq::<Register, Immediate>(
            BaselineAssembler::masm(&raw mut (*this).basm) as *mut Assembler,
            SCRATCH_REGISTER,
            Immediate::new(round_up_x_i32(
                UnoptimizedFrameConstants::FIXED_FRAME_SIZE_FROM_FP
                    .wrapping_add(BytecodeArray::frame_size((*this).bytecode.arrow().arrow())),
                1,
            )),
        );
        Assembler::cmpq::<Register, Register>(
            BaselineAssembler::masm(&raw mut (*this).basm) as *mut Assembler,
            SCRATCH_REGISTER,
            RBP,
        );
    }
}
