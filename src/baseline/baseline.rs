// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline.cc

use crate::src::baseline::baseline_assembler::BaselineAssembler;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::print;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn can_compile_with_baseline(isolate: Ptr<Isolate>, shared: Tagged<SharedFunctionInfo>) -> bool {
    // Check that baseline compiler is enabled.
    if !V8_FLAGS.sparkplug.to_value() {
        return false;
    }
    // Check that short builtin calls are enabled if needed.
    if V8_FLAGS.sparkplug_needs_short_builtins.to_value() && !isolate.is_short_builtin_calls_enabled() {
        return false;
    }
    // Check if we actually have bytecode.
    if !shared.has_bytecode_array() {
        return false;
    }
    // Do not optimize when debugger needs to hook into every call.
    if isolate.debug().needs_check_on_function_call() {
        return false;
    }
    let debug_info = shared.try_get_debug_info(isolate);
    if debug_info.to_bool() {
        // Functions with breakpoints have to stay interpreted.
        if debug_info.value_mut().has_break_info() {
            return false;
        }
        // Functions with instrumented bytecode can't be baseline compiled since the
        // baseline code's bytecode array pointer is immutable.
        if debug_info.value_mut().has_instrumented_bytecode_array() {
            return false;
        }
    }
    // Do not baseline compile if function doesn't pass sparkplug_filter.
    if !shared.passes_filter(V8_FLAGS.sparkplug_filter.to_value()) {
        return false;
    }
    true
}

pub unsafe fn generate_baseline_code(
    isolate: Ptr<Isolate>,
    shared: Handle_2<SharedFunctionInfo>,
) -> MaybeDirectHandle<Code> {
    let bytecode = Handle_2::with_object(shared.get_bytecode_array_isolate(isolate), isolate);
    let local_isolate = isolate.main_thread_local_isolate();
    rt::object!(compiler = BaselineCompiler::construct(local_isolate, shared, bytecode));
    compiler.generate_code();
    let code = MaybeDirectHandle::from_maybe_handle(compiler.build());
    if FlagValues::PRINT_CODE.to_value() && !code.is_null() {
        print(code.to_handle_checked().deref().base.base);
    }
    code
}

pub unsafe fn emit_return_baseline(masm: Ptr<MacroAssembler>) { BaselineAssembler::emit_return(masm); }
