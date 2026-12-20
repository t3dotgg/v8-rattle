// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline.cc

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::baseline::baseline_assembler::BaselineAssembler;
use crate::src::baseline::baseline_compiler::BaselineCompiler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::objects::tagged_impl::Print_1_usize;

pub unsafe fn CanCompileWithBaseline(isolate: *mut Isolate, shared: internal_Tagged_c3d49<SharedFunctionInfo>) -> bool {
    // Check that baseline compiler is enabled.
    if !(*v8_flags.p()).sparkplug.to_bool() {
        return false;
    }
    // Check that short builtin calls are enabled if needed.
    if (*v8_flags.p()).sparkplug_needs_short_builtins.to_bool() && !Isolate::is_short_builtin_calls_enabled(isolate) {
        return false;
    }
    // Check if we actually have bytecode.
    if !SharedFunctionInfo::HasBytecodeArray(shared.op_arrow()) {
        return false;
    }
    // Do not optimize when debugger needs to hook into every call.
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        return false;
    }
    let mut debug_info = SharedFunctionInfo::TryGetDebugInfo(shared.op_arrow(), isolate);
    if debug_info.__Cr_to_bool_const_b2e93() {
        // Functions with breakpoints have to stay interpreted.
        if DebugInfo::HasBreakInfo(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<DebugInfo>>::__Cr_value_f7c19(&raw mut debug_info))
                .op_arrow(),
        ) {
            return false;
        }
        // Functions with instrumented bytecode can't be baseline compiled since the
        // baseline code's bytecode array pointer is immutable.
        if DebugInfo::HasInstrumentedBytecodeArray(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<DebugInfo>>::__Cr_value_f7c19(&raw mut debug_info))
                .op_arrow(),
        ) {
            return false;
        }
    }
    // Do not baseline compile if function doesn't pass sparkplug_filter.
    if !SharedFunctionInfo::PassesFilter(shared.op_arrow(), (*v8_flags.p()).sparkplug_filter.to_i8_ptr()) {
        return false;
    }
    true
}

pub unsafe fn GenerateBaselineCode(
    isolate: *mut Isolate,
    shared: Handle<SharedFunctionInfo>,
) -> MaybeDirectHandle<Code> {
    let bytecode = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
        SharedFunctionInfo::GetBytecodeArray_Isolate(shared.internal_op_arrow_const_e867b().op_arrow(), isolate),
        isolate,
    );
    let local_isolate = Isolate::main_thread_local_isolate(isolate);
    rt::local!(compiler, BaselineCompiler);
    BaselineCompiler::ctor(compiler, local_isolate, shared, bytecode);
    let _compiler = rt::guard(compiler);
    BaselineCompiler::GenerateCode(compiler);
    let code = MaybeDirectHandle::<Code>::internal_new_T_271_1b3f5(BaselineCompiler::Build(compiler));
    if FlagValues::print_code.to_bool() && !code.is_null() {
        Print_1_usize(code.ToHandleChecked().internal_op_deref_const_6bcd5().base.base);
    }
    code
}

pub unsafe fn EmitReturnBaseline(masm: *mut MacroAssembler) { BaselineAssembler::EmitReturn(masm); }
