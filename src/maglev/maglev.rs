// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev.cc, src/maglev/maglev.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::utils::BytecodeOffset;

impl Maglev {
    /// TODO(v8:7700): This entry point is only used for testing. Consider
    /// removing it once BenchMaglev runtime functions are no longer useful.
    pub unsafe fn Compile(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> MaybeHandle<Code> {
        let mut info = MaglevCompilationInfo::New(isolate, function, osr_offset);
        let _info = rt::guard(&raw mut info);
        if !MaglevCompiler::Compile(Isolate::main_thread_local_isolate(isolate), info.get()) {
            return MaybeHandle::<Code>::new();
        }
        // TODO(olivf): Maybe return the BailoutReason too.
        MaglevCompiler::GenerateCode(isolate, info.get()).first
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maglev {
    pub _empty: u8,
}
