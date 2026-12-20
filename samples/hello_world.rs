// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From samples/hello-world.cc

use crate::imports::stderr;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrPlatform, UniquePtrTracingController};
use crate::src::libplatform::default_platform::new_default_platform;

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    // Initialize V8.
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
    // Create a new Isolate and make it the current one.
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        // Create a stack-allocated handle scope.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // Create a new context.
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
        // Enter the context for compiling and running the hello world script.
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // Create a string containing the JavaScript source code.
            let source = String::new_from_utf8_literal_with_type::<21, 21>(
                isolate,
                rt::literal(b"'Hello' + ', World!'\0"),
                NewStringType::Normal,
            );
            // Compile the source code.
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                context,
                source,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            // Run the script to get the result.
            let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                context,
            ));
            // Convert the result to an UTF8 string and print it.
            rt::object!(utf8 = Utf8Value::construct(isolate, result));
            rt::printf(c"%s\n".as_ptr(), rt::va!(Utf8Value::deref(utf8)));
        }
        // Use the JavaScript API to generate a WebAssembly module.
        //
        // |bytes| contains the binary format for the following module:
        //
        //     (func (export "add") (param i32 i32) (result i32)
        //       get_local 0
        //       get_local 1
        //       i32.add)
        //
        // Create a string containing the JavaScript source code.
        let source =
            String::new_from_utf8_literal_with_type::<487, 487>(isolate, MAIN_CSOURCE.p(), NewStringType::Normal);
        // Compile the source code.
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        // Run the script to get the result.
        let result =
            MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context));
        // Convert the result to a uint32 and print it.
        let number = Maybe::<u32>::to_checked(&Value::uint32_value(Local::<Value>::arrow(&raw const result), context));
        rt::printf(c"3 + 4 = %u\n".as_ptr(), rt::va!(number));
    }
    // Dispose the isolate and tear down V8.
    Isolate::dispose(isolate);
    V8::dispose();
    V8::dispose_platform();
    if !(*create_params).array_buffer_allocator.is_null() {
        ((**((*create_params).array_buffer_allocator as *const *const ArrayBufferAllocatorVtable)).delete)(
            (*create_params).array_buffer_allocator,
        );
    }
    0
}

/// Use the JavaScript API to generate a WebAssembly module.
///
/// |bytes| contains the binary format for the following module:
///
///     (func (export "add") (param i32 i32) (result i32)
///       get_local 0
///       get_local 1
///       i32.add)
///
pub static MAIN_CSOURCE: rt::Const<[i8; 487]> = rt::Const::new(unsafe {
    rt::chars(b"\n        let bytes = new Uint8Array([\n          0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,\n          0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07,\n          0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0a, 0x09, 0x01,\n          0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6a, 0x0b\n        ]);\n        let module = new WebAssembly.Module(bytes);\n        let instance = new WebAssembly.Instance(module);\n        instance.exports.add(3, 4);\n      ")
});
