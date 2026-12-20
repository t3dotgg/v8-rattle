// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/corruption-harness.cc

use crate::imports::{abort, cerr, stderr};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_Function, Local_Message, Local_Object, Local_Value,
    MaybeLocal_Function, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_value::Value;
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::fstream::ifstream;
use crate::lib::ios::ios_base;
use crate::lib::istream::istream;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::src::objects::casting::{Cast_JSFunction_JSReceiver_Tagged, Cast_Script_HeapObject_Tagged};
use crate::src::objects::heap_object::{HeapObject, IsScript_Tagged_HeapObject};
use crate::src::objects::instance_type::LAST_TYPE;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged_JSReceiver;
use std::mem::offset_of;

pub const kBogusTaggedValue: u32 = 1515870811;

pub unsafe fn ReportException(isolate: *mut Isolate, try_catch: *mut TryCatch) {
    let message = TryCatch::Message(try_catch);
    let mut message_str = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut message_str,
        isolate,
        Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const message))),
    );
    let _message_str = rt::guard(&raw mut message_str);
    ostream::__Cr_op_shl_fn_54236(
        op_shl_char_traits_i8_i8_ptr(cerr.p(), String__Utf8Value::op_deref(&raw mut message_str)),
        Some(endl_i8_char_traits_i8),
    );
    Message::PrintCurrentStackTrace(isolate, cerr.p(), None);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
}

pub unsafe fn ReadFile(path: *const i8, contents: *mut string) -> bool {
    rt::large!(input, ifstream);
    ifstream::ctor(input, path, ios_base::binary);
    let _input = rt::guard(input);
    if !ifstream::is_open(input) {
        return false;
    }
    {
        rt::temp!(t_1, string);
        string::ctor_istreambuf_iterator_i8_0(
            t_1.p(),
            istreambuf_iterator_i8::__Cr_new_istream_ref_f909f(input as *mut istream),
            istreambuf_iterator_i8::__Cr_new_50368(),
            rt::zeroed!(allocator_i8),
        );
        string::__Cr_op_assign_string_ref_7549b(contents, t_1.live())
    };
    true
}

pub unsafe fn CorruptScriptSourceAndAbort(info: *const FunctionCallbackInfo_Value) {
    if !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
        Isolate::ThrowException(
            FunctionCallbackInfo_Value::GetIsolate(info),
            Local_Value::new_String_(String_::NewFromUtf8Literal_38(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"The first argument must be a function".as_ptr() as *const [i8; 38],
                new_string_type::kNormal,
            )),
        );
        return;
    }
    let func_arg: Local_Function = FunctionCallbackInfo_Value::op_index(info, 0).As_Function();
    let target_function = Cast_JSFunction_JSReceiver_Tagged(
        Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const func_arg), false).op_deref(),
        SourceLocation::CurrentIfDebug(),
    );
    let shared = JSFunction::shared(target_function.op_arrow());
    rt::check!(
        IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow())),
        V8_Fatal,
        c"i::IsScript(shared->script())"
    );
    let script =
        Cast_Script_HeapObject_Tagged(SharedFunctionInfo::script(shared.op_arrow()), SourceLocation::CurrentIfDebug());
    HeapObject::Relaxed_WriteField_u32(
        script.op_arrow() as *mut HeapObject,
        offset_of!(Script, source_),
        kBogusTaggedValue,
    );
    abort()
}

pub unsafe fn CorruptSFIAndAbort(info: *const FunctionCallbackInfo_Value) {
    if !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
        Isolate::ThrowException(
            FunctionCallbackInfo_Value::GetIsolate(info),
            Local_Value::new_String_(String_::NewFromUtf8Literal_38(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"The first argument must be a function".as_ptr() as *const [i8; 38],
                new_string_type::kNormal,
            )),
        );
        return;
    }
    let func_arg: Local_Function = FunctionCallbackInfo_Value::op_index(info, 0).As_Function();
    let target_function = Cast_JSFunction_JSReceiver_Tagged(
        Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const func_arg), false).op_deref(),
        SourceLocation::CurrentIfDebug(),
    );
    HeapObject::Relaxed_WriteField_u32(
        &raw mut (*target_function.op_arrow()).base.base.base.base,
        offset_of!(JSFunction, shared_function_info_),
        kBogusTaggedValue,
    );
    abort()
}

