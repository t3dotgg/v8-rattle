// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/corruption-harness.cc

use crate::instance_types;
use crate::copies::lib::istream::basic_istream;
use crate::imports::{abort, cerr, stderr};
use crate::include::v8_script;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::fstream::basic_ifstream;
use crate::lib::ios::ios_base;
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::memory::{UniquePtrPlatform, UniquePtrTracingController, allocator};
use crate::lib::ostream::{basic_ostream, flush, print_str};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::v8_fatal;
use crate::src::copies::lib::ostream::endl;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use rt::offset_of;

pub const BOGUS_TAGGED_VALUE: u32 = 1515870811;

pub unsafe fn report_exception(isolate: *mut Isolate, try_catch: *mut TryCatch) {
    let message = TryCatch::message(try_catch);
    rt::object!(
        message_str = Utf8Value::construct(
            isolate,
            Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const message)))
        )
    );
    basic_ostream::shl(print_str(cerr.p(), Utf8Value::deref(message_str)), Some(endl));
    Message::print_current_stack_trace(isolate, cerr.p(), None);
    basic_ostream::shl(cerr.p(), Some(flush));
}

pub unsafe fn read_file(path: *const i8, contents: *mut basic_string<i8>) -> bool {
    rt::object!(input = basic_ifstream::construct_with_s(path, ios_base::BINARY));
    if !basic_ifstream::is_open(input) {
        return false;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_first_i8_2(
            t.p(),
            istreambuf_iterator::from_istream(input as *mut basic_istream),
            istreambuf_iterator::new(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::assign_move(contents, t.live());
    }
    true
}

pub unsafe fn corrupt_script_source_and_abort(info: *const FunctionCallbackInfo<Value>) {
    if !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
        Isolate::throw_exception(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<38, 38>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"The first argument must be a function\0"),
                NewStringType::Normal,
            )),
        );
        return;
    }
    let func_arg = FunctionCallbackInfo::<Value>::index(info, 0).as_function();
    let target_function = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&raw const func_arg)).deref(),
    );
    let shared = JSFunction::shared(target_function.arrow());
    {
        rt::check!(
            is_script_heap_object(SharedFunctionInfo::script(shared.arrow())),
            v8_fatal,
            c"i::IsScript(shared->script())"
        );
    }
    let script =
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(shared.arrow()));
    HeapObject::relaxed_write_field_u32(
        script.arrow() as *mut HeapObject,
        offset_of!(Script, source),
        BOGUS_TAGGED_VALUE,
    );
    abort()
}

pub unsafe fn corrupt_sfi_and_abort(info: *const FunctionCallbackInfo<Value>) {
    if !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
        Isolate::throw_exception(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<38, 38>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"The first argument must be a function\0"),
                NewStringType::Normal,
            )),
        );
        return;
    }
    let func_arg = FunctionCallbackInfo::<Value>::index(info, 0).as_function();
    let target_function = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&raw const func_arg)).deref(),
    );
    HeapObject::relaxed_write_field_u32(
        target_function.arrow() as *mut HeapObject,
        offset_of!(JSFunction, shared_function_info),
        BOGUS_TAGGED_VALUE,
    );
    abort()
}

pub unsafe fn corrupt_object_map_and_abort(info: *const FunctionCallbackInfo<Value>) {
    if !Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
        Isolate::throw_exception(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<37, 37>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"The first argument must be an object\0"),
                NewStringType::Normal,
            )),
        );
        return;
    }
    let obj_arg = FunctionCallbackInfo::<Value>::index(info, 0).as_();
    let target_object = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj_arg)).deref();
    let invalid_instance_type = instance_types::LAST_TYPE.wrapping_add(1);
    HeapObject::write_field::<u16>(
        target_object.arrow() as *const HeapObject,
        offset_of!(Map, instance_type),
        invalid_instance_type,
    );
    // Point the object's Map slot at the object itself, so reading the Map
    // reads back the object, whose Map::instance_type slot we corrupted above.
    // A plain truncating cast yields the compressed low 32 bits with pointer
    // compression and the full pointer without it, which is what the Map slot
    // stores in each build.
    let corrupted = target_object.base.base.ptr() as u32;
    HeapObject::relaxed_write_field_u32(
        target_object.arrow() as *mut HeapObject,
        offset_of!(HeapObject, map),
        corrupted,
    );
    abort()
}

pub unsafe fn install_function(
    isolate: *mut Isolate,
    context: Local<Context>,
    name: *const i8,
    callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let function = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
        context,
        callback,
        Local::<Data>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ));
    let function_name =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1));
    Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
        context,
        Local::<Value>::from_local(function_name),
        Local::<Value>::from_local_function(function),
    )
    .check();
}

pub unsafe fn install_helpers(isolate: *mut Isolate, context: Local<Context>) {
    install_function(isolate, context, c"corruptScriptSourceAndAbort".as_ptr(), Some(corrupt_script_source_and_abort));
    install_function(isolate, context, c"corruptSFIAndAbort".as_ptr(), Some(corrupt_sfi_and_abort));
    install_function(isolate, context, c"corruptObjectMapAndAbort".as_ptr(), Some(corrupt_object_map_and_abort));
}

pub unsafe fn run_script(isolate: *mut Isolate, context: Local<Context>, script_path: *const i8) -> bool {
    rt::object!(basic_string<i8>, source_text = <basic_string<i8>>::construct());
    if !read_file(script_path, source_text) {
        rt::fprintf(*stderr.p(), c"corruption_harness: failed to read script file\n".as_ptr(), rt::va!());
        return false;
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        isolate,
        <basic_string<i8>>::c_str(source_text),
        NewStringType::Normal,
        <basic_string<i8>>::size(source_text) as i32,
    ));
    let resource_name = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        isolate,
        script_path,
        NewStringType::Normal,
        -1,
    ));
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::<Value>::from_local(resource_name),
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
    let mut script = Local::<v8_script::Script>::new();
    if !MaybeLocal::<v8_script::Script>::to_local(&v8_script::Script::compile(context, source, origin), &raw mut script)
    {
        report_exception(isolate, try_catch);
        return false;
    }
    let mut result = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(
        &v8_script::Script::run(Local::<v8_script::Script>::arrow(&raw const script), context),
        &raw mut result,
    ) {
        report_exception(isolate, try_catch);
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
    if !V8::initialize_icu_default_location(*argv.add(0), std::ptr::null::<i8>()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".as_ptr(), rt::va!());
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(
        UniquePtrPlatform,
        platform = new_default_platform(
            0,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply
        )
    );
    V8::initialize_platform(platform.get());
    V8::initialize();
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    let mut exit_code: i32 = 0;
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        install_helpers(isolate, context);
        if !run_script(isolate, context, options.script_path) {
            exit_code = 1;
        }
    }
    Isolate::dispose(isolate);
    V8::dispose();
    V8::dispose_platform();
    if !(*create_params).array_buffer_allocator.is_null() {
        ((**((*create_params).array_buffer_allocator as *const *const ArrayBufferAllocatorVtable)).delete)(
            (*create_params).array_buffer_allocator,
        );
    }
    exit_code
}
