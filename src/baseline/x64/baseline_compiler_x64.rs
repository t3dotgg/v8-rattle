// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-compiler-x64-inl.h

use crate::builtin_definitions::builtin;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::baseline::x64::baseline_assembler_x64::{PushHelper, ScratchRegisterScope};
use crate::src::codegen::assembler::BuiltinCallJumpMode;
use crate::src::codegen::interface_descriptors::BaselineOutOfLinePrologueDescriptor;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, INTERPRETER_ACCUMULATOR_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
    JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, JS_FUNCTION_REGISTER, RBP, RSP, Register, SCRATCH_REGISTER,
};
use crate::src::common::globals::MAX_INT;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{Handle, handle_local_isolate};
use crate::src::objects::objects::Object;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// A builtin call/jump mode that is used then short builtin calls feature is
/// not enabled.
pub const FALLBACK_BUILTIN_CALL_JUMP_MODE_FOR_BASELINE: BuiltinCallJumpMode = BuiltinCallJumpMode::Indirect;

impl BaselineCompiler {
    pub unsafe fn prologue(&self) {
        // DCHECK_EQ(JS_FUNCTION_REGISTER, JAVA_SCRIPT_CALL_TARGET_REGISTER);
        let max_frame_size = self.bytecode.max_frame_size();
        self.call_builtin_with_6_args::<{ builtin::BaselineOutOfLinePrologue }, _, _, _, _, _, _, BaselineOutOfLinePrologueDescriptor, 1, 5, (), (), _, { BaselineOutOfLinePrologueDescriptor::NO_CONTEXT }>(CONTEXT_REGISTER, JS_FUNCTION_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER, max_frame_size, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, self.bytecode);
        self.prologue_fill_frame();
    }

    pub unsafe fn prologue_fill_frame(&self) {
        // Inlined register frame fill
        let new_target_or_generator_register = self.bytecode.incoming_new_target_or_generator_register();
        if FlagValues::DEBUG_CODE.to_value() {
            self.basm.masm().cmp_object(
                INTERPRETER_ACCUMULATOR_REGISTER,
                Handle::<Object>::from_handle_undefined_read_only(handle_local_isolate(
                    ReadOnlyRoots::from_local_isolate(self.local_isolate).undefined_value(),
                    self.local_isolate,
                )),
            );
        }
        let mut register_count = self.bytecode.register_count();
        // Magic value
        let loop_unroll_size: i32 = 8;
        let new_target_index = new_target_or_generator_register.index();
        let has_new_target = new_target_index != MAX_INT;
        if has_new_target {
            rt::dcheck!(new_target_index <= register_count);
            for _ in 0..new_target_index {
                self.basm.push::<_, PushHelper<Register>>(INTERPRETER_ACCUMULATOR_REGISTER);
            }
            // Push new_target_or_generator.
            self.basm.push::<_, PushHelper<Register>>(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            register_count = register_count.wrapping_sub(new_target_index.wrapping_add(1));
        }
        if register_count < 2 * loop_unroll_size {
            // If the frame is small enough, just unroll the frame fill completely.
            for _ in 0..register_count {
                self.basm.push::<_, PushHelper<Register>>(INTERPRETER_ACCUMULATOR_REGISTER);
            }
        } else {
            // Extract the first few registers to round to the unroll size.
            let first_registers = register_count % loop_unroll_size;
            for _ in 0..first_registers {
                self.basm.push::<_, PushHelper<Register>>(INTERPRETER_ACCUMULATOR_REGISTER);
            }
            rt::object!(scope = ScratchRegisterScope::construct(self.basm.p()));
            let scratch = scope.acquire_scratch();
            self.basm.move_i32(scratch, register_count / loop_unroll_size);
            // We enter the loop unconditionally, so make sure we need to loop at least
            // once.
            rt::dcheck!(register_count / loop_unroll_size > 0);
            let mut loop_ = Label::new();
            self.basm.bind(loop_.p());
            for _ in 0..loop_unroll_size {
                self.basm.push::<_, PushHelper<Register>>(INTERPRETER_ACCUMULATOR_REGISTER);
            }
            self.basm.masm().decl::<Register>(scratch);
            self.basm.masm().j(Condition::Greater, loop_.p(), LabelDistance::Far);
        }
    }

    pub unsafe fn verify_frame_size(&self) {
        self.basm.move__2(SCRATCH_REGISTER, RSP);
        self.basm.masm().addq::<Register, Immediate>(
            SCRATCH_REGISTER,
            Immediate::new(round_up_value_i32(
                UnoptimizedFrameConstants::FIXED_FRAME_SIZE_FROM_FP.wrapping_add(self.bytecode.frame_size()),
                1,
            )),
        );
        Assembler::cmpq::<Register, Register>(&*self.basm.masm(), SCRATCH_REGISTER, RBP);
    }
}
