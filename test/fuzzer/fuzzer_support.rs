// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/fuzzer-support.cc, test/fuzzer/fuzzer-support.h

use crate::imports::{setenv, stderr};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::Context;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Platform;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::algorithm::move_;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{check, fatal};
use crate::src::flags::flags::{FlagList, V8_FLAGS};
use crate::src::libplatform::default_platform::{new_default_platform, notify_isolate_shutdown, pump_message_loop};
use crate::test_::common::copies::lib::memory::make_unique_i32;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerSupport {
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
    pub allocator: Ptr<ArrayBufferAllocator>,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
}

impl FuzzerSupport {
    #[inline]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }
}

/// Use a lower max old generation size which is consistent across different
/// architectures.
pub const MAX_OLD_GENERATION_SIZE: usize = (512 * MB) as usize;

impl FuzzerSupport {
    pub unsafe fn construct(&self, argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) {
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.m().context = Global::<Context>::new();
        // Disable hard abort, which generates a trap instead of a proper abortion.
        // Traps by default do not cause libfuzzer to generate a crash file.
        V8_FLAGS.hard_abort.set(false);
        V8_FLAGS.expose_gc.set(true);
        V8_FLAGS.fuzzing.set(true);
        // Allow changing flags in fuzzers.
        // TODO(12887): Refactor fuzzers to not change flags after initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        let use_default_trap_handler = true;
        if !V8::enable_web_assembly_trap_handler(use_default_trap_handler) {
            fatal!(c"Could not register trap handler");
        }
        setenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr(), c"SIGSEGV".as_ptr(), /* replace= */ 0);
        V8::set_flags_from_command_line(argc, *argv, true);
        let mut arg_idx: i32 = 1;
        'outer: while arg_idx < *argc {
            'next: {
                let arg = *(*argv).offset(arg_idx as isize);
                if *arg.add(0) as u8 != b'-' || *arg.add(1) as u8 != b'-' {
                    break 'next;
                }
                // Stop processing args at '--'.
                if *arg.add(2) == 0 {
                    break 'outer;
                }
                rt::fprintf(*stderr.p(), c"Unrecognized flag %s\n".p(), rt::va!(arg));
                // Move remaining flags down.
                move_(
                    (*argv).offset(arg_idx as isize).add(1),
                    (*argv).offset(*argc as isize),
                    (*argv).offset(arg_idx as isize),
                );
                *argc.m() = (*argc).wrapping_sub(1);
                arg_idx = arg_idx.wrapping_sub(1);
            }
            arg_idx = arg_idx.wrapping_add(1);
        }
        FlagList::resolve_contradictions_when_fuzzing();
        check!(
            V8::initialize_icu_default_location(*(*argv).add(0), Ptr::null()),
            c"v8::V8::InitializeICUDefaultLocation((*argv)[0])"
        );
        V8::initialize_external_startup_data(*(*argv).add(0));
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        V8::initialize_platform(self.platform.get());
        V8::initialize();
        self.m().allocator = ArrayBufferAllocator::new_default_allocator();
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.allocator;
        create_params.m().allow_atomics_wait = false;
        create_params.constraints.set_max_old_generation_size_in_bytes(MAX_OLD_GENERATION_SIZE);
        self.m().isolate = Isolate::make(create_params);
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        self.context.reset_with_isolate(
            self.isolate,
            Ptr::to(&mut Context::make(
                self.isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            )),
        );
    }

    pub unsafe fn destroy(&self) {
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            {
                while self.pump_message_loop(MessageLoopBehavior::DoNotWait) {
                    // empty
                }
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
                self.context.reset();
            }
            self.isolate.low_memory_notification();
        }
        notify_isolate_shutdown(self.platform.get(), self.isolate);
        self.isolate.dispose();
        self.m().isolate = Ptr::null();
        if !self.allocator.is_null() {
            self.allocator.delete();
        }
        self.m().allocator = Ptr::null();
        V8::dispose();
        V8::dispose_platform();
        self.context.destroy();
        self.platform.destroy::<(), (), (), ()>();
    }
}

pub static FUZZER_SUPPORT: rt::Global<unique_ptr<FuzzerSupport, default_delete<FuzzerSupport>>> = rt::Global::zeroed();

pub unsafe fn start_fuzzer_support() {
    rt::at_exit!(FUZZER_SUPPORT.p());
}

impl FuzzerSupport {
    pub unsafe fn initialize_fuzzer_support(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) {
        // DCHECK_NULL(FuzzerSupport::fuzzer_support);
        FUZZER_SUPPORT.p().assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_i32(argc, argv)).0));
    }

    // DCHECK_NOT_NULL(FuzzerSupport::fuzzer_support);
    pub unsafe fn get() -> Ptr<Self> { FUZZER_SUPPORT.p().get() }

    pub unsafe fn get_context(&self) -> Local<Context> {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        rt::object!(handle_scope = EscapableHandleScope::construct(self.isolate));
        let context = Local::make_persistent_base(self.isolate, self.context.base.p());
        handle_scope.escape(context)
    }

    pub unsafe fn pump_message_loop(&self, behavior: MessageLoopBehavior) -> bool {
        pump_message_loop(self.platform.get(), self.isolate, behavior)
    }
}
