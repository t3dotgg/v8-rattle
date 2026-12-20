// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-interpreter-gen.cc

use crate::src::builtins::builtins::{Generate, builtins_interpreter_entry_trampoline_mode};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{convert_receiver_mode, interpreter_push_args_mode};

impl Generate {
    pub unsafe fn InterpreterEntryTrampoline(masm: *mut MacroAssembler) {
        Self::InterpreterEntryTrampoline_InterpreterEntryTrampolineMode(
            masm,
            builtins_interpreter_entry_trampoline_mode::kDefault,
        );
    }

    pub unsafe fn InterpreterEntryTrampolineForProfiling(masm: *mut MacroAssembler) {
        Self::InterpreterEntryTrampoline_InterpreterEntryTrampolineMode(
            masm,
            builtins_interpreter_entry_trampoline_mode::kForProfiling,
        );
    }

    pub unsafe fn InterpreterPushArgsThenCall(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenCallImpl(masm, convert_receiver_mode::kAny, interpreter_push_args_mode::kOther);
    }

    pub unsafe fn InterpreterPushUndefinedAndArgsThenCall(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenCallImpl(
            masm,
            convert_receiver_mode::kNullOrUndefined,
            interpreter_push_args_mode::kOther,
        );
    }

    pub unsafe fn InterpreterPushArgsThenCallWithFinalSpread(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenCallImpl(
            masm,
            convert_receiver_mode::kAny,
            interpreter_push_args_mode::kWithFinalSpread,
        );
    }

    pub unsafe fn InterpreterPushArgsThenConstruct(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenConstructImpl(masm, interpreter_push_args_mode::kOther);
    }

    pub unsafe fn InterpreterPushArgsThenConstructWithFinalSpread(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenConstructImpl(masm, interpreter_push_args_mode::kWithFinalSpread);
    }

    pub unsafe fn InterpreterPushArgsThenConstructArrayFunction(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenConstructImpl(masm, interpreter_push_args_mode::kArrayFunction);
    }
}
