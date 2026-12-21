// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-test-utils.h

use std::ptr;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{Integer, NewStringType, Number, String};
use crate::include::v8_script::{NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::src::base::logging::{check, check_eq};
use crate::src::debug::debug_interface::{DEBUG_DELEGATE_VTABLE, DebugDelegate, set_debug_delegate};
use crate::src::execution::isolate;
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// Context and script helpers that work on the isolate entered on the current
// thread.

/// A LocalContext holds a reference to a v8::Context and enters it for its
/// lifetime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext {
    pub vptr: Ptr<rt::Table>,
    pub context: Persistent<Context>,
    pub isolate: Ptr<Isolate>,
}

impl LocalContext {
    #[inline]
    pub unsafe fn construct_with_isolate(
        &self,
        isolate: Ptr<Isolate>,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(LOCAL_CONTEXT_VTABLE));
        self.m().context = Persistent::<Context>::new();
        self.m().isolate = isolate;
        self.initialize(extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        self.construct_with_isolate(Isolate::get_current(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCAL_CONTEXT_VTABLE));
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            Local::make_persistent_base(self.isolate, self.context.base.p()).exit();
            self.context.reset();
        }
        self.context.destroy();
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Context> { ValueHelper::handle_as_value_persistent(self.context.p()) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }

    #[inline]
    pub unsafe fn local(&self) -> Local<Context> { Local::make_persistent_base(self.isolate, self.context.base.p()) }

    #[inline]
    pub unsafe fn initialize(
        &self,
        extensions: Ptr<ExtensionConfiguration>,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = Context::make(
            self.isolate,
            extensions,
            MaybeLocal::from_local(global_template),
            MaybeLocal::from_local(global_object),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context.reset_with_isolate(self.isolate, context.p());
        context.enter();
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
    unsafe fn destroy(this: *mut LocalContext) { LocalContext::destroy(&*this) }
}

pub static LOCAL_CONTEXT_VTABLE: rt::Const<(rt::VTable<LocalContextVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalContextVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[inline]
pub unsafe fn v8_num(x: f64) -> Local<Number> { Number::make_f64(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_int(x: i32) -> Local<Integer> { Integer::make(Isolate::get_current(), x) }

#[inline]
pub unsafe fn v8_str(x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), x, NewStringType::Normal, -1)).to_local_checked()
}

#[inline]
pub unsafe fn v8_str_isolate(isolate: Ptr<Isolate>, x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1)).to_local_checked()
}

#[inline]
pub unsafe fn v8_compile(x: Local<String>) -> Local<Script> {
    let mut result = Local::<Script>::new();
    check!(
        Script::compile(Isolate::get_current().get_current_context(), x, Ptr::null()).to_local(result.p()),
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
            Local::from_local(origin_url),
            0,
            0,
            is_shared_cross_origin,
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
        script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
    );
    Ptr::to(&mut ScriptCompiler::compile(
        isolate.get_current_context(),
        script_source.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
    .to_local_checked()
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn compile_run_context(context: Local<Context>, source: Ptr<i8>) -> MaybeLocal<Value> {
    Ptr::to(&mut Script::compile(context, v8_str(source), Ptr::null())).to_local_checked().run(context)
}

#[inline]
pub unsafe fn compile_run_checked(isolate: Ptr<Isolate>, source: Ptr<i8>) -> Local<Value> {
    let source_string =
        Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked();
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(context, source_string, Ptr::null())).to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

/// Unlike run_js() in test-utils.h, compile_run() returns an empty handle instead
/// of crashing if the script throws.
#[inline]
pub unsafe fn compile_run(source: Local<String>) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if v8_compile(source).run(Isolate::get_current().get_current_context()).to_local(result.p()) {
        return result;
    }
    Local::new()
}

#[inline]
pub unsafe fn compile_run_str(source: Ptr<i8>) -> Local<Value> { compile_run(v8_str(source)) }

#[inline]
pub unsafe fn expect_int32(code: Ptr<i8>, expected: i32) {
    let result = compile_run_str(code);
    check!(result.is_int32(), c"result->IsInt32()");
    check_eq!(
        expected,
        Ptr::to(&mut result.int32_value(Isolate::get_current().get_current_context())).from_just_move(),
        c"expected == result->Int32Value(v8::Isolate::GetCurrent()->GetCurrentContext()) .FromJust()"
    );
}

#[inline]
pub unsafe fn expect_boolean(code: Ptr<i8>, expected: bool) {
    let result = compile_run_str(code);
    check!(result.is_boolean(), c"result->IsBoolean()");
    check_eq!(
        expected,
        result.boolean_value(Isolate::get_current()),
        c"expected == result->BooleanValue(v8::Isolate::GetCurrent())"
    );
}

#[inline]
pub unsafe fn enable_debugger(isolate: Ptr<Isolate>) { set_debug_delegate(isolate, DUMMY_DELEGATE.p()); }

pub static DUMMY_DELEGATE: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: Ptr::new(rt::table!(DEBUG_DELEGATE_VTABLE)) });

#[inline]
pub unsafe fn disable_debugger(isolate: Ptr<Isolate>) { set_debug_delegate(isolate, Ptr::null()); }

/// Process-wide ArrayBuffer allocator shared by all isolates that tests create
/// themselves (e.g. in TestWithPlatform-based fixtures).
#[inline]
pub unsafe fn default_array_buffer_allocator() -> Ptr<ArrayBufferAllocator> {
    if DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR_GUARD.begin() {
        *DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR.p().m() = ArrayBufferAllocator::new_default_allocator();
        DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR_GUARD.end();
    }
    *DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR.p()
}

pub static DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR: rt::Global<Ptr<ArrayBufferAllocator>> = rt::Global::zeroed();

pub static DEFAULT_ARRAY_BUFFER_ALLOCATOR_ALLOCATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();
