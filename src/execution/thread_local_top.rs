// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/thread-local-top.cc, src/execution/thread-local-top.h

use crate::include::v8_context::BackupIncumbentScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{Internals, NULL_ADDRESS};
use crate::include::v8_isolate::SuppressMicrotaskExecutionScope;
use crate::include::v8_unwinder::StateTag;
use crate::lib::atomic::AtomicThreadId;
use crate::opaque::Simulator;
use crate::src::api::api::CallDepthScope;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::init::bootstrapper::TryCallScope;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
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
    pub try_catch_handler: Ptr<TryCatch>,
    /// These two fields are updated rarely (on every thread restore).
    pub isolate: Ptr<Isolate>,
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
    pub simulator: Ptr<Simulator>,
    /// The stack pointer of the bottom JS entry frame.
    pub js_entry_sp: usize,
    /// The external callback we're currently in.
    pub external_callback_scope: Ptr<ExternalCallbackScope>,
    pub current_vm_state: StateTag,
    pub current_embedder_state: Ptr<EmbedderState>,
    /// The top entry of the v8::Context::BackupIncumbentScope stack.
    pub top_backup_incumbent_scope: Ptr<BackupIncumbentScope>,
    /// Call back function to report unsafe JS accesses.
    pub failed_access_check_callback: Option<unsafe fn(usize, u32, usize)>,
    /// On switching from the central stack these fields are set
    /// to the central stack's SP and stack limit accordingly,
    /// to use for switching from secondary stacks.
    pub central_stack_sp: usize,
    pub central_stack_limit: usize,
}

impl ThreadLocalTop {
    /// TODO(all): This is not particularly beautiful. We should probably
    /// refactor this to really consist of just Addresses and 32-bit
    /// integer fields.
    pub const SIZE_IN_BYTES: u32 = (28 * SYSTEM_POINTER_SIZE) as u32;

    /// Does early low-level initialization that does not depend on the
    /// isolate being present.
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().context = <Tagged<Context>>::new();
        self.m().topmost_script_having_context = <Tagged<Context>>::new();
        self.m().last_entered_context = <Tagged<NativeContext>>::new();
        self.m().exception = TaggedObject::from_tagged_impl(Smi::zero().base);
        self.m().pending_handler_context = <Tagged<Context>>::new();
        self.m().thread_id = AtomicThreadId::from_value(ThreadId::invalid());
        self.m().pending_message = TaggedObject::from_tagged_impl(Smi::zero().base);
        self.clear();
    }

    /// Get the address of the top C++ try catch handler or nullptr if
    /// none are registered.
    ///
    /// This method always returns an address that can be compared to
    /// pointers into the JavaScript stack.  When running on actual
    /// hardware, try_catch_handler_address and TryCatchHandler return
    /// the same pointer.  When running on a simulator with a separate JS
    /// stack, try_catch_handler_address returns a JS stack address that
    /// corresponds to the place on the JS stack where the C++ handler
    /// would have been if the stack were not separate.
    #[inline]
    pub unsafe fn try_catch_handler_address(&self) -> usize {
        if !self.try_catch_handler.is_null() {
            return self.try_catch_handler.js_stack_comparable_address_private();
        }
        NULL_ADDRESS
    }

    /// Call depth represents nested v8 api calls. Instead of storing the nesting
    /// level as an integer, we store the stack height of the last API entry. This
    /// additional information is used when we decide whether to trigger a debug
    /// break at a function entry.
    #[inline]
    pub unsafe fn increment_call_depth_call_depth_scope_no_clear_exception(
        &self,
        stack_allocated_scope: Ptr<CallDepthScope<false>>,
    ) {
        stack_allocated_scope.m().previous_stack_height = self.last_api_entry;
        self.m().last_api_entry = stack_allocated_scope.raw() as usize;
    }

    #[inline]
    pub unsafe fn increment_call_depth_call_depth_scope_clear_exception(
        &self,
        stack_allocated_scope: Ptr<CallDepthScope<true>>,
    ) {
        stack_allocated_scope.m().previous_stack_height = self.last_api_entry;
        self.m().last_api_entry = stack_allocated_scope.raw() as usize;
        self.m().exception =
            TaggedObject::with_usize(Internals::get_root(self.isolate.cast(), Internals::THE_HOLE_VALUE_ROOT_INDEX));
    }

    #[inline]
    pub unsafe fn increment_call_depth_suppress_microtask_execution_scope(
        &self,
        stack_allocated_scope: Ptr<SuppressMicrotaskExecutionScope>,
    ) {
        stack_allocated_scope.m().previous_stack_height = self.last_api_entry;
        self.m().last_api_entry = stack_allocated_scope.raw() as usize;
        self.m().exception =
            TaggedObject::with_usize(Internals::get_root(self.isolate.cast(), Internals::THE_HOLE_VALUE_ROOT_INDEX));
    }

    #[inline]
    pub unsafe fn increment_call_depth_try_call_scope(&self, stack_allocated_scope: Ptr<TryCallScope>) {
        stack_allocated_scope.m().previous_stack_height = self.last_api_entry;
        self.m().last_api_entry = stack_allocated_scope.raw() as usize;
        self.m().exception =
            TaggedObject::with_usize(Internals::get_root(self.isolate.cast(), Internals::THE_HOLE_VALUE_ROOT_INDEX));
    }

    #[inline]
    pub unsafe fn decrement_call_depth<const N: bool>(&self, stack_allocated_scope: Ptr<CallDepthScope<N>>) {
        self.m().last_api_entry = stack_allocated_scope.previous_stack_height;
    }

    #[inline]
    pub unsafe fn decrement_call_depth_suppress_microtask_execution_scope(
        &self,
        stack_allocated_scope: Ptr<SuppressMicrotaskExecutionScope>,
    ) {
        self.m().last_api_entry = stack_allocated_scope.previous_stack_height;
    }

    #[inline]
    pub unsafe fn decrement_call_depth_try_call_scope(&self, stack_allocated_scope: Ptr<TryCallScope>) {
        self.m().last_api_entry = stack_allocated_scope.previous_stack_height;
    }

    #[inline]
    pub unsafe fn call_depth_is_zero(&self) -> bool { self.last_api_entry == NULL_ADDRESS }
}

