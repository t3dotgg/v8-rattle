// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/v8_runtime.cc, experimental/redline/base/v8_runtime.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope, ResourceConstraints};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
    UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Impl_e19e3, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3,
    make_unique_T_712, unique_ptr_Allocator,
};
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;
use crate::src::libplatform::default_platform::NewDefaultPlatform;

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"v8".as_ptr());

/// V8 uses the platform until the process exits, so it is never deleted.
pub static g_platform: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static g_initialized: rt::Global<bool> = rt::Global::new(false);

pub static g_init_mutex: rt::Global<mutex> = rt::Global::zeroed();

pub unsafe fn ExecutablePath(ret: *mut basic_string<i8>) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, size_of::<[i8; 4096]>() - 1);
    if n <= 0 {
        <basic_string<i8>>::ctor_0(ret, c"redline".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *(buffer as *mut i8).offset(n) = 0;
    <basic_string<i8>>::ctor_0(ret, buffer as *const i8, rt::zeroed!(allocator<i8>));
}

pub unsafe fn ToStdString(ret: *mut basic_string<i8>, isolate: *mut Isolate, value: Local<Value>) {
    if value.base.base.IsEmpty() {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(utf8, isolate, value);
    let _utf8 = rt::guard(utf8);
    if String__Utf8Value::op_deref(utf8).is_null() {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::ctor_i8_ptr(
            ret,
            String__Utf8Value::op_deref(utf8),
            String__Utf8Value::length(utf8),
            rt::zeroed!(allocator<i8>),
        );
    }
}

/// Initializes the V8 engine linked into this binary (platform, ICU, startup
/// snapshot). Idempotent; `flags` (e.g. "--allow-natives-syntax") are only
/// applied by the first call because V8 freezes its flags afterwards.
/// Returns false with a message if initialization fails.
pub unsafe fn InitializeV8(flags: *const basic_string<i8>, error: *mut basic_string<i8>) -> bool {
    rt::local!(lock, scoped_lock_mutex);
    scoped_lock_mutex::ctor(lock, g_init_mutex.p());
    let _lock = rt::guard(lock);
    if *g_initialized.p() {
        return true;
    }
    rt::local!(exe, basic_string<i8>);
    ExecutablePath(exe);
    let _exe = rt::guard(exe);
    // ICU data and the startup snapshot live next to the executable (as for
    // d8). Failing to find ICU is not fatal for parsing.
    if !V8::InitializeICUDefaultLocation(<basic_string<i8>>::__Cr_c_str_const_e0295(exe), std::ptr::null::<i8>()) {
        Log(
            log_level::kVerbose,
            *kLog.p(),
            c"ICU data not found next to %s; continuing without it".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(exe)),
        );
    }
    V8::InitializeExternalStartupData(<basic_string<i8>>::__Cr_c_str_const_e0295(exe));
    if !<basic_string<i8>>::__Cr_empty_const_672c8(flags) {
        V8::SetFlagsFromString(<basic_string<i8>>::__Cr_c_str_const_e0295(flags));
    }
    // The oracle only parses; cached compiled scripts would just retain memory
    // (one isolate per worker, all in the same pointer-compression cage).
    V8::SetFlagsFromString(c"--no-compilation-cache".as_ptr());
    *g_platform.p() = __Cr_unique_ptr_Platform_41566::release(
        &mut rt::scoped(NewDefaultPlatform(
            /* thread_pool_size= */ 2,
            idle_task_support::kDisabled,
            in_process_stack_dumping::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        ))
        .0,
    );
    V8::InitializePlatform(*g_platform.p());
    if !V8::Initialize() {
        <basic_string<i8>>::op_assign_i8_ptr(error, c"v8::V8::Initialize() failed".as_ptr());
        return false;
    }
    *g_initialized.p() = true;
    Log(
        log_level::kVerbose,
        *kLog.p(),
        c"V8 %s initialized in-process (flags: %s)".as_ptr(),
        rt::va!(V8::GetVersion(), <basic_string<i8>>::__Cr_c_str_const_e0295(flags)),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker_Impl {
    pub allocator: unique_ptr_Allocator,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub checks: usize,
}

impl SyntaxChecker_Impl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            allocator: unique_ptr_Allocator::new_157(),
            isolate: std::ptr::null_mut::<Isolate>(),
            context: Global::<Context>::new(),
            checks: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global::<Context>::dtor(&raw mut (*this).context);
        unique_ptr_Allocator::__Cr_dtor_9c596(&raw mut (*this).allocator);
    }
}

impl SyntaxChecker {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).impl_ = make_unique_T_712::<SyntaxChecker_Impl>(SyntaxChecker_Impl::new());
        unique_ptr_Allocator::reset_Allocator_ptr(
            &raw mut (*(*this).impl_.op_arrow()).allocator,
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        rt::local!(params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(params);
        let _params = rt::guard(params);
        (*params).array_buffer_allocator = (*(*this).impl_.op_arrow()).allocator.get();
        // Every worker thread owns one of these isolates and all of them live in
        // the process' single pointer-compression cage (4 GB), so each must stay
        // small: a lazily compiled script of a few hundred KB needs a few MB.
        ResourceConstraints::set_max_old_generation_size_in_bytes(&raw mut (*params).constraints, 64 * (1024 * 1024));
        ResourceConstraints::set_max_young_generation_size_in_bytes(&raw mut (*params).constraints, 8 * (1024 * 1024));
        (*(*this).impl_.op_arrow()).isolate = Isolate::New(params);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*(*this).impl_.op_arrow()).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*(*this).impl_.op_arrow()).isolate));
        let context = Context::New(
            (*(*this).impl_.op_arrow()).isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*(*this).impl_.op_arrow()).context.base,
            (*(*this).impl_.op_arrow()).isolate,
            &raw const context,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase::<Context>::Reset(&raw mut (*(*this).impl_.op_arrow()).context.base);
        Isolate::Dispose((*(*this).impl_.op_arrow()).isolate);
        __Cr_unique_ptr_Impl_e19e3::__Cr_dtor_d53d4(&raw mut (*this).impl_);
    }

    /// Compiles `source` as a classic script (no execution). Returns true if V8
    /// accepts it; otherwise `message` receives V8's SyntaxError message with
    /// line and column.
    pub unsafe fn Accepts(
        this: *mut Self,
        source: basic_string_view<i8, char_traits_i8>,
        message: *mut basic_string<i8>,
    ) -> bool {
        let isolate = (*(*this).impl_.op_arrow()).isolate;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        // Keep the heap compact: everything from previous checks is garbage.
        let p_1 = &raw mut (*(*this).impl_.op_arrow()).checks;
        *p_1 = (*p_1).wrapping_add(1);
        if *p_1 % 4096 == 0 {
            Isolate::LowMemoryNotification(isolate);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::Get(&raw const (*(*this).impl_.op_arrow()).context.base, isolate);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        TryCatch::SetVerbose(try_catch, false);
        let mut text = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &String_::NewFromUtf8(isolate, source.data(), new_string_type::kNormal, source.size() as i32),
            &raw mut text,
        ) {
            if !message.is_null() {
                <basic_string<i8>>::op_assign_i8_ptr(message, c"source is too large or not valid UTF-8".as_ptr());
            }
            return false;
        }
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<24, 24>(
                isolate,
                c"redline-syntax-check.js".as_ptr() as *const [i8; 24],
                new_string_type::kNormal,
            )),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut compiler_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            text,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _compiler_source = rt::guard(&raw mut compiler_source);
        let mut script = Local::<UnboundScript>::new();
        // Lazy compilation, like d8: inner functions are pre-parsed, which reports
        // every early error, and nothing but the top-level bytecode is generated.
        // (Eager compilation retained the bytecode of every function of every
        // checked program until the next GC; with one isolate per worker that
        // exhausted the pointer-compression cage on big inputs.)
        if MaybeLocal::<UnboundScript>::v8_ToLocal_T_const_756_2b9e9(
            &ScriptCompiler::CompileUnboundScript(
                isolate,
                &raw mut compiler_source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ),
            &raw mut script,
        ) {
            return true;
        }
        if !message.is_null() {
            rt::local!(text_message, basic_string<i8>);
            <basic_string<i8>>::ctor_0(text_message, c"SyntaxError".as_ptr(), rt::zeroed!(allocator<i8>));
            let _text_message = rt::guard(text_message);
            if TryCatch::HasCaught(try_catch) {
                let v8_message = TryCatch::Message(try_catch);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    ToStdString(t_2.p(), isolate, TryCatch::Exception(try_catch));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text_message, t_2.live());
                }
                if !v8_message.base.base.IsEmpty() {
                    let line = Message::GetLineNumber(Local::<Message>::op_arrow(&raw const v8_message), context)
                        .FromMaybe(&0);
                    let column = Message::GetStartColumn_Local_Context(
                        Local::<Message>::op_arrow(&raw const v8_message),
                        context,
                    )
                    .FromMaybe(&-1)
                    .wrapping_add(1);
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        StringPrintf(
                            t_3.p(),
                            c"%d:%d: %s".as_ptr(),
                            rt::va!(line, column, <basic_string<i8>>::__Cr_c_str_const_e0295(text_message)),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text_message, t_3.live());
                    }
                }
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(message, text_message);
        }
        false
    }
}

/// An isolate that only compiles scripts, to ask the real V8 parser whether
/// it accepts a piece of source text. One instance per thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker {
    pub impl_: __Cr_unique_ptr_Impl_e19e3,
}

impl rt::Destroy for SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SyntaxChecker) { SyntaxChecker::dtor(this) }
}
