// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/corruption-harness.cc

use crate::instance_types;
use crate::imports::{abort, cerr, stderr};
use crate::include::v8_script;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::fstream::ifstream;
use crate::lib::ios::ios_base;
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{flush_plain, print_str};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::v8_fatal;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub const BOGUS_TAGGED_VALUE: u32 = 1515870811;

pub unsafe fn report_exception(isolate: Ptr<Isolate>, try_catch: Ptr<TryCatch>) {
    let message = try_catch.message();
    rt::object!(message_str = Utf8Value::construct(isolate, Local::from_local(message.get())));
    print_str(cerr.p(), (*message_str).deref_mut()).shl(Some(endl_plain));
    Message::print_current_stack_trace(isolate, cerr.p(), None);
    cerr.p().shl(Some(flush_plain));
}

pub unsafe fn read_file(path: Ptr<i8>, contents: Ptr<string>) -> bool {
    rt::object!(input = ifstream::construct_with_value(path, ios_base::BINARY));
    if !input.is_open() {
        return false;
    }
    contents.assign_move(Ptr::to(
        &mut rt::scoped(string::with_first(
            istreambuf_iterator::from_istream(input.cast()),
            istreambuf_iterator::new(),
            rt::zeroed!(allocator<i8>),
        ))
        .0,
    ));
    true
}

pub unsafe fn corrupt_script_source_and_abort(info: Ptr<FunctionCallbackInfo<Value>>) {
    if !info.index(0).is_function() {
        info.get_isolate().throw_exception(Local::from_local(String::new_from_utf8_literal_with_type::<38, 38>(
            info.get_isolate(),
            Ptr::new(rt::literal(b"The first argument must be a function\0")),
            NewStringType::Normal,
        )));
        return;
    }
    let func_arg = info.index(0).as_function();
    let target_function = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(
        Utils::open_direct_handle_function(func_arg.deref()).deref(),
    );
    let shared = target_function.shared();
    {
        rt::check!(is_script_heap_object(shared.script()), v8_fatal, c"i::IsScript(shared->script())");
    }
    let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared.script());
    script.relaxed_write_field_u32(offset_of!(Script, source), BOGUS_TAGGED_VALUE);
    abort()
}

pub unsafe fn corrupt_script_source_and_abort_plain(p0: *const FunctionCallbackInfo<Value>) {
    corrupt_script_source_and_abort(Ptr::new(p0))
}

pub unsafe fn corrupt_sfi_and_abort(info: Ptr<FunctionCallbackInfo<Value>>) {
    if !info.index(0).is_function() {
        info.get_isolate().throw_exception(Local::from_local(String::new_from_utf8_literal_with_type::<38, 38>(
            info.get_isolate(),
            Ptr::new(rt::literal(b"The first argument must be a function\0")),
            NewStringType::Normal,
        )));
        return;
    }
    let func_arg = info.index(0).as_function();
    let target_function = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(
        Utils::open_direct_handle_function(func_arg.deref()).deref(),
    );
    target_function.relaxed_write_field_u32(offset_of!(JSFunction, shared_function_info), BOGUS_TAGGED_VALUE);
    abort()
}

pub unsafe fn corrupt_sfi_and_abort_plain(p0: *const FunctionCallbackInfo<Value>) {
    corrupt_sfi_and_abort(Ptr::new(p0))
}

pub unsafe fn corrupt_object_map_and_abort(info: Ptr<FunctionCallbackInfo<Value>>) {
    if !info.index(0).is_object() {
        info.get_isolate().throw_exception(Local::from_local(String::new_from_utf8_literal_with_type::<37, 37>(
            info.get_isolate(),
            Ptr::new(rt::literal(b"The first argument must be an object\0")),
            NewStringType::Normal,
        )));
        return;
    }
    let obj_arg = info.index(0).as_();
    let target_object = Utils::open_direct_handle_object(obj_arg.deref()).deref();
    let invalid_instance_type = instance_types::LAST_TYPE.wrapping_add(1);
    target_object.write_field::<u16>(offset_of!(Map, instance_type), invalid_instance_type);
    // Point the object's Map slot at the object itself, so reading the Map
    // reads back the object, whose Map::instance_type slot we corrupted above.
    // A plain truncating cast yields the compressed low 32 bits with pointer
    // compression and the full pointer without it, which is what the Map slot
    // stores in each build.
    let corrupted = target_object.base.base.ptr() as u32;
    target_object.relaxed_write_field_u32(offset_of!(HeapObject, map), corrupted);
    abort()
}

pub unsafe fn corrupt_object_map_and_abort_plain(p0: *const FunctionCallbackInfo<Value>) {
    corrupt_object_map_and_abort(Ptr::new(p0))
}

pub unsafe fn install_function(
    isolate: Ptr<Isolate>,
    context: Local<Context>,
    name: Ptr<i8>,
    callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let function = Ptr::to(&mut Function::make(
        context,
        callback,
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked();
    let function_name =
        Ptr::to(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1)).to_local_checked();
    context.global().set(context, Local::from_local(function_name), Local::from_local_function(function)).check();
}

pub unsafe fn install_helpers(isolate: Ptr<Isolate>, context: Local<Context>) {
    install_function(isolate, context, c"corruptScriptSourceAndAbort".p(), Some(corrupt_script_source_and_abort_plain));
    install_function(isolate, context, c"corruptSFIAndAbort".p(), Some(corrupt_sfi_and_abort_plain));
    install_function(isolate, context, c"corruptObjectMapAndAbort".p(), Some(corrupt_object_map_and_abort_plain));
}

pub unsafe fn run_script(isolate: Ptr<Isolate>, context: Local<Context>, script_path: Ptr<i8>) -> bool {
    rt::scoped!(string, source_text = string::new());
    if !read_file(script_path, source_text.p()) {
        rt::fprintf(*stderr.p(), c"corruption_harness: failed to read script file\n".p(), rt::va!());
        return false;
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let source = Ptr::to(&mut String::new_from_utf8(
        isolate,
        source_text.c_str(),
        NewStringType::Normal,
        source_text.size() as i32,
    ))
    .to_local_checked();
    let resource_name =
        Ptr::to(&mut String::new_from_utf8(isolate, script_path, NewStringType::Normal, -1)).to_local_checked();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::from_local(resource_name),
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
    let mut script = Local::<v8_script::Script>::new();
    if !v8_script::Script::compile(context, source, origin).to_local(script.p()) {
        report_exception(isolate, try_catch);
        return false;
    }
    let mut result = Local::<Value>::new();
    if !script.run(context).to_local(result.p()) {
        report_exception(isolate, try_catch);
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub script_path: Ptr<i8>,
}

impl Options {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_path: Ptr::null() } }
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    let mut options = Options::new();
    if argc != 2 {
        rt::fprintf(*stderr.p(), c"Usage: %s <script>\n".p(), rt::va!(*argv.add(0)));
        return 1;
    }
    options.script_path = *argv.add(1);
    if !V8::initialize_icu_default_location(*argv.add(0), Ptr::null()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".p(), rt::va!());
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
    V8::initialize_platform(platform.get());
    V8::initialize();
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    let mut exit_code: i32 = 0;
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        install_helpers(isolate, context);
        if !run_script(isolate, context, options.script_path) {
            exit_code = 1;
        }
    }
    isolate.dispose();
    V8::dispose();
    V8::dispose_platform();
    if !create_params.array_buffer_allocator.is_null() {
        create_params.array_buffer_allocator.delete();
    }
    exit_code
}
