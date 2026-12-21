// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// This file implements the Turbofan API when TF is enabled.
// See also v8_enable_turbofan in BUILD.gn.
//
// From src/compiler/turbofan-enabled.cc

use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turbofan::IsScriptAvailable;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::utils::BytecodeOffset;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn new_compilation_job(
    isolate: Ptr<Isolate>,
    function: Handle_2<JSFunction>,
    has_script: IsScriptAvailable,
    osr_offset: BytecodeOffset,
) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
    Pipeline::new_compilation_job(
        isolate,
        function,
        CodeKind::TURBOFAN_JS,
        matches!(has_script, IsScriptAvailable::Yes),
        osr_offset,
    )
}
