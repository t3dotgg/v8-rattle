// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev.cc, src/maglev/maglev.h

use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::utils::BytecodeOffset;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maglev {
    pub _empty: u8,
}

impl Maglev {
    /// TODO(v8:7700): This entry point is only used for testing. Consider
    /// removing it once BenchMaglev runtime functions are no longer useful.
    pub unsafe fn compile(
        isolate: Ptr<Isolate>,
        function: Handle_2<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> MaybeHandle<Code> {
        // DCHECK(v8_flags.maglev);
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(isolate, function, osr_offset));
        if !MaglevCompiler::compile(isolate.main_thread_local_isolate(), info.get()) {
            return MaybeHandle::new();
        }
        // TODO(olivf): Maybe return the BailoutReason too.
        MaglevCompiler::generate_code(isolate, info.get()).first
    }
}
