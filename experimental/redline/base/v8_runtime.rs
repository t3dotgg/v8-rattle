// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/v8_runtime.cc, experimental/redline/base/v8_runtime.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, ResourceConstraints};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, ScriptCompiler, ScriptCompilerSource, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrPlatform, UniquePtrSyntaxCheckerImpl, UniquePtrTracingController,
    allocator, make_unique,
};
use crate::lib::mutex::mutex;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;
use crate::src::libplatform::default_platform::new_default_platform;

/// An isolate that only compiles scripts, to ask the real V8 parser whether
/// it accepts a piece of source text. One instance per thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker {
    pub impl_: UniquePtrSyntaxCheckerImpl,
}

impl rt::Destroy for SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SyntaxChecker) { SyntaxChecker::destroy(this) }
}

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"v8".as_ptr());

/// V8 uses the platform until the process exits, so it is never deleted.
pub static G_PLATFORM: rt::Global<*mut Platform> = rt::Global::new(std::ptr::null_mut::<Platform>());

pub static G_INITIALIZED: rt::Global<bool> = rt::Global::new(false);

pub static G_INIT_MUTEX: rt::Global<mutex> = rt::Global::zeroed();

pub unsafe fn executable_path(ret: *mut basic_string<i8>) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, size_of::<[i8; 4096]>() - 1);
    if n <= 0 {
        <basic_string<i8>>::construct_with_s(ret, c"redline".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *(buffer as *mut i8).offset(n) = 0;
    <basic_string<i8>>::construct_with_s(ret, buffer as *const i8, rt::zeroed!(allocator<i8>));
}

pub unsafe fn to_std_string(ret: *mut basic_string<i8>, isolate: *mut Isolate, value: Local<Value>) {
    if value.base.base.is_empty() {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::object!(utf8 = Utf8Value::construct(isolate, value));
    if Utf8Value::deref(utf8).is_null() {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::construct_with_s_and_n(
            ret,
            Utf8Value::deref(utf8),
            Utf8Value::length(utf8),
            rt::zeroed!(allocator<i8>),
        );
    }
}

/// Initializes the V8 engine linked into this binary (platform, ICU, startup
/// snapshot). Idempotent; `flags` (e.g. "--allow-natives-syntax") are only
/// applied by the first call because V8 freezes its flags afterwards.
/// Returns false with a message if initialization fails.
pub unsafe fn initialize_v8(flags: *const basic_string<i8>, error: *mut basic_string<i8>) -> bool {
    rt::object!(lock = scoped_lock::construct(G_INIT_MUTEX.p()));
    if *G_INITIALIZED.p() {
        return true;
    }
    rt::object!(basic_string<i8>, exe = executable_path());
    // ICU data and the startup snapshot live next to the executable (as for
    // d8). Failing to find ICU is not fatal for parsing.
    if !V8::initialize_icu_default_location(<basic_string<i8>>::c_str(exe), std::ptr::null::<i8>()) {
        log(
            LogLevel::Verbose,
            *LOG.p(),
            c"ICU data not found next to %s; continuing without it".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str(exe)),
        );
    }
    V8::initialize_external_startup_data(<basic_string<i8>>::c_str(exe));
    if !<basic_string<i8>>::empty(flags) {
        V8::set_flags_from_string(<basic_string<i8>>::c_str(flags));
    }
    // The oracle only parses; cached compiled scripts would just retain memory
    // (one isolate per worker, all in the same pointer-compression cage).
    V8::set_flags_from_string(c"--no-compilation-cache".as_ptr());
    *G_PLATFORM.p() = UniquePtrPlatform::release(
        &mut rt::scoped(new_default_platform(
            /* thread_pool_size= */ 2,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply,
        ))
        .0,
    );
    V8::initialize_platform(*G_PLATFORM.p());
    if !V8::initialize() {
        <basic_string<i8>>::assign_str_2(error, c"v8::V8::Initialize() failed".as_ptr());
        return false;
    }
    *G_INITIALIZED.p() = true;
    log(
        LogLevel::Verbose,
        *LOG.p(),
        c"V8 %s initialized in-process (flags: %s)".as_ptr(),
        rt::va!(V8::get_version(), <basic_string<i8>>::c_str(flags)),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxCheckerImpl {
    pub allocator: UniquePtrArrayBufferAllocator,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
    pub checks: usize,
}

impl SyntaxCheckerImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            allocator: UniquePtrArrayBufferAllocator::new(),
            isolate: std::ptr::null_mut::<Isolate>(),
            context: Global::<Context>::new(),
            checks: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<Context>::destroy(&raw mut (*this).context);
        UniquePtrArrayBufferAllocator::destroy::<(), (), ()>(&raw mut (*this).allocator);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for SyntaxCheckerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SyntaxCheckerImpl::destroy(this) }
}

impl SyntaxChecker {
    pub unsafe fn construct(this: *mut Self) {
        (*this).impl_ = make_unique::<SyntaxCheckerImpl>(SyntaxCheckerImpl::new());
        UniquePtrArrayBufferAllocator::reset_array_buffer_allocator(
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
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*(*this).impl_.arrow()).context.base,
            (*(*this).impl_.arrow()).isolate,
            &raw const context,
        );
    }
}

