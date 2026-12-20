// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-test-utils.h

use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Integer, NewStringType, Number, String};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::src::base::logging::{check, check_eq, check_eq_4};
use crate::src::debug::debug_interface::{DEBUG_DELEGATE_VTABLE, DebugDelegate, set_debug_delegate};
use crate::src::execution::isolate;

// -----------------------------------------------------------------------------
// Context and script helpers that work on the isolate entered on the current
// thread.

/// A LocalContext holds a reference to a v8::Context and enters it for its
/// lifetime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext {
    pub vptr: *const rt::Table,
    pub context: Persistent<Context>,
    pub isolate: *mut Isolate,
}

impl LocalContext {
    #[inline]
    pub unsafe fn construct_with_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        (*this).vptr = &raw const LOCAL_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Persistent::<Context>::new();
        (*this).isolate = isolate;
        Self::initialize(this, extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        Self::construct_with_isolate(this, Isolate::get_current(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const LOCAL_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            Context::exit(Local::<Context>::arrow(&Local::<Context>::make_persistent_base(
                (*this).isolate,
                &raw const (*this).context.base,
            )));
            PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        }
        Persistent::<Context>::destroy(&raw mut (*this).context);
    }

    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Context {
        ValueHelper::handle_as_value_persistent(&raw const (*this).context)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn local(this: *const Self) -> Local<Context> {
        Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base)
    }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = Context::make(
            (*this).isolate,
            extensions,
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::from_local(global_object),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context,
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContextVtable {
    pub destroy: unsafe fn(*mut LocalContext),
    pub delete: unsafe fn(*mut LocalContext),
}

impl rt::Destroy for LocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalContext) { LocalContext::destroy(this) }
}

pub static LOCAL_CONTEXT_VTABLE: rt::Const<(rt::VTable<LocalContextVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalContextVtable {
        destroy: LocalContext::destroy,
        delete: |p0| unsafe {
            LocalContext::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[inline]
pub unsafe fn v8_num(x: f64) -> Local<Number> { Number::make_f64(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_int(x: i32) -> Local<Integer> { Integer::make(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        Isolate::get_current(),
        x,
        NewStringType::Normal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_isolate(isolate: *mut Isolate, x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1))
}

#[inline]
pub unsafe fn v8_compile(x: Local<String>) -> Local<Script> {
    let mut result = Local::<Script>::new();
    check!(
        MaybeLocal::<Script>::to_local(
            &Script::compile(
                Isolate::get_current_context(Isolate::get_current()),
                x,
                std::ptr::null_mut::<ScriptOrigin>()
            ),
            &raw mut result
        ),
        c"v8::Script::Compile(v8::Isolate::GetCurrent()->GetCurrentContext(), x) .ToLocal(&result)"
    );
    result
}

#[inline]
pub unsafe fn compile_with_origin(
    source: Local<String>,
    origin_url: Local<String>,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    let isolate = Isolate::get_current();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::<Value>::from_local(origin_url),
            0,
            0,
            is_shared_cross_origin,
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
        script_source = ScriptCompilerSource::with_origin(
            source,
            origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
        Isolate::get_current_context(isolate),
        &raw mut script_source,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn compile_run_context(context: Local<Context>, source: *const i8) -> MaybeLocal<Value> {
    Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    )
}

#[inline]
pub unsafe fn compile_run_checked(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let source_string =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1));
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

/// Unlike run_js() in test-utils.h, compile_run() returns an empty handle instead
/// of crashing if the script throws.
#[inline]
pub unsafe fn compile_run(source: Local<String>) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(
        &Script::run(Local::<Script>::arrow(&v8_compile(source)), Isolate::get_current_context(Isolate::get_current())),
        &raw mut result,
    ) {
        return result;
    }
    Local::new()
}

#[inline]
pub unsafe fn compile_run_str(source: *const i8) -> Local<Value> { compile_run(v8_str(source)) }

#[inline]
pub unsafe fn expect_int32(code: *const i8, expected: i32) {
    let result = compile_run_str(code);
    check!(Value::is_int32(Local::<Value>::arrow(&raw const result)), c"result->IsInt32()");
    check_eq!(
        expected,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            Isolate::get_current_context(Isolate::get_current())
        )),
        c"expected == result->Int32Value(v8::Isolate::GetCurrent()->GetCurrentContext()) .FromJust()"
    );
}

#[inline]
pub unsafe fn expect_boolean(code: *const i8, expected: bool) {
    let result = compile_run_str(code);
    check!(Value::is_boolean(Local::<Value>::arrow(&raw const result)), c"result->IsBoolean()");
    check_eq_4!(
        expected,
        Value::boolean_value(Local::<Value>::arrow(&raw const result), Isolate::get_current()),
        c"expected == result->BooleanValue(v8::Isolate::GetCurrent())"
    );
}

#[inline]
pub unsafe fn enable_debugger(isolate: *mut Isolate) { set_debug_delegate(isolate, DUMMY_DELEGATE.p()); }

pub static DUMMY_DELEGATE: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: &raw const DEBUG_DELEGATE_VTABLE.0.0.slots as *const rt::Table });

#[inline]
pub unsafe fn disable_debugger(isolate: *mut Isolate) {
    set_debug_delegate(isolate, std::ptr::null_mut::<DebugDelegate>());
}

/// Process-wide ArrayBuffer allocator shared by all isolates that tests create
/// themselves (e.g. in TestWithPlatform-based fixtures).
#[inline]
pub unsafe fn default_array_buffer_allocator() -> *mut ArrayBufferAllocator {
    if DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR_GUARD.begin() {
        *DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR.p() = ArrayBufferAllocator::new_default_allocator();
        DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR_GUARD.end();
    }
    *DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR.p()
}

pub static DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR: rt::Global<*mut ArrayBufferAllocator> = rt::Global::zeroed();

pub static DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();