const _: () = assert!(ThreadLocalTop::SIZE_IN_BYTES as usize == size_of::<ThreadLocalTop>());

impl ThreadLocalTop {
    pub unsafe fn clear(&self) {
        self.m().try_catch_handler = Ptr::null();
        self.m().isolate = Ptr::null();
        self.m().c_entry_fp = NULL_ADDRESS;
        self.m().c_function = NULL_ADDRESS;
        self.m().context = <Tagged<Context>>::new();
        self.m().last_entered_context = <Tagged<NativeContext>>::new();
        self.m().topmost_script_having_context = <Tagged<Context>>::new();
        self.thread_id.assign(ThreadId::invalid());
        self.m().pending_handler_entrypoint = NULL_ADDRESS;
        self.m().pending_handler_constant_pool = NULL_ADDRESS;
        self.m().pending_handler_fp = NULL_ADDRESS;
        self.m().pending_handler_sp = NULL_ADDRESS;
        self.m().num_frames_above_pending_handler = 0;
        self.m().last_api_entry = NULL_ADDRESS;
        self.m().pending_message = TaggedObject::new();
        self.m().rethrowing_message = false as u8;
        self.m().handler = NULL_ADDRESS;
        self.m().simulator = Ptr::null();
        self.m().js_entry_sp = NULL_ADDRESS;
        self.m().external_callback_scope = Ptr::null();
        self.m().current_vm_state = StateTag::IDLE;
        self.m().current_embedder_state = Ptr::null();
        self.m().top_backup_incumbent_scope = Ptr::null();
        self.m().failed_access_check_callback = None;
        self.m().central_stack_limit = NULL_ADDRESS;
        self.m().central_stack_sp = NULL_ADDRESS;
    }

    /// Initialize the thread data.
    pub unsafe fn initialize(&self, isolate: Ptr<Isolate>) {
        self.clear();
        self.m().isolate = isolate;
        self.thread_id.assign(ThreadId::current());
        self.m().is_on_central_stack_flag = true as u8;
    }

    pub unsafe fn free(&self) {}
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/thread_local_top.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
