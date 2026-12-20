// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-test-utils.h

use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Integer, Number, String_, new_string_type};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::debug::debug_interface::{DebugDelegate, DebugDelegate_VTABLE, SetDebugDelegate};

// -----------------------------------------------------------------------------
// Context and script helpers that work on the isolate entered on the current
// thread.

/// A LocalContext holds a reference to a v8::Context and enters it for its
/// lifetime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext_vtable {
    pub destroy: unsafe fn(*mut LocalContext),
    pub delete: unsafe fn(*mut LocalContext),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalContext {
    pub vptr: *const rt::Table,
    pub context_: Persistent<Context>,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for LocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalContext) { LocalContext::dtor(this) }
}

pub static LocalContext_VTABLE: rt::Const<(rt::VTable<LocalContext_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalContext_vtable {
        destroy: LocalContext::dtor,
        delete: |p0| unsafe {
            LocalContext::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LocalContext {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        (*this).vptr = &raw const LocalContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Persistent::<Context>::new();
        (*this).isolate_ = isolate;
        Self::Initialize(this, extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        Self::ctor_Isolate_ptr(this, Isolate::GetCurrent(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const LocalContext_VTABLE.0.0.slots as *const rt::Table;
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            Context::Exit(Local::<Context>::op_arrow(&Local::<Context>::v8_New_Isolate_ptr_T_4951b(
                (*this).isolate_,
                &raw const (*this).context_.base,
            )));
            PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        }
        Persistent::<Context>::dtor(&raw mut (*this).context_);
    }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Context {
        ValueHelper::HandleAsValue_Persistent_c05f(&raw const (*this).context_)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn local(this: *const Self) -> Local<Context> {
        Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base)
    }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local<ObjectTemplate>,
        global_object: Local<Value>,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = Context::New(
            (*this).isolate_,
            extensions,
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::v8_new_T_741_65e77(global_object),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            (*this).isolate_,
            &raw const context,
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
    }
}

#[inline]
pub unsafe fn v8_num(x: f64) -> Local<Number> { Number::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_int(x: i32) -> Local<Integer> { Integer::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_Isolate_ptr(isolate: *mut Isolate, x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

#[inline]
pub unsafe fn v8_compile(x: Local<String_>) -> Local<Script> {
    let mut result = Local::<Script>::new();
    rt::check!(
        MaybeLocal::<Script>::v8_ToLocal_T_const_756_2b9e9(
            &Script::Compile(
                Isolate::GetCurrentContext(Isolate::GetCurrent()),
                x,
                std::ptr::null_mut::<ScriptOrigin>()
            ),
            &raw mut result
        ),
        V8_Fatal,
        c"v8::Script::Compile(v8::Isolate::GetCurrent()->GetCurrentContext(), x) .ToLocal(&result)"
    );
    result
}

#[inline]
pub unsafe fn CompileWithOrigin(
    source: Local<String_>,
    origin_url: Local<String_>,
    is_shared_cross_origin: bool,
) -> Local<Script> {
    let isolate = Isolate::GetCurrent();
    rt::local!(origin, ScriptOrigin);
    ScriptOrigin::ctor(
        origin,
        Local::<Value>::new_T_373::<String_>(origin_url),
        0,
        0,
        is_shared_cross_origin,
        -1,
        Local::<Value>::new(),
        false,
        false,
        false,
        Local::<Data>::new(),
    );
    let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        source,
        origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _script_source = rt::guard(&raw mut script_source);
    MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
        Isolate::GetCurrentContext(isolate),
        &raw mut script_source,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    ))
}

/// Helper functions that compile and run the source.
#[inline]
pub unsafe fn CompileRun_Local_Context(context: Local<Context>, source: *const i8) -> MaybeLocal<Value> {
    Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    )
}

#[inline]
pub unsafe fn CompileRunChecked(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let source_string =
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1));
    let context = Isolate::GetCurrentContext(isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context))
}

/// Unlike RunJS() in test-utils.h, CompileRun() returns an empty handle instead
/// of crashing if the script throws.
#[inline]
pub unsafe fn CompileRun_Local_String_(source: Local<String_>) -> Local<Value> {
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Script::Run(Local::<Script>::op_arrow(&v8_compile(source)), Isolate::GetCurrentContext(Isolate::GetCurrent())),
        &raw mut result,
    ) {
        return result;
    }
    Local::<Value>::new()
}

#[inline]
pub unsafe fn CompileRun(source: *const i8) -> Local<Value> { CompileRun_Local_String_(v8_str(source)) }

#[inline]
pub unsafe fn ExpectInt32(code: *const i8, expected: i32) {
    let result = CompileRun(code);
    rt::check!(Value::IsInt32(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsInt32()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        expected,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&raw const result),
            Isolate::GetCurrentContext(Isolate::GetCurrent()),
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"expected == result->Int32Value(v8::Isolate::GetCurrent()->GetCurrentContext()) .FromJust()"
    );
}

#[inline]
pub unsafe fn ExpectBoolean(code: *const i8, expected: bool) {
    let result = CompileRun(code);
    rt::check!(Value::IsBoolean(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsBoolean()");
    let _cmp = CmpEQImpl_bool_bool(
        expected,
        Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), Isolate::GetCurrent()),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == result->BooleanValue(v8::Isolate::GetCurrent())");
}

#[inline]
pub unsafe fn EnableDebugger(isolate: *mut Isolate) { SetDebugDelegate(isolate, EnableDebugger_dummy_delegate.p()); }

pub static EnableDebugger_dummy_delegate: rt::Global<DebugDelegate> =
    rt::Global::new(DebugDelegate { vptr: &raw const DebugDelegate_VTABLE.0.0.slots as *const rt::Table });

#[inline]
pub unsafe fn DisableDebugger(isolate: *mut Isolate) {
    SetDebugDelegate(isolate, std::ptr::null_mut::<DebugDelegate>());
}

/// Process-wide ArrayBuffer allocator shared by all isolates that tests create
/// themselves (e.g. in TestWithPlatform-based fixtures).
#[inline]
pub unsafe fn DefaultArrayBufferAllocator() -> *mut ArrayBuffer_Allocator {
    if DefaultArrayBufferAllocator_allocator_guard.begin() {
        *DefaultArrayBufferAllocator_allocator.p() = ArrayBuffer_Allocator::NewDefaultAllocator();
        DefaultArrayBufferAllocator_allocator_guard.end();
    }
    *DefaultArrayBufferAllocator_allocator.p()
}

pub static DefaultArrayBufferAllocator_allocator: rt::Global<*mut ArrayBuffer_Allocator> = rt::Global::zeroed();

pub static DefaultArrayBufferAllocator_allocator_guard: rt::StaticGuard = rt::StaticGuard::new();
