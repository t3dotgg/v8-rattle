// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/v8_runtime.cc, experimental/redline/base/v8_runtime.h

use std::ptr;
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, ResourceConstraints};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Dtor;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_script::{NoCacheReason, ScriptCompiler, ScriptCompilerSource, UnboundScript};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::mutex::mutex;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;
use crate::src::base::lazy_instance::Construct;
use crate::src::libplatform::default_platform::new_default_platform;

/// An isolate that only compiles scripts, to ask the real V8 parser whether
/// it accepts a piece of source text. One instance per thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker {
    pub impl_: unique_ptr<SyntaxCheckerImpl, default_delete<SyntaxCheckerImpl>>,
}

impl rt::Destroy for SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SyntaxChecker) { SyntaxChecker::destroy(this) }
}

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"v8".as_ptr());

/// V8 uses the platform until the process exits, so it is never deleted.
pub static G_PLATFORM: rt::Global<*mut Platform> = rt::Global::new(ptr::null_mut());

pub static G_INITIALIZED: rt::Global<bool> = rt::Global::new(false);

pub static G_INIT_MUTEX: rt::Global<mutex> = rt::Global::zeroed();

pub unsafe fn executable_path(ret: *mut string) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, rt::len(buffer) - 1);
    if n <= 0 {
        *ret = string::with_value(c"redline".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *(buffer as *mut i8).offset(n) = 0;
    *ret = string::with_value(buffer as *const i8, rt::zeroed!(allocator<i8>));
}

pub unsafe fn to_std_string(ret: *mut string, isolate: *mut Isolate, value: Local<Value>) {
    if value.base.base.is_empty() {
        *ret = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::object!(utf8 = Utf8Value::construct(isolate, value));
    *ret = if Utf8Value::deref_mut(utf8).is_null() {
        string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
    } else {
        string::with_value_and_n(Utf8Value::deref_mut(utf8), Utf8Value::length(utf8), rt::zeroed!(allocator<i8>))
    };
}

/// Initializes the V8 engine linked into this binary (platform, ICU, startup
/// snapshot). Idempotent; `flags` (e.g. "--allow-natives-syntax") are only
/// applied by the first call because V8 freezes its flags afterwards.
/// Returns false with a message if initialization fails.
pub unsafe fn initialize_v8(flags: *const string, error: *mut string) -> bool {
    rt::object!(lock = scoped_lock::construct(G_INIT_MUTEX.p()));
    if *G_INITIALIZED.p() {
        return true;
    }
    rt::object!(string, exe = executable_path());
    // ICU data and the startup snapshot live next to the executable (as for
    // d8). Failing to find ICU is not fatal for parsing.
    if !V8::initialize_icu_default_location(string::c_str_i8(exe), ptr::null()) {
        log(
            LogLevel::Verbose,
            *LOG.p(),
            c"ICU data not found next to %s; continuing without it".as_ptr(),
            rt::va!(string::c_str_i8(exe)),
        );
    }
    V8::initialize_external_startup_data(string::c_str_i8(exe));
    if !string::empty(flags) {
        V8::set_flags_from_string(string::c_str_i8(flags));
    }
    // The oracle only parses; cached compiled scripts would just retain memory
    // (one isolate per worker, all in the same pointer-compression cage).
    V8::set_flags_from_string(c"--no-compilation-cache".as_ptr());
    *G_PLATFORM.p() = unique_ptr::release(
        &mut rt::scoped(new_default_platform(
            /* thread_pool_size= */ 2,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            unique_ptr::new(),
            PriorityMode::DontApply,
        ))
        .0,
    );
    V8::initialize_platform(*G_PLATFORM.p());
    if !V8::initialize() {
        string::assign_str_2(error, c"v8::V8::Initialize() failed".as_ptr());
        return false;
    }
    *G_INITIALIZED.p() = true;
    log(
        LogLevel::Verbose,
        *LOG.p(),
        c"V8 %s initialized in-process (flags: %s)".as_ptr(),
        rt::va!(V8::get_version(), string::c_str_i8(flags)),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxCheckerImpl {
    pub allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub checks: usize,
}

impl SyntaxCheckerImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { allocator: unique_ptr::new(), isolate: ptr::null_mut(), context: Global::new(), checks: 0 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::destroy(&raw mut (*this).context);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).allocator);
    }
}

rt::forward!(SyntaxCheckerImpl as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl SyntaxChecker {
    pub unsafe fn construct(this: *mut Self) {
        (*this).impl_ = make_unique(SyntaxCheckerImpl::new());
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::reset_ptr::<(), (), ()>(
            &raw mut (*(*this).impl_.arrow()).allocator,
            ArrayBufferAllocator::new_default_allocator(),
        );
        rt::object!(params = CreateParams::construct());
        (*params).array_buffer_allocator = (*(*this).impl_.arrow()).allocator.get();
        // Every worker thread owns one of these isolates and all of them live in
        // the process' single pointer-compression cage (4 GB), so each must stay
        // small: a lazily compiled script of a few hundred KB needs a few MB.
        ResourceConstraints::set_max_old_generation_size_in_bytes(&raw mut (*params).constraints, 64 * (1024 * 1024));
        ResourceConstraints::set_max_young_generation_size_in_bytes(&raw mut (*params).constraints, 8 * (1024 * 1024));
        (*(*this).impl_.arrow()).isolate = Isolate::make(params);
        let _isolate_scope = rt::scoped(IsolateScope::new((*(*this).impl_.arrow()).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*(*this).impl_.arrow()).isolate));
        let context = Context::make(
            (*(*this).impl_.arrow()).isolate,
            ptr::null_mut(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, ptr::null_mut()),
            ptr::null_mut(),
            DeserializeContextDataCallback::new(None, ptr::null_mut()),
            DeserializeAPIWrapperCallback::new(None, ptr::null_mut()),
        );
        PersistentBase::reset_with_isolate(
            &raw mut (*(*this).impl_.arrow()).context.base,
            (*(*this).impl_.arrow()).isolate,
            &raw const context,
        );
    }
}

rt::forward!(SyntaxChecker as Construct: construct(this: *mut Self) = Self::construct);

impl SyntaxChecker {
    pub unsafe fn destroy(this: *mut Self) {
        PersistentBase::reset(&raw mut (*(*this).impl_.arrow()).context.base);
        Isolate::dispose((*(*this).impl_.arrow()).isolate);
        unique_ptr::<SyntaxCheckerImpl, default_delete<SyntaxCheckerImpl>>::destroy_2::<()>(&raw mut (*this).impl_);
    }
}

rt::forward!(SyntaxChecker as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl SyntaxChecker {
    /// Compiles `source` as a classic script (no execution). Returns true if V8
    /// accepts it; otherwise `message` receives V8's syntax_error message with
    /// line and column.
    pub unsafe fn accepts(this: *mut Self, source: string_view, message: *mut string) -> bool {
        let isolate = (*(*this).impl_.arrow()).isolate;
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        // Keep the heap compact: everything from previous checks is garbage.
        let p = &raw mut (*(*this).impl_.arrow()).checks;
        *p = (*p).wrapping_add(1);
        if *p % 4096 == 0 {
            Isolate::low_memory_notification(isolate);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::get(&raw const (*(*this).impl_.arrow()).context.base, isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(isolate));
        TryCatch::set_verbose(try_catch, false);
        let mut text = Local::<String>::new();
        if !MaybeLocal::to_local(
            &String::new_from_utf8(isolate, source.data(), NewStringType::Normal, source.size() as i32),
            &raw mut text,
        ) {
            if !message.is_null() {
                string::assign_str_2(message, c"source is too large or not valid UTF-8".as_ptr());
            }
            return false;
        }
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<24, _>(
                    isolate,
                    rt::literal(b"redline-syntax-check.js\0"),
                    NewStringType::Normal
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            compiler_source = ScriptCompilerSource::with_origin(text, origin, ptr::null_mut(), ptr::null_mut())
        );
        let mut script = Local::<UnboundScript>::new();
        // Lazy compilation, like d8: inner functions are pre-parsed, which reports
        // every early error, and nothing but the top-level bytecode is generated.
        // (Eager compilation retained the bytecode of every function of every
        // checked program until the next GC; with one isolate per worker that
        // exhausted the pointer-compression cage on big inputs.)
        if MaybeLocal::to_local(
            &ScriptCompiler::compile_unbound_script(
                isolate,
                &raw mut compiler_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ),
            &raw mut script,
        ) {
            return true;
        }
        if !message.is_null() {
            rt::scoped!(string, text_message = string::with_value(c"SyntaxError".as_ptr(), rt::zeroed!(allocator<i8>)));
            if TryCatch::has_caught(try_catch) {
                let v8_message = TryCatch::message(try_catch);
                {
                    rt::temp!(t, string);
                    to_std_string(t.p(), isolate, TryCatch::exception(try_catch));
                    string::assign_move(&raw mut text_message, t.live());
                }
                if !v8_message.base.base.is_empty() {
                    let line = Message::get_line_number(Local::arrow(&raw const v8_message), context).from_maybe(&0);
                    let column = Message::get_start_column_with_context(Local::arrow(&raw const v8_message), context)
                        .from_maybe(&-1)
                        .wrapping_add(1);
                    {
                        rt::temp!(t, string);
                        string_printf(
                            t.p(),
                            c"%d:%d: %s".as_ptr(),
                            rt::va!(line, column, string::c_str_i8(&raw const text_message)),
                        );
                        string::assign_move(&raw mut text_message, t.live());
                    }
                }
            }
            string::assign_str_str_2(message, &raw const text_message);
        }
        false
    }
}
