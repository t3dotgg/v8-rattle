// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/thread-local-top.cc, src/execution/thread-local-top.h

use crate::include::v8_callbacks::AccessType;
use crate::include::v8_context::Context_BackupIncumbentScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{Internals, kNullAddress};
use crate::include::v8_isolate::Isolate_SuppressMicrotaskExecutionScope;
use crate::include::v8_unwinder::{IDLE, StateTag};
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_ThreadId_0};
use crate::opaque::Simulator;
use crate::src::api::api::CallDepthScope;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::init::bootstrapper::TryCallScope;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};

impl ThreadLocalTop {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).try_catch_handler_ = std::ptr::null_mut::<TryCatch>();
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).c_entry_fp_ = kNullAddress;
        (*this).c_function_ = kNullAddress;
        (*this).context_ = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new();
        (*this).last_entered_context_ = internal_Tagged_c3d49::<NativeContext, Tagged_HeapObject>::new();
        (*this).topmost_script_having_context_ = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new();
        __Cr_atomic_d82f7::<ThreadId, __atomic_base_ThreadId_0>::op_assign(
            &raw mut (*this).thread_id_,
            ThreadId::Invalid(),
        );
        (*this).pending_handler_entrypoint_ = kNullAddress;
        (*this).pending_handler_constant_pool_ = kNullAddress;
        (*this).pending_handler_fp_ = kNullAddress;
        (*this).pending_handler_sp_ = kNullAddress;
        (*this).num_frames_above_pending_handler_ = 0;
        (*this).last_api_entry_ = kNullAddress;
        (*this).pending_message_ = Tagged_Object::new();
        (*this).rethrowing_message_ = false as u8;
        (*this).handler_ = kNullAddress;
        (*this).simulator_ = std::ptr::null_mut::<Simulator>();
        (*this).js_entry_sp_ = kNullAddress;
        (*this).external_callback_scope_ = std::ptr::null_mut::<ExternalCallbackScope>();
        (*this).current_vm_state_ = IDLE;
        (*this).current_embedder_state_ = std::ptr::null_mut::<EmbedderState>();
        (*this).top_backup_incumbent_scope_ = std::ptr::null::<Context_BackupIncumbentScope>();
        (*this).failed_access_check_callback_ = None;
        (*this).central_stack_limit_ = kNullAddress;
        (*this).central_stack_sp_ = kNullAddress;
    }

    /// Initialize the thread data.
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate) {
        Self::Clear(this);
        (*this).isolate_ = isolate;
        __Cr_atomic_d82f7::<ThreadId, __atomic_base_ThreadId_0>::op_assign(
            &raw mut (*this).thread_id_,
            ThreadId::Current(),
        );
        (*this).is_on_central_stack_flag_ = true as u8;
    }

    pub unsafe fn Free(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalTop {
    // Group fields updated on every CEntry/CallApiCallback/CallApiGetter call
    // together. See MacroAssembler::EnterExitFram/LeaveExitFrame.
    // [ CEntry/CallApiCallback/CallApiGetter
    /// The frame pointer of the top c entry frame.
    pub c_entry_fp_: usize,
    /// C function that was called at c entry.
    pub c_function_: usize,
    pub context_: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    /// The "topmost script-having execution context" from the Web IDL spec
    /// (i.e. the context of the topmost user JavaScript code, see
    /// https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    /// if known or Context::kNoContext otherwise. It's guaranteed to be valid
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
    pub topmost_script_having_context_: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    /// We cache the last entered context of the HandleScopeImplementer here to
    /// have faster lookups in RunMicrotasks().
    pub last_entered_context_: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    /// This field is updated along with context_ on every operation triggered
    /// via V8 Api.
    pub last_api_entry_: usize,
    // ] CEntry/CallApiCallback/CallApiGetter fields.
    pub exception_: Tagged_Object,
    /// Communication channel between Isolate::FindHandler and the CEntry.
    pub pending_handler_context_: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    pub pending_handler_entrypoint_: usize,
    pub pending_handler_constant_pool_: usize,
    pub pending_handler_fp_: usize,
    pub pending_handler_sp_: usize,
    /// The top C++ try catch handler or nullptr if none are registered.
    ///
    /// This field is not guaranteed to hold an address that can be
    /// used for comparison with addresses into the JS stack. If such
    /// an address is needed, use try_catch_handler_address.
    pub try_catch_handler_: *mut TryCatch,
    /// These two fields are updated rarely (on every thread restore).
    pub isolate_: *mut Isolate,
    pub thread_id_: __Cr_atomic_d82f7<ThreadId, __atomic_base_ThreadId_0>,
    /// TODO(all): Combine into a bitfield.
    pub num_frames_above_pending_handler_: usize,
    /// Wasm Stack Switching: The central stack.
    /// If set, then we are currently executing code on the central stack.
    pub is_on_central_stack_flag_: u8,
    pub rethrowing_message_: u8,
    /// Communication channel between Isolate::Throw and message consumers.
    pub pending_message_: Tagged_Object,
    /// Try-blocks are chained through the stack.
    pub handler_: usize,
    /// Simulator field is always present to get predictable layout.
    pub simulator_: *mut Simulator,
    /// The stack pointer of the bottom JS entry frame.
    pub js_entry_sp_: usize,
    /// The external callback we're currently in.
    pub external_callback_scope_: *mut ExternalCallbackScope,
    pub current_vm_state_: StateTag,
    pub current_embedder_state_: *mut EmbedderState,
    /// The top entry of the v8::Context::BackupIncumbentScope stack.
    pub top_backup_incumbent_scope_: *const Context_BackupIncumbentScope,
    /// Call back function to report unsafe JS accesses.
    pub failed_access_check_callback_: Option<unsafe fn(usize, AccessType, usize)>,
    /// On switching from the central stack these fields are set
    /// to the central stack's SP and stack limit accordingly,
    /// to use for switching from secondary stacks.
    pub central_stack_sp_: usize,
    pub central_stack_limit_: usize,
}

impl ThreadLocalTop {
    /// TODO(all): This is not particularly beautiful. We should probably
    /// refactor this to really consist of just Addresses and 32-bit
    /// integer fields.
    pub const kSizeInBytes: u32 = (28 * kSystemPointerSize) as u32;

    /// Does early low-level initialization that does not depend on the
    /// isolate being present.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).context_ = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new();
        (*this).topmost_script_having_context_ = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new();
        (*this).last_entered_context_ = internal_Tagged_c3d49::<NativeContext, Tagged_HeapObject>::new();
        (*this).exception_ = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        (*this).pending_handler_context_ = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new();
        (*this).thread_id_ =
            __Cr_atomic_d82f7::<ThreadId, __atomic_base_ThreadId_0>::__Cr_new_T_e4ee5(ThreadId::Invalid());
        (*this).pending_message_ = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        Self::Clear(this);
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
    pub unsafe fn try_catch_handler_address(this: *mut Self) -> usize {
        if !(*this).try_catch_handler_.is_null() {
            return TryCatch::JSStackComparableAddressPrivate((*this).try_catch_handler_);
        }
        kNullAddress
    }

    /// Call depth represents nested v8 api calls. Instead of storing the nesting
    /// level as an integer, we store the stack height of the last API entry. This
    /// additional information is used when we decide whether to trigger a debug
    /// break at a function entry.
    #[inline]
    pub unsafe fn IncrementCallDepth_0_CallDepthScope_0(
        this: *mut Self,
        stack_allocated_scope: *mut CallDepthScope<false>,
    ) {
        (*stack_allocated_scope).previous_stack_height_ = (*this).last_api_entry_;
        (*this).last_api_entry_ = stack_allocated_scope as usize;
    }

    #[inline]
    pub unsafe fn IncrementCallDepth_1_CallDepthScope_1(
        this: *mut Self,
        stack_allocated_scope: *mut CallDepthScope<true>,
    ) {
        (*stack_allocated_scope).previous_stack_height_ = (*this).last_api_entry_;
        (*this).last_api_entry_ = stack_allocated_scope as usize;
        (*this).exception_ = Tagged_Object::new_usize(Internals::GetRoot(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            Internals::kTheHoleValueRootIndex,
        ));
    }

    #[inline]
    pub unsafe fn IncrementCallDepth_1_5d05(
        this: *mut Self,
        stack_allocated_scope: *mut Isolate_SuppressMicrotaskExecutionScope,
    ) {
        (*stack_allocated_scope).previous_stack_height_ = (*this).last_api_entry_;
        (*this).last_api_entry_ = stack_allocated_scope as usize;
        (*this).exception_ = Tagged_Object::new_usize(Internals::GetRoot(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            Internals::kTheHoleValueRootIndex,
        ));
    }

    #[inline]
    pub unsafe fn IncrementCallDepth_1_TryCallScope(this: *mut Self, stack_allocated_scope: *mut TryCallScope) {
        (*stack_allocated_scope).previous_stack_height_ = (*this).last_api_entry_;
        (*this).last_api_entry_ = stack_allocated_scope as usize;
        (*this).exception_ = Tagged_Object::new_usize(Internals::GetRoot(
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            Internals::kTheHoleValueRootIndex,
        ));
    }

    #[inline]
    pub unsafe fn DecrementCallDepth<const N: bool>(this: *mut Self, stack_allocated_scope: *mut CallDepthScope<N>) {
        (*this).last_api_entry_ = (*stack_allocated_scope).previous_stack_height_;
    }

    #[inline]
    pub unsafe fn DecrementCallDepth_SuppressMicrotaskExecutionScope(
        this: *mut Self,
        stack_allocated_scope: *mut Isolate_SuppressMicrotaskExecutionScope,
    ) {
        (*this).last_api_entry_ = (*stack_allocated_scope).previous_stack_height_;
    }

    #[inline]
    pub unsafe fn DecrementCallDepth_TryCallScope(this: *mut Self, stack_allocated_scope: *mut TryCallScope) {
        (*this).last_api_entry_ = (*stack_allocated_scope).previous_stack_height_;
    }

    #[inline]
    pub unsafe fn CallDepthIsZero(this: *const Self) -> bool { (*this).last_api_entry_ == kNullAddress }
}
