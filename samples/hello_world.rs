// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From samples/hello-world.cc

use crate::imports::stderr;
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_u32;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::src::libplatform::default_platform::NewDefaultPlatform;

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    // Initialize V8.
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
    // Create a new Isolate and make it the current one.
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
    let isolate = Isolate::New(create_params);
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        // Create a stack-allocated handle scope.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // Create a new context.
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
        // Enter the context for compiling and running the hello world script.
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            // Create a string containing the JavaScript source code.
            let source = String_::NewFromUtf8Literal_21(
                isolate,
                c"'Hello' + ', World!'".as_ptr() as *const [i8; 21],
                new_string_type::kNormal,
            );
            // Compile the source code.
            let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
                context,
                source,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            // Run the script to get the result.
            let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context,
            ));
            // Convert the result to an UTF8 string and print it.
            let mut utf8 = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut utf8, isolate, result);
            let _utf8 = rt::guard(&raw mut utf8);
            rt::printf(c"%s\n".as_ptr(), rt::va!(String__Utf8Value::op_deref(&raw mut utf8)));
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
        let source = String_::NewFromUtf8Literal_487(isolate, main__csource.p(), new_string_type::kNormal);
        // Compile the source code.
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        // Run the script to get the result.
        let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const script),
            context,
        ));
        // Convert the result to a uint32 and print it.
        let number = Maybe_u32::ToChecked(&Value::Uint32Value(Local_Value::op_arrow(&raw const result), context));
        rt::printf(c"3 + 4 = %u\n".as_ptr(), rt::va!(number));
    }
    // Dispose the isolate and tear down V8.
    Isolate::Dispose(isolate);
    V8::Dispose();
    V8::DisposePlatform();
    if !(*create_params).array_buffer_allocator.is_null() {
        ((**((*create_params).array_buffer_allocator as *const *const ArrayBuffer_Allocator_vtable)).delete)(
            (*create_params).array_buffer_allocator,
        );
    }
    0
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
pub static main__csource: rt::Const<[i8; 487]> = rt::Const::new(unsafe {
    rt::chars(b"\n        let bytes = new Uint8Array([\n          0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x07, 0x01,\n          0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07,\n          0x07, 0x01, 0x03, 0x61, 0x64, 0x64, 0x00, 0x00, 0x0a, 0x09, 0x01,\n          0x07, 0x00, 0x20, 0x00, 0x20, 0x01, 0x6a, 0x0b\n        ]);\n        let module = new WebAssembly.Module(bytes);\n        let instance = new WebAssembly.Instance(module);\n        instance.exports.add(3, 4);\n      ")
});
