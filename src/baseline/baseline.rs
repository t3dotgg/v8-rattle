// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline.cc

use crate::lib::optional::optional;
use crate::src::baseline::baseline_assembler::BaselineAssembler;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::print;

pub unsafe fn can_compile_with_baseline(isolate: *mut Isolate, shared: Tagged<SharedFunctionInfo>) -> bool {
    // Check that baseline compiler is enabled.
    if !(*V8_FLAGS.p()).sparkplug.to_bool() {
        return false;
    }
    // Check that short builtin calls are enabled if needed.
    if (*V8_FLAGS.p()).sparkplug_needs_short_builtins.to_bool() && !Isolate::is_short_builtin_calls_enabled(isolate) {
        return false;
    }
    // Check if we actually have bytecode.
    if !SharedFunctionInfo::has_bytecode_array(shared.arrow()) {
        return false;
    }
    // Do not optimize when debugger needs to hook into every call.
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        return false;
    }
    let mut debug_info = SharedFunctionInfo::try_get_debug_info(shared.arrow(), isolate);
    if debug_info.to_bool() {
        // Functions with breakpoints have to stay interpreted.
        if DebugInfo::has_break_info((*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow()) {
            return false;
        }
        // Functions with instrumented bytecode can't be baseline compiled since the
        // baseline code's bytecode array pointer is immutable.
        if DebugInfo::has_instrumented_bytecode_array(
            (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
        ) {
            return false;
        }
    }
    // Do not baseline compile if function doesn't pass sparkplug_filter.
    if !SharedFunctionInfo::passes_filter(shared.arrow(), (*V8_FLAGS.p()).sparkplug_filter.to_str()) {
        return false;
    }
    true
}

pub unsafe fn generate_baseline_code(
    isolate: *mut Isolate,
    shared: Handle<SharedFunctionInfo>,
) -> MaybeDirectHandle<Code> {
    let bytecode = Handle::<BytecodeArray>::with_object(
        SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow(), isolate),
        isolate,
    );
    let local_isolate = Isolate::main_thread_local_isolate(isolate);
    rt::object!(compiler = BaselineCompiler::construct(local_isolate, shared, bytecode));
    BaselineCompiler::generate_code(compiler);
    let code = MaybeDirectHandle::<Code>::from_maybe_handle(BaselineCompiler::build(compiler));
    if FlagValues::PRINT_CODE.to_bool() && !code.is_null() {
        print(code.to_handle_checked().deref().base.base);
    }
    code
}

pub unsafe fn emit_return_baseline(masm: *mut MacroAssembler) { BaselineAssembler::emit_return(masm); }
