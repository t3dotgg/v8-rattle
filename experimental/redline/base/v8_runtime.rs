// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/v8_runtime.cc, experimental/redline/base/v8_runtime.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{make_unique_Impl_0, unique_ptr_Impl};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope, ResourceConstraints};
use crate::include::v8_local_handle::{
    HandleScope, Local_Data, Local_Message, Local_String_, Local_UnboundScript, Local_Value, MaybeLocal_ObjectTemplate,
    MaybeLocal_String_, MaybeLocal_UnboundScript, MaybeLocal_Value,
};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_Allocator,
};
use crate::src::libplatform::default_platform::NewDefaultPlatform;

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"v8".as_ptr());

// V8 uses the platform until the process exits, so it is never deleted.
pub static g_platform: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static g_initialized: rt::Global<bool> = rt::Global::new(false);

pub static g_init_mutex: rt::Global<mutex> = rt::Global::zeroed();

pub unsafe fn ExecutablePath(ret: *mut string) {
    rt::large!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, size_of::<[i8; 4096]>() - 1);
    if n <= 0 {
        string::ctor_0(ret, c"redline".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    *(buffer as *mut i8).offset(n) = 0;
    string::ctor_0(ret, buffer as *const i8, rt::zeroed!(allocator_i8));
}

pub unsafe fn ToStdString(ret: *mut string, isolate: *mut Isolate, value: Local_Value) {
    if value.base.base.IsEmpty() {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let mut utf8 = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut utf8, isolate, value);
    let _utf8 = rt::guard(&raw mut utf8);
    if String__Utf8Value::op_deref(&raw mut utf8).is_null() {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    } else {
        string::ctor_i8_ptr(
            ret,
            String__Utf8Value::op_deref(&raw mut utf8),
            String__Utf8Value::length(&raw const utf8),
            rt::zeroed!(allocator_i8),
        );
    }
}

pub unsafe fn InitializeV8(flags: *const string, error: *mut string) -> bool {
    let mut lock = rt::room!(scoped_lock_mutex);
    scoped_lock_mutex::ctor(&raw mut lock, g_init_mutex.p());
    let _lock = rt::guard(&raw mut lock);
    if *g_initialized.p() {
        return true;
    }
    let mut exe = rt::room!(string);
    ExecutablePath(&raw mut exe);
    let _exe = rt::guard(&raw mut exe);
    // ICU data and the startup snapshot live next to the executable (as for
    // d8). Failing to find ICU is not fatal for parsing.
    if !V8::InitializeICUDefaultLocation(string::c_str(&raw const exe), std::ptr::null::<i8>()) {
        Log(
            log_level::kVerbose,
            *kLog.p(),
            c"ICU data not found next to %s; continuing without it".as_ptr(),
            rt::va!(string::c_str(&raw const exe)),
        );
    }
    V8::InitializeExternalStartupData(string::c_str(&raw const exe));
    if !string::empty(flags) {
        V8::SetFlagsFromString(string::c_str(flags));
    }
    // The oracle only parses; cached compiled scripts would just retain memory
    // (one isolate per worker, all in the same pointer-compression cage).
    V8::SetFlagsFromString(c"--no-compilation-cache".as_ptr());
    *g_platform.p() = __Cr_unique_ptr_Platform_41566::release(
        &mut rt::scoped(NewDefaultPlatform(
            2,
            idle_task_support::kDisabled,
            in_process_stack_dumping::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
            priority_mode::kDontApply,
        ))
        .0,
    );
    V8::InitializePlatform(*g_platform.p());
    if !V8::Initialize() {
        string::op_assign_i8_ptr(error, c"v8::V8::Initialize() failed".as_ptr());
        return false;
    }
    *g_initialized.p() = true;
    Log(
        log_level::kVerbose,
        *kLog.p(),
        c"V8 %s initialized in-process (flags: %s)".as_ptr(),
        rt::va!(V8::GetVersion(), string::c_str(flags)),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker_Impl {
    pub allocator: unique_ptr_Allocator,
    pub isolate: *mut Isolate,
    pub context: Global_Context,
    pub checks: usize,
}

impl SyntaxChecker_Impl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            allocator: unique_ptr_Allocator::new_default_delete_Allocator_0(),
            isolate: std::ptr::null_mut::<Isolate>(),
            context: Global_Context::new(),
            checks: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Context::dtor(&raw mut (*this).context);
        unique_ptr_Allocator::dtor(&raw mut (*this).allocator);
    }
}

impl SyntaxChecker {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).impl_ = make_unique_Impl_0();
        unique_ptr_Allocator::reset(
            &raw mut (*(*this).impl_.op_arrow()).allocator,
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        rt::large!(params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(params);
        let _params = rt::guard(params);
        (*params).array_buffer_allocator = (*(*this).impl_.op_arrow()).allocator.get();
        // Every worker thread owns one of these isolates and all of them live in
        // the process' single pointer-compression cage (4 GB), so each must stay
        // small: a lazily compiled script of a few hundred KB needs a few MB.
        let kMB: usize = 1024 * 1024;
        ResourceConstraints::set_max_old_generation_size_in_bytes(
            &raw mut (*params).constraints,
            64usize.wrapping_mul(kMB),
        );
        ResourceConstraints::set_max_young_generation_size_in_bytes(
            &raw mut (*params).constraints,
            8usize.wrapping_mul(kMB),
        );
        (*(*this).impl_.op_arrow()).isolate = Isolate::New(params);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*(*this).impl_.op_arrow()).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*(*this).impl_.op_arrow()).isolate));
        let context = Context::New(
            (*(*this).impl_.op_arrow()).isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase_Context::Reset_Context(
            &raw mut (*(*this).impl_.op_arrow()).context.base,
            (*(*this).impl_.op_arrow()).isolate,
            &raw const context,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase_Context::Reset(&raw mut (*(*this).impl_.op_arrow()).context.base);
        Isolate::Dispose((*(*this).impl_.op_arrow()).isolate);
        unique_ptr_Impl::dtor(&raw mut (*this).impl_);
    }

    pub unsafe fn Accepts(this: *mut Self, source: string_view, message: *mut string) -> bool {
        let isolate = (*(*this).impl_.op_arrow()).isolate;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        // Keep the heap compact: everything from previous checks is garbage.
        let p_1 = &raw mut (*(*this).impl_.op_arrow()).checks;
        *p_1 = (*p_1).wrapping_add(1);
        if *p_1 % 4096 == 0 {
            Isolate::LowMemoryNotification(isolate);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase_Context::Get(&raw const (*(*this).impl_.op_arrow()).context.base, isolate);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, false);
        let mut text = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &String_::NewFromUtf8(
                isolate,
                source.__Cr_data_const_6cc5d(),
                new_string_type::kNormal,
                source.__Cr_size_const_ed89c() as i32,
            ),
            &raw mut text,
        ) {
            if !message.is_null() {
                string::op_assign_i8_ptr(message, c"source is too large or not valid UTF-8".as_ptr());
            }
            return false;
        }
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(String_::NewFromUtf8Literal_24(
                isolate,
                c"redline-syntax-check.js".as_ptr() as *const [i8; 24],
                new_string_type::kNormal,
            )),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let mut compiler_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            text,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _compiler_source = rt::guard(&raw mut compiler_source);
        let mut script = Local_UnboundScript::new();
        // Lazy compilation, like d8: inner functions are pre-parsed, which reports
        // every early error, and nothing but the top-level bytecode is generated.
        // (Eager compilation retained the bytecode of every function of every
        // checked program until the next GC; with one isolate per worker that
        // exhausted the pointer-compression cage on big inputs.)
        if MaybeLocal_UnboundScript::ToLocal_UnboundScript(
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
            let mut text_message = rt::room!(string);
            string::ctor_0(&raw mut text_message, c"SyntaxError".as_ptr(), rt::zeroed!(allocator_i8));
            let _text_message = rt::guard(&raw mut text_message);
            if TryCatch::HasCaught(&raw const try_catch) {
                let v8_message = TryCatch::Message(&raw const try_catch);
                {
                    rt::temp!(t_2, string);
                    ToStdString(t_2.p(), isolate, TryCatch::Exception(&raw const try_catch));
                    string::__Cr_op_assign_string_ref_7549b(&raw mut text_message, t_2.live())
                };
                if !v8_message.base.base.IsEmpty() {
                    let line: i32 =
                        Message::GetLineNumber(Local_Message::op_arrow(&raw const v8_message), context).FromMaybe(&0);
                    let column: i32 =
                        Message::GetStartColumn_Local_Context(Local_Message::op_arrow(&raw const v8_message), context)
                            .FromMaybe(&-1)
                            .wrapping_add(1);
                    {
                        rt::temp!(t_3, string);
                        StringPrintf(
                            t_3.p(),
                            c"%d:%d: %s".as_ptr(),
                            rt::va!(line, column, string::c_str(&raw const text_message)),
                        );
                        string::__Cr_op_assign_string_ref_7549b(&raw mut text_message, t_3.live())
                    };
                }
            }
            string::__Cr_op_assign_string_ref_d0e05(message, &raw const text_message);
        }
        false
    }
}

// An isolate that only compiles scripts, to ask the real V8 parser whether
// it accepts a piece of source text. One instance per thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker {
    pub impl_: unique_ptr_Impl,
}

impl rt::Destroy for SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SyntaxChecker) { SyntaxChecker::dtor(this) }
}
