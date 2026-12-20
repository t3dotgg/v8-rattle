// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/fuzzer-support.cc, test/fuzzer/fuzzer-support.h

use crate::imports::{setenv, stderr};
use crate::include::libplatform::libplatform::{
    MessageLoopBehavior, idle_task_support, in_process_stack_dumping, message_loop_behavior, priority_mode,
};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope, ResourceConstraints};
use crate::include::v8_local_handle::{
    EscapableHandleScope, HandleScope, Local_Context, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3,
};
use crate::src::flags::flags::{FlagList, FlagValue_bool, v8_flags};
use crate::src::libplatform::default_platform::{NewDefaultPlatform, NotifyIsolateShutdown, PumpMessageLoop};
use crate::test_::common::copies::lib::__algorithm::move_::move__i8_ptr_ptr_i8_ptr_ptr;
use crate::test_::common::copies::lib::__memory::unique_ptr::{make_unique_FuzzerSupport_b11b, unique_ptr_FuzzerSupport};

// Use a lower max old generation size which is consistent across different
// architectures.
pub const kMaxOldGenerationSize: usize = (512 * MB) as usize;

impl FuzzerSupport {
    pub unsafe fn ctor(this: *mut Self, argc: *mut i32, argv: *mut *mut *mut i8) {
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        (*this).context_ = Global_Context::new();
        // Disable hard abort, which generates a trap instead of a proper abortion.
        // Traps by default do not cause libfuzzer to generate a crash file.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).hard_abort, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).expose_gc, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).fuzzing, true);
        // Allow changing flags in fuzzers.
        // TODO(12887): Refactor fuzzers to not change flags after initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        let kUseDefaultTrapHandler: bool = true;
        if !V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler) {
            rt::fatal!(V8_Fatal, c"Could not register trap handler");
        }
        setenv(c"FUZZTEST_DISABLE_SIGNAL_HANDLERS".as_ptr(), c"SIGSEGV".as_ptr(), 0);
        V8::SetFlagsFromCommandLine(argc, *argv, true);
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
                move__i8_ptr_ptr_i8_ptr_ptr(
                    (*argv).offset(arg_idx as isize).add(1),
                    (*argv).offset(*argc as isize),
                    (*argv).offset(arg_idx as isize),
                );
                *argc = (*argc).wrapping_sub(1);
                arg_idx = arg_idx.wrapping_sub(1);
            }
            arg_idx = arg_idx.wrapping_add(1);
        }
        FlagList::ResolveContradictionsWhenFuzzing();
        rt::check!(
            V8::InitializeICUDefaultLocation(*(*argv).add(0), std::ptr::null::<i8>()),
            V8_Fatal,
            c"v8::V8::InitializeICUDefaultLocation((*argv)[0])"
        );
        V8::InitializeExternalStartupData(*(*argv).add(0));
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kDisabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        V8::InitializePlatform((*this).platform_.get());
        V8::Initialize();
        (*this).allocator_ = ArrayBuffer_Allocator::NewDefaultAllocator();
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = (*this).allocator_;
        (*create_params).allow_atomics_wait = false;
        ResourceConstraints::set_max_old_generation_size_in_bytes(
            &raw mut (*create_params).constraints,
            kMaxOldGenerationSize,
        );
        (*this).isolate_ = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
            PersistentBase_Context::Reset_Context(
                &raw mut (*this).context_.base,
                (*this).isolate_,
                &Context::New(
                    (*this).isolate_,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            {
                while Self::PumpMessageLoop(this, message_loop_behavior::kDoNotWait) {}
                let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
                PersistentBase_Context::Reset(&raw mut (*this).context_.base);
            }
            Isolate::LowMemoryNotification((*this).isolate_);
        }
        NotifyIsolateShutdown((*this).platform_.get(), (*this).isolate_);
        Isolate::Dispose((*this).isolate_);
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        if !(*this).allocator_.is_null() {
            ((**((*this).allocator_ as *const *const ArrayBuffer_Allocator_vtable)).delete)((*this).allocator_);
        }
        (*this).allocator_ = std::ptr::null_mut::<ArrayBuffer_Allocator>();
        V8::Dispose();
        V8::DisposePlatform();
        Global_Context::dtor(&raw mut (*this).context_);
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
    }
}

pub static FuzzerSupport_fuzzer_support_: rt::Global<unique_ptr_FuzzerSupport> = rt::Global::zeroed();

pub unsafe fn start_FuzzerSupport_fuzzer_support_() { rt::at_exit(FuzzerSupport_fuzzer_support_.p()); }

impl FuzzerSupport {
    // static
    pub unsafe fn InitializeFuzzerSupport(argc: *mut i32, argv: *mut *mut *mut i8) {
        unique_ptr_FuzzerSupport::op_assign(
            FuzzerSupport_fuzzer_support_.p(),
            &mut rt::scoped(make_unique_FuzzerSupport_b11b(argc, argv)).0,
        );
    }

    // static
    pub unsafe fn Get() -> *mut Self { (*FuzzerSupport_fuzzer_support_.p()).get() }

    pub unsafe fn GetContext(this: *mut Self) -> Local_Context {
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, (*this).isolate_);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let context = Local_Context::New_PersistentBase_Context_ref((*this).isolate_, &raw const (*this).context_.base);
        EscapableHandleScope::Escape_Context(&raw mut handle_scope, context)
    }

    pub unsafe fn PumpMessageLoop(this: *mut Self, behavior: MessageLoopBehavior) -> bool {
        PumpMessageLoop((*this).platform_.get(), (*this).isolate_, behavior)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerSupport {
    pub platform_: __Cr_unique_ptr_Platform_41566,
    pub allocator_: *mut ArrayBuffer_Allocator,
    pub isolate_: *mut Isolate,
    pub context_: Global_Context,
}

impl FuzzerSupport {
    #[inline]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}
