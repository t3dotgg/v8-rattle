// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-interpreter-gen.cc

use crate::src::builtins::builtins::{Generate, InterpreterEntryTrampolineMode};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{ConvertReceiverMode, InterpreterPushArgsMode};
use rt::{Place as _, Ptr, Text as _};

impl Generate {
    pub unsafe fn InterpreterEntryTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterEntryTrampoline_2(masm.raw(), InterpreterEntryTrampolineMode::Default);
    }

    pub unsafe fn InterpreterEntryTrampolineForProfiling(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterEntryTrampoline_2(masm.raw(), InterpreterEntryTrampolineMode::ForProfiling);
    }

    pub unsafe fn InterpreterPushArgsThenCall(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterPushArgsThenCallImpl(masm.raw(), ConvertReceiverMode::Any, InterpreterPushArgsMode::Other);
    }

    pub unsafe fn InterpreterPushUndefinedAndArgsThenCall(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterPushArgsThenCallImpl(
            masm.raw(),
            ConvertReceiverMode::NullOrUndefined,
            InterpreterPushArgsMode::Other,
        );
    }

    pub unsafe fn InterpreterPushArgsThenCallWithFinalSpread(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterPushArgsThenCallImpl(
            masm.raw(),
            ConvertReceiverMode::Any,
            InterpreterPushArgsMode::WithFinalSpread,
        );
    }

    pub unsafe fn InterpreterPushArgsThenConstruct(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterPushArgsThenConstructImpl(masm.raw(), InterpreterPushArgsMode::Other);
    }

    pub unsafe fn InterpreterPushArgsThenConstructWithFinalSpread(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterPushArgsThenConstructImpl(masm.raw(), InterpreterPushArgsMode::WithFinalSpread);
    }

    pub unsafe fn InterpreterPushArgsThenConstructArrayFunction(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::InterpreterPushArgsThenConstructImpl(masm.raw(), InterpreterPushArgsMode::ArrayFunction);
    }
}
