// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-compiler.cc
// What libv8.so has in another form than src/runtime/runtime_compiler.rs, or alone.

use super::*;

pub unsafe fn compile_optimized(
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    target_kind: CodeKind,
    isolate: *mut Isolate,
) {
    // Ensure that the tiering request is reset even if compilation fails.
    JSFunction::reset_tiering_requests(function.arrow().arrow().arrow(), isolate);
    // As a pre- and post-condition of compile_optimized, the function *must* be
    // compiled, i.e. the installed InstructionStream object must not be
    // compile_lazy.
    let is_compiled_scope = IsCompiledScope::with_shared(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    if !is_compiled_scope.is_compiled() {
        // This happens if the code is flushed while we still have an optimization
        // request pending (or if manually an optimization is requested on an
        // uncompiled function).
        // Instead of calling into Compiler::compile and having to do exception
        // handling here, we reset and return and thus tail-call into compile_lazy.
        JSFunction::reset_if_code_flushed(
            function.arrow().arrow().arrow(),
            isolate,
            &mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0,
        );
        return;
    }
    if matches!(mode, ConcurrencyMode::Concurrent) {
        // No need to start another compile job.
        if JSFunction::tiering_in_progress(function.arrow().arrow().arrow())
            || ge_code_kind(
                &JSFunction::get_active_tier(
                    function.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
                &raw const target_kind,
            )
        {
            JSFunction::set_interrupt_budget(
                function.arrow().arrow().arrow(),
                isolate,
                BudgetModification::Raise,
                optional::<CodeKind>::new_code_kind(),
            );
            return;
        }
    }
    // Concurrent optimization runs on another thread, thus no additional gap.
    let gap: i32 = if is_concurrent(mode) { 0 } else { STACK_SPACE_REQUIRED_FOR_COMPILATION * KB };
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, gap as usize) {
        return;
    }
    Compiler::compile_optimized(isolate, function, mode, target_kind);
}
