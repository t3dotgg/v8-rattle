// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-interpreter-gen.cc

use crate::src::builtins::builtins::{Generate, InterpreterEntryTrampolineMode};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{ConvertReceiverMode, InterpreterPushArgsMode};

impl Generate {
    pub unsafe fn InterpreterEntryTrampoline(masm: *mut MacroAssembler) {
        Self::InterpreterEntryTrampoline_2(masm, InterpreterEntryTrampolineMode::Default);
    }

    pub unsafe fn InterpreterEntryTrampolineForProfiling(masm: *mut MacroAssembler) {
        Self::InterpreterEntryTrampoline_2(masm, InterpreterEntryTrampolineMode::ForProfiling);
    }

    pub unsafe fn InterpreterPushArgsThenCall(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenCallImpl(masm, ConvertReceiverMode::Any, InterpreterPushArgsMode::Other);
    }

    pub unsafe fn InterpreterPushUndefinedAndArgsThenCall(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenCallImpl(
            masm,
            ConvertReceiverMode::NullOrUndefined,
            InterpreterPushArgsMode::Other,
        );
    }

    pub unsafe fn InterpreterPushArgsThenCallWithFinalSpread(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenCallImpl(masm, ConvertReceiverMode::Any, InterpreterPushArgsMode::WithFinalSpread);
    }

    pub unsafe fn InterpreterPushArgsThenConstruct(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenConstructImpl(masm, InterpreterPushArgsMode::Other);
    }

    pub unsafe fn InterpreterPushArgsThenConstructWithFinalSpread(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenConstructImpl(masm, InterpreterPushArgsMode::WithFinalSpread);
    }

    pub unsafe fn InterpreterPushArgsThenConstructArrayFunction(masm: *mut MacroAssembler) {
        Self::InterpreterPushArgsThenConstructImpl(masm, InterpreterPushArgsMode::ArrayFunction);
    }
}
