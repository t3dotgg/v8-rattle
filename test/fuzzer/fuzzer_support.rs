// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/fuzzer-support.cc, test/fuzzer/fuzzer-support.h

use crate::imports::{setenv, stderr};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, ResourceConstraints};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, TracingController};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::algorithm::move_;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{check, fatal};
use crate::src::flags::flags::{FlagList, FlagValue, V8_FLAGS};
use crate::src::libplatform::default_platform::{new_default_platform, notify_isolate_shutdown, pump_message_loop};
use crate::test_::common::copies::lib::memory::make_unique_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerSupport {
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
    pub allocator: *mut ArrayBufferAllocator,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
}

impl FuzzerSupport {
    #[inline]
    pub unsafe fn get_isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

/// Use a lower max old generation size which is consistent across different
/// architectures.
pub const MAX_OLD_GENERATION_SIZE: usize = (512 * MB) as usize;

impl FuzzerSupport {
    pub unsafe fn construct(this: *mut Self, argc: *mut i32, argv: *mut *mut *mut i8) {
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        (*this).context = Global::<Context>::new();
        // Disable hard abort, which generates a trap instead of a proper abortion.
        // Traps by default do not cause libfuzzer to generate a crash file.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).hard_abort, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).fuzzing, true);
        // Allow changing flags in fuzzers.
        // TODO(12887): Refactor fuzzers to not change flags after initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        let use_default_trap_handler = true;
        if !V8::enable_web_assembly_trap_handler(use_default_trap_handler) {
            fatal!(c"Could not register trap handler");
        }
        setenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr(), c"SIGSEGV".as_ptr(), /* replace= */ 0);
        V8::set_flags_from_command_line(argc, *argv, true);
        let mut arg_idx: i32 = 1;
        'outer: while arg_idx < *argc {
            'next: {
                let arg = *(*argv).offset(arg_idx as isize) as *const i8;
                if *arg.add(0) as u8 != b'-' || *arg.add(1) as u8 != b'-' {
                    break 'next;
                }
                // Stop processing args at '--'.
                if *arg.add(2) == 0 {
                    break 'outer;
                }
                rt::fprintf(*stderr.p(), c"Unrecognized flag %s\n".as_ptr(), rt::va!(arg));
                // Move remaining flags down.
                move_::<*mut *mut i8, *mut *mut i8>(
                    (*argv).offset(arg_idx as isize).add(1),
                    (*argv).offset(*argc as isize),
                    (*argv).offset(arg_idx as isize),
                );
                *argc = (*argc).wrapping_sub(1);
                arg_idx = arg_idx.wrapping_sub(1);
            }
            arg_idx = arg_idx.wrapping_add(1);
        }
        FlagList::resolve_contradictions_when_fuzzing();
        check!(
            V8::initialize_icu_default_location(*(*argv).add(0), std::ptr::null::<i8>()),
            c"v8::V8::InitializeICUDefaultLocation((*argv)[0])"
        );
        V8::initialize_external_startup_data(*(*argv).add(0));
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        V8::initialize_platform((*this).platform.get());
        V8::initialize();
        (*this).allocator = ArrayBufferAllocator::new_default_allocator();
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = (*this).allocator;
        (*create_params).allow_atomics_wait = false;
        ResourceConstraints::set_max_old_generation_size_in_bytes(
            &raw mut (*create_params).constraints,
            MAX_OLD_GENERATION_SIZE,
        );
        (*this).isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            PersistentBase::<Context>::reset_with_isolate(
                &raw mut (*this).context.base,
                (*this).isolate,
                &Context::make(
                    (*this).isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            {
                while Self::pump_message_loop(this, MessageLoopBehavior::DoNotWait) {
                    // empty
                }
                let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
                PersistentBase::<Context>::reset(&raw mut (*this).context.base);
            }
            Isolate::low_memory_notification((*this).isolate);
        }
        notify_isolate_shutdown((*this).platform.get(), (*this).isolate);
        Isolate::dispose((*this).isolate);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        if !(*this).allocator.is_null() {
            ArrayBufferAllocator::delete((*this).allocator);
        }
        (*this).allocator = std::ptr::null_mut::<ArrayBufferAllocator>();
        V8::dispose();
        V8::dispose_platform();
        Global::<Context>::destroy(&raw mut (*this).context);
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
    }
}

rt::forward!(FuzzerSupport as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub static FUZZER_SUPPORT: rt::Global<unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>>> = rt::Global::zeroed();

pub unsafe fn start_fuzzer_support() {
    rt::at_exit!(FUZZER_SUPPORT.p());
}

impl FuzzerSupport {
    pub unsafe fn initialize_fuzzer_support(argc: *mut i32, argv: *mut *mut *mut i8) {
        unique_ptr::<Self, default_delete<Self>>::assign_move_unique_ptr(
            FUZZER_SUPPORT.p(),
            &mut rt::scoped(make_unique_i32(argc, argv)).0,
        );
    }

    pub unsafe fn get() -> *mut Self { (*FUZZER_SUPPORT.p()).get() }

    pub unsafe fn get_context(this: *mut Self) -> Local<Context> {
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        rt::object!(handle_scope = EscapableHandleScope::construct((*this).isolate));
        let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
        EscapableHandleScope::escape::<Context>(handle_scope, context)
    }

    pub unsafe fn pump_message_loop(this: *mut Self, behavior: MessageLoopBehavior) -> bool {
        pump_message_loop((*this).platform.get(), (*this).isolate, behavior)
    }
}
