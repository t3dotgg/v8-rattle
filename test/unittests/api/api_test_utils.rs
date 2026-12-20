// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-test-utils.h

use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_Integer, Local_Number, Local_ObjectTemplate, Local_String_,
    Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_i32;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{PersistentBase_Context, Persistent_Context};
use crate::include::v8_primitive::{Integer, Number, String_, new_string_type};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::debug::debug_interface::{DebugDelegate, DebugDelegate_VTABLE, SetDebugDelegate};

// A LocalContext holds a reference to a v8::Context and enters it for its
// lifetime.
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
    pub context_: Persistent_Context,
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
        global_template: Local_ObjectTemplate,
        global_object: Local_Value,
    ) {
        (*this).vptr = &raw const LocalContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Persistent_Context::new();
        (*this).isolate_ = isolate;
        Self::Initialize(this, extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local_ObjectTemplate,
        global_object: Local_Value,
    ) {
        Self::ctor_Isolate_ptr(this, Isolate::GetCurrent(), extensions, global_template, global_object);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const LocalContext_VTABLE.0.0.slots as *const rt::Table;
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            Context::Exit(Local_Context::op_arrow(&Local_Context::New_PersistentBase_Context_ref(
                (*this).isolate_,
                &raw const (*this).context_.base,
            )));
            PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        }
        Persistent_Context::dtor(&raw mut (*this).context_);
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
    pub unsafe fn local(this: *const Self) -> Local_Context {
        Local_Context::New_PersistentBase_Context_ref((*this).isolate_, &raw const (*this).context_.base)
    }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        extensions: *mut ExtensionConfiguration,
        global_template: Local_ObjectTemplate,
        global_object: Local_Value,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = Context::New(
            (*this).isolate_,
            extensions,
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new_Value(global_object),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase_Context::Reset_Context(&raw mut (*this).context_.base, (*this).isolate_, &raw const context);
        Context::Enter(Local_Context::op_arrow(&raw const context));
    }
}

#[inline]
pub unsafe fn v8_num(x: f64) -> Local_Number { Number::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_int(x: i32) -> Local_Integer { Integer::New(Isolate::GetCurrent(), x) }

#[inline]
pub unsafe fn v8_str(x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[inline]
pub unsafe fn v8_str_Isolate_ptr(isolate: *mut Isolate, x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

#[inline]
pub unsafe fn v8_compile(x: Local_String_) -> v8_Local_Script_c65f6 {
    let mut result = v8_Local_Script_c65f6::new();
    rt::check!(
        v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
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
    source: Local_String_,
    origin_url: Local_String_,
    is_shared_cross_origin: bool,
) -> v8_Local_Script_c65f6 {
    let isolate = Isolate::GetCurrent();
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        Local_Value::new_String_(origin_url),
        0,
        0,
        is_shared_cross_origin,
        -1,
        Local_Value::new(),
        false,
        false,
        false,
        Local_Data::new(),
    );
    let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        source,
        &raw const origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _script_source = rt::guard(&raw mut script_source);
    v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
        Isolate::GetCurrentContext(isolate),
        &raw mut script_source,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    ))
}

// Helper functions that compile and run the source.
#[inline]
pub unsafe fn CompileRun_Local_Context(context: Local_Context, source: *const i8) -> MaybeLocal_Value {
    Script::Run(
        v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    )
}

#[inline]
pub unsafe fn CompileRunChecked(isolate: *mut Isolate, source: *const i8) -> Local_Value {
    let source_string =
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1));
    let context = Isolate::GetCurrentContext(isolate);
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        source_string,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context))
}

// Unlike RunJS() in test-utils.h, CompileRun() returns an empty handle instead
// of crashing if the script throws.
#[inline]
pub unsafe fn CompileRun_Local_String_(source: Local_String_) -> Local_Value {
    let mut result = Local_Value::new();
    if MaybeLocal_Value::ToLocal_Value(
        &Script::Run(
            v8_Local_Script_c65f6::op_arrow(&v8_compile(source)),
            Isolate::GetCurrentContext(Isolate::GetCurrent()),
        ),
        &raw mut result,
    ) {
        return result;
    }
    Local_Value::new()
}

#[inline]
pub unsafe fn CompileRun(source: *const i8) -> Local_Value { CompileRun_Local_String_(v8_str(source)) }

#[inline]
pub unsafe fn ExpectInt32(code: *const i8, expected: i32) {
    let result = CompileRun(code);
    rt::check!(Value::IsInt32(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsInt32()");
    let _cmp = CmpEQImpl_i32_i32(
        expected,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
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
    rt::check!(Value::IsBoolean(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsBoolean()");
    let _cmp = CmpEQImpl_bool_bool(
        expected,
        Value::BooleanValue(Local_Value::op_arrow(&raw const result), Isolate::GetCurrent()),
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

// Process-wide ArrayBuffer allocator shared by all isolates that tests create
// themselves (e.g. in TestWithPlatform-based fixtures).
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