pub unsafe fn CorruptObjectMapAndAbort(info: *const FunctionCallbackInfo_Value) {
    if !Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
        Isolate::ThrowException(
            FunctionCallbackInfo_Value::GetIsolate(info),
            Local_Value::new_String_(String_::NewFromUtf8Literal_37(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"The first argument must be an object".as_ptr() as *const [i8; 37],
                new_string_type::kNormal,
            )),
        );
        return;
    }
    let obj_arg: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
    let target_object: Tagged_JSReceiver =
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj_arg), false).op_deref();
    let kInvalidInstanceType = (LAST_TYPE as i32 + 1) as u16;
    HeapObject::WriteField_u16(
        target_object.op_arrow() as *const HeapObject,
        offset_of!(Map, instance_type_),
        kInvalidInstanceType,
    );
    // Point the object's Map slot at the object itself, so reading the Map
    // reads back the object, whose Map::instance_type_ slot we corrupted above.
    // A plain truncating cast yields the compressed low 32 bits with pointer
    // compression and the full pointer without it, which is what the Map slot
    // stores in each build.
    let corrupted = target_object.base.base.ptr() as u32;
    HeapObject::Relaxed_WriteField_u32(
        target_object.op_arrow() as *mut HeapObject,
        offset_of!(HeapObject, map_),
        corrupted,
    );
    abort()
}

pub unsafe fn InstallFunction(
    isolate: *mut Isolate,
    context: Local_Context,
    name: *const i8,
    callback: Option<unsafe fn(*const FunctionCallbackInfo_Value)>,
) {
    let function = MaybeLocal_Function::ToLocalChecked(&mut Function::New(
        context,
        callback,
        Local_Data::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
    ));
    let function_name =
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, name, new_string_type::kNormal, -1));
    Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
        context,
        Local_Value::new_String_(function_name),
        Local_Value::new_Function(function),
    )
    .Check();
}

pub unsafe fn InstallHelpers(isolate: *mut Isolate, context: Local_Context) {
    InstallFunction(isolate, context, c"corruptScriptSourceAndAbort".as_ptr(), Some(CorruptScriptSourceAndAbort));
    InstallFunction(isolate, context, c"corruptSFIAndAbort".as_ptr(), Some(CorruptSFIAndAbort));
    InstallFunction(isolate, context, c"corruptObjectMapAndAbort".as_ptr(), Some(CorruptObjectMapAndAbort));
}

pub unsafe fn RunScript(isolate: *mut Isolate, context: Local_Context, script_path: *const i8) -> bool {
    let mut source_text = rt::room!(string);
    string::ctor(&raw mut source_text);
    let _source_text = rt::guard(&raw mut source_text);
    if !ReadFile(script_path, &raw mut source_text) {
        rt::fprintf(*stderr.p(), c"corruption_harness: failed to read script file\n".as_ptr(), rt::va!());
        return false;
    }
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    let source = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        isolate,
        string::c_str(&raw const source_text),
        new_string_type::kNormal,
        string::size(&raw const source_text) as i32,
    ));
    let resource_name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        isolate,
        script_path,
        new_string_type::kNormal,
        -1,
    ));
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        Local_Value::new_String_(resource_name),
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
    let mut script = v8_Local_Script_c65f6::new();
    if !v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
        &crate::include::v8_script::Script::Compile(context, source, &raw mut origin),
        &raw mut script,
    ) {
        ReportException(isolate, &raw mut try_catch);
        return false;
    }
    let mut result = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(
        &crate::include::v8_script::Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context),
        &raw mut result,
    ) {
        ReportException(isolate, &raw mut try_catch);
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub script_path: *const i8,
}

impl Options {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_path: std::ptr::null::<i8>() } }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut options = Options::new();
    if argc != 2 {
        rt::fprintf(*stderr.p(), c"Usage: %s <script>\n".as_ptr(), rt::va!(*argv.add(0)));
        return 1;
    }
    options.script_path = *argv.add(1);
    if !V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".as_ptr(), rt::va!());
        return 1;
    }
    V8::InitializeExternalStartupData(*argv.add(0));
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::Initialize();
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
    let isolate = Isolate::New(create_params);
    let mut exit_code: i32 = 0;
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        InstallHelpers(isolate, context);
        if !RunScript(isolate, context, options.script_path) {
            exit_code = 1;
        }
    }
    Isolate::Dispose(isolate);
    V8::Dispose();
    V8::DisposePlatform();
    if !(*create_params).array_buffer_allocator.is_null() {
        ((**((*create_params).array_buffer_allocator as *const *const ArrayBuffer_Allocator_vtable)).delete)(
            (*create_params).array_buffer_allocator,
        );
    }
    exit_code
}