impl Construct for SyntaxChecker {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SyntaxChecker::construct(this) }
}

impl SyntaxChecker {
    pub unsafe fn destroy(this: *mut Self) {
        PersistentBase::<Context>::reset(&raw mut (*(*this).impl_.arrow()).context.base);
        Isolate::dispose((*(*this).impl_.arrow()).isolate);
        UniquePtrSyntaxCheckerImpl::destroy_2::<()>(&raw mut (*this).impl_);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SyntaxChecker::destroy(this) }
}

impl SyntaxChecker {
    /// Compiles `source` as a classic script (no execution). Returns true if V8
    /// accepts it; otherwise `message` receives V8's syntax_error message with
    /// line and column.
    pub unsafe fn accepts(
        this: *mut Self,
        source: basic_string_view<i8, CharTraitsI8>,
        message: *mut basic_string<i8>,
    ) -> bool {
        let isolate = (*(*this).impl_.arrow()).isolate;
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        // Keep the heap compact: everything from previous checks is garbage.
        let p = &raw mut (*(*this).impl_.arrow()).checks;
        *p = (*p).wrapping_add(1);
        if *p % 4096 == 0 {
            Isolate::low_memory_notification(isolate);
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::get(&raw const (*(*this).impl_.arrow()).context.base, isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(isolate));
        TryCatch::set_verbose(try_catch, false);
        let mut text = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &String::new_from_utf8(isolate, source.data(), NewStringType::Normal, source.size() as i32),
            &raw mut text,
        ) {
            if !message.is_null() {
                <basic_string<i8>>::assign_str_2(message, c"source is too large or not valid UTF-8".as_ptr());
            }
            return false;
        }
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<24, 24>(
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
            compiler_source = ScriptCompilerSource::with_origin(
                text,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let mut script = Local::<UnboundScript>::new();
        // Lazy compilation, like d8: inner functions are pre-parsed, which reports
        // every early error, and nothing but the top-level bytecode is generated.
        // (Eager compilation retained the bytecode of every function of every
        // checked program until the next GC; with one isolate per worker that
        // exhausted the pointer-compression cage on big inputs.)
        if MaybeLocal::<UnboundScript>::to_local(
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
            rt::object!(
                basic_string<i8>,
                text_message =
                    <basic_string<i8>>::construct_with_s(c"SyntaxError".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            if TryCatch::has_caught(try_catch) {
                let v8_message = TryCatch::message(try_catch);
                {
                    rt::temp!(t, basic_string<i8>);
                    to_std_string(t.p(), isolate, TryCatch::exception(try_catch));
                    <basic_string<i8>>::assign_move(text_message, t.live());
                }
                if !v8_message.base.base.is_empty() {
                    let line = Message::get_line_number(Local::<Message>::arrow(&raw const v8_message), context)
                        .from_maybe(&0);
                    let column =
                        Message::get_start_column_with_context(Local::<Message>::arrow(&raw const v8_message), context)
                            .from_maybe(&-1)
                            .wrapping_add(1);
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(
                            t.p(),
                            c"%d:%d: %s".as_ptr(),
                            rt::va!(line, column, <basic_string<i8>>::c_str(text_message)),
                        );
                        <basic_string<i8>>::assign_move(text_message, t.live());
                    }
                }
            }
            <basic_string<i8>>::assign_str_str_2(message, text_message);
        }
        false
    }
}
