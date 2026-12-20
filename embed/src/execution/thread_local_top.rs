// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/thread-local-top.cc, src/execution/thread-local-top.h
// What libv8.so has in another form than src/execution/thread_local_top.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalTop {
    // Group fields updated on every CEntry/CallApiCallback/CallApiGetter call
    // together. See MacroAssembler::EnterExitFram/LeaveExitFrame.
    // [ CEntry/CallApiCallback/CallApiGetter
    /// The frame pointer of the top c entry frame.
    pub c_entry_fp: usize,
    /// C function that was called at c entry.
    pub c_function: usize,
    pub context: Tagged<Context>,
    /// The "topmost script-having execution context" from the Web IDL spec
    /// (i.e. the context of the topmost user JavaScript code, see
    /// https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    /// if known or Context::NO_CONTEXT otherwise. It's guaranteed to be valid
    /// only when read from within Api function callback or Api getter/setter
    /// callbacks. The caller context is set to the current context from generated
    /// code/builtins right before calling the Api callback when it's guaraneed
    /// that current context belongs to user JavaScript code:
    ///  - when an Api getter/setter function callback is called by IC system
    ///    from interpreter or baseline code,
    ///  - when an Api callback is called from optimized code (Maglev or TurboFan).
    ///
    /// Once the caller context value becomes outdated it's reset to kNoContext
    /// in order to enforce the slow mechanism involving stack iteration.
    /// This happens in the following cases:
    ///  - when an Api function is called as a regular JSFunction (it's not worth
    ///    the efforts of properly propagating the topmost user script-having
    ///    context through a potential sequence of builtin function calls),
    ///  - when execution crosses C++ to JS boundary (Execution::Call*/New),
    ///  - when execution crosses JS to Wasm boundary or Wasm to JS bounary
    ///    (it's not worth the efforts of propagating the caller context
    ///    through Wasm, especially with Wasm stack switching),
    ///  - when an optimized function is deoptimized (for simplicity),
    ///  - after stack unwinding because of thrown exception.
    ///
    /// GC treats this value as a weak reference and resets it back to kNoContext
    /// if the context dies.
    pub topmost_script_having_context: Tagged<Context>,
    /// We cache the last entered context of the HandleScopeImplementer here to
    /// have faster lookups in run_microtasks().
    pub last_entered_context: Tagged<NativeContext>,
    /// This field is updated along with context on every operation triggered
    /// via V8 Api.
    pub last_api_entry: usize,
    // ] CEntry/CallApiCallback/CallApiGetter fields.
    pub exception: TaggedObject,
    /// Communication channel between Isolate::FindHandler and the c_entry.
    pub pending_handler_context: Tagged<Context>,
    pub pending_handler_entrypoint: usize,
    pub pending_handler_constant_pool: usize,
    pub pending_handler_fp: usize,
    pub pending_handler_sp: usize,
    /// The top C++ try catch handler or nullptr if none are registered.
    ///
    /// This field is not guaranteed to hold an address that can be
    /// used for comparison with addresses into the JS stack. If such
    /// an address is needed, use try_catch_handler_address.
    pub try_catch_handler: *mut TryCatch,
    /// These two fields are updated rarely (on every thread restore).
    pub isolate: *mut Isolate,
    pub thread_id: AtomicThreadId,
    /// TODO(all): Combine into a bitfield.
    pub num_frames_above_pending_handler: usize,
    /// Wasm Stack Switching: The central stack.
    /// If set, then we are currently executing code on the central stack.
    pub is_on_central_stack_flag: u8,
    pub rethrowing_message: u8,
    /// Communication channel between Isolate::Throw and message consumers.
    pub pending_message: TaggedObject,
    /// Try-blocks are chained through the stack.
    pub handler: usize,
    /// Simulator field is always present to get predictable layout.
    pub simulator: *mut Simulator,
    /// The stack pointer of the bottom JS entry frame.
    pub js_entry_sp: usize,
    /// The external callback we're currently in.
    pub external_callback_scope: *mut ExternalCallbackScope,
    pub current_vm_state: StateTag,
    pub current_embedder_state: *mut EmbedderState,
    /// The top entry of the v8::Context::BackupIncumbentScope stack.
    pub top_backup_incumbent_scope: *const BackupIncumbentScope,
    /// Call back function to report unsafe JS accesses.
    pub failed_access_check_callback: Option<unsafe extern "C" fn(usize, u32, usize)>,
    /// On switching from the central stack these fields are set
    /// to the central stack's SP and stack limit accordingly,
    /// to use for switching from secondary stacks.
    pub central_stack_sp: usize,
    pub central_stack_limit: usize,
}
