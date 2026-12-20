// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// This file implements the Turbofan API when TF is enabled.
// See also v8_enable_turbofan in BUILD.gn.
//
// From src/compiler/turbofan-enabled.cc

use crate::lib::__memory::unique_ptr::unique_ptr_TurbofanCompilationJob;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turbofan::{IsScriptAvailable, is_script_available};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::utils::BytecodeOffset;

pub unsafe fn NewCompilationJob(
    isolate: *mut Isolate,
    function: Handle<JSFunction>,
    has_script: IsScriptAvailable,
    osr_offset: BytecodeOffset,
) -> unique_ptr_TurbofanCompilationJob {
    Pipeline::NewCompilationJob(
        isolate,
        function,
        code_kind::TURBOFAN_JS,
        has_script == is_script_available::kYes,
        osr_offset,
    )
}
