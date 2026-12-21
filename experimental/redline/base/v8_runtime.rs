// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/v8_runtime.cc, experimental/redline/base/v8_runtime.h

use crate::experimental::redline::base::log::{LogLevel, log, string_printf};
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_persistent_handle::Global;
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
use crate::src::libplatform::default_platform::new_default_platform;
use rt::{Place as _, Ptr, Text as _};

/// An isolate that only compiles scripts, to ask the real V8 parser whether
/// it accepts a piece of source text. One instance per thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxChecker {
    pub impl_: unique_ptr<SyntaxCheckerImpl, default_delete<SyntaxCheckerImpl>>,
}

impl rt::Destroy for SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SyntaxChecker) { SyntaxChecker::destroy(&*this) }
}

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"v8".as_ptr()));

/// V8 uses the platform until the process exits, so it is never deleted.
pub static G_PLATFORM: rt::Global<Ptr<Platform>> = rt::Global::new(Ptr::null());

pub static G_INITIALIZED: rt::Global<bool> = rt::Global::new(false);

pub static G_INIT_MUTEX: rt::Global<mutex> = rt::Global::zeroed();

pub unsafe fn executable_path(ret: Ptr<string>) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer.raw() as *mut i8, rt::len(buffer) - 1);
    if n <= 0 {
        *ret.m() = string::with_value(c"redline".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    *buffer.cast::<i8>().offset(n).m() = 0;
    *ret.m() = string::with_value(buffer.cast(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn to_std_string(ret: Ptr<string>, isolate: Ptr<Isolate>, value: Local<Value>) {
    if value.base.is_empty() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::object!(utf8 = Utf8Value::construct(isolate, value));
    *ret.m() = if (*utf8).deref_mut().is_null() {
        string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
    } else {
        string::with_value_and_n((*utf8).deref_mut(), utf8.length(), rt::zeroed!(allocator<i8>))
    };
}

/// Initializes the V8 engine linked into this binary (platform, ICU, startup
/// snapshot). Idempotent; `flags` (e.g. "--allow-natives-syntax") are only
/// applied by the first call because V8 freezes its flags afterwards.
/// Returns false with a message if initialization fails.
pub unsafe fn initialize_v8(flags: Ptr<string>, error: Ptr<string>) -> bool {
    rt::object!(lock = scoped_lock::construct(G_INIT_MUTEX.p()));
    if *G_INITIALIZED.p() {
        return true;
    }
    rt::object!(string, exe = executable_path());
    // ICU data and the startup snapshot live next to the executable (as for
    // d8). Failing to find ICU is not fatal for parsing.
    if !V8::initialize_icu_default_location(exe.c_str(), Ptr::null()) {
        log(
            LogLevel::Verbose,
            *LOG.p(),
            c"ICU data not found next to %s; continuing without it".p(),
            rt::va!(exe.c_str()),
        );
    }
    V8::initialize_external_startup_data(exe.c_str());
    if !flags.empty() {
        V8::set_flags_from_string(flags.c_str());
    }
    // The oracle only parses; cached compiled scripts would just retain memory
    // (one isolate per worker, all in the same pointer-compression cage).
    V8::set_flags_from_string(c"--no-compilation-cache".p());
    *G_PLATFORM.p().m() = Ptr::to(
        &mut rt::scoped(new_default_platform(
            /* thread_pool_size= */ 2,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            unique_ptr::new(),
            PriorityMode::DontApply,
        ))
        .0,
    )
    .release();
    V8::initialize_platform(*G_PLATFORM.p());
    if !V8::initialize() {
        error.assign_str_2(c"v8::V8::Initialize() failed".p());
        return false;
    }
    *G_INITIALIZED.p().m() = true;
    log(
        LogLevel::Verbose,
        *LOG.p(),
        c"V8 %s initialized in-process (flags: %s)".p(),
        rt::va!(V8::get_version(), flags.c_str()),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntaxCheckerImpl {
    pub allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
    pub checks: usize,
}

impl SyntaxCheckerImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { allocator: unique_ptr::new(), isolate: Ptr::null(), context: Global::new(), checks: 0 }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.context.destroy();
        self.allocator.destroy::<(), (), (), ()>();
    }
}

impl SyntaxChecker {
    pub unsafe fn construct(&self) {
        self.m().impl_ = make_unique::<_, unique_ptr<SyntaxCheckerImpl, default_delete<SyntaxCheckerImpl>>>(
            SyntaxCheckerImpl::new(),
        );
        self.impl_.allocator.reset::<(), (), (), ()>(ArrayBufferAllocator::new_default_allocator());
        rt::object!(params = CreateParams::construct());
        params.m().array_buffer_allocator = self.impl_.allocator.get();
        // Every worker thread owns one of these isolates and all of them live in
        // the process' single pointer-compression cage (4 GB), so each must stay
        // small: a lazily compiled script of a few hundred KB needs a few MB.
        params.constraints.set_max_old_generation_size_in_bytes(64 * (1024 * 1024));
        params.constraints.set_max_young_generation_size_in_bytes(8 * (1024 * 1024));
        self.impl_.m().isolate = Isolate::make(params);
        let _isolate_scope = rt::scoped(IsolateScope::new(self.impl_.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.impl_.isolate));
        let context = Context::make(
            self.impl_.isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.impl_.context.reset_with_isolate(self.impl_.isolate, context.p());
    }

    pub unsafe fn destroy(&self) {
        self.impl_.context.reset();
        self.impl_.isolate.dispose();
        self.impl_.destroy::<(), (), (), ()>();
    }

    /// Compiles `source` as a classic script (no execution). Returns true if V8
    /// accepts it; otherwise `message` receives V8's syntax_error message with
    /// line and column.
    pub unsafe fn accepts(&self, source: string_view, message: Ptr<string>) -> bool {
        let isolate = self.impl_.isolate;
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        // Keep the heap compact: everything from previous checks is garbage.
        let p = self.impl_.checks.p();
        *p.m() = (*p).wrapping_add(1);
        if *p % 4096 == 0 {
            isolate.low_memory_notification();
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = self.impl_.context.get(isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(isolate));
        try_catch.set_verbose(false);
        let mut text = Local::<String>::new();
        if !String::new_from_utf8(isolate, source.data(), NewStringType::Normal, source.size() as i32)
            .to_local(text.p())
        {
            if !message.is_null() {
                message.assign_str_2(c"source is too large or not valid UTF-8".p());
            }
            return false;
        }
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(String::new_from_utf8_literal_with_type::<24, 24>(
                    isolate,
                    Ptr::new(rt::literal(b"redline-syntax-check.js\0")),
                    NewStringType::Normal
                )),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            compiler_source = ScriptCompilerSource::with_origin(text, origin, Ptr::null(), Ptr::null())
        );
        let mut script = Local::<UnboundScript>::new();
        // Lazy compilation, like d8: inner functions are pre-parsed, which reports
        // every early error, and nothing but the top-level bytecode is generated.
        // (Eager compilation retained the bytecode of every function of every
        // checked program until the next GC; with one isolate per worker that
        // exhausted the pointer-compression cage on big inputs.)
        if ScriptCompiler::compile_unbound_script(
            isolate,
            compiler_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
        .to_local(script.p())
        {
            return true;
        }
        if !message.is_null() {
            rt::scoped!(string, text_message = string::with_value(c"SyntaxError".p(), rt::zeroed!(allocator<i8>)));
            if try_catch.has_caught() {
                let v8_message = try_catch.message();
                {
                    rt::object!(string, t = to_std_string(isolate, try_catch.exception()));
                    text_message.assign_move(t);
                }
                if !v8_message.base.is_empty() {
                    let line = v8_message.get_line_number(context).from_maybe(Ptr::to(&mut 0));
                    let column =
                        v8_message.get_start_column_with_context(context).from_maybe(Ptr::to(&mut -1)).wrapping_add(1);
                    rt::object!(
                        string,
                        t = string_printf(c"%d:%d: %s".p(), rt::va!(line, column, text_message.c_str()))
                    );
                    text_message.assign_move(t);
                }
            }
            message.assign_str_str_2(text_message.p());
        }
        false
    }
}
