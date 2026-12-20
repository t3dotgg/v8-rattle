// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From samples/shell.cc

use crate::imports::{exit, fclose, ferror, fflush, fopen, fseek, ftell, rewind, stderr, stdin, stdout, strcmp, strncmp};
use crate::include::libplatform::libplatform::{
    idle_task_support, in_process_stack_dumping, message_loop_behavior, priority_mode,
};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::src::libplatform::default_platform::{NewDefaultPlatform, PumpMessageLoop};

pub static run_shell: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    if !V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".as_ptr(), rt::va!());
        return 1;
    }
    V8::InitializeExternalStartupData(*argv.add(0));
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_157(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::SetFlagsFromCommandLine(&raw mut argc, argv, true);
    V8::Initialize();
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
    let isolate = Isolate::New(create_params);
    *run_shell.p() = argc == 1;
    let result: i32;
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        rt::local!(context, Global<Context>);
        CreateShellContext(context, isolate);
        let _context = rt::guard(context);
        if (*context).base.base.IsEmpty() {
            rt::fprintf(*stderr.p(), c"Error creating context\n".as_ptr(), rt::va!());
            return 1;
        }
        result = RunMain(isolate, context, platform.get(), argc, argv);
        if *run_shell.p() {
            RunShell(isolate, context, platform.get());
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
    result
}

/// Extracts a C string from a V8 Utf8Value.
pub unsafe fn ToCString(value: *const String__Utf8Value) -> *const i8 {
    if !String__Utf8Value::op_deref_const(value).is_null() {
        String__Utf8Value::op_deref_const(value)
    } else {
        c"<string conversion failed>".as_ptr()
    }
}

// *
// This sample program shows how to implement a simple javascript shell
// based on V8.  This includes initializing V8 with command line options,
// creating global functions, compiling and executing strings.
//
// For a more sophisticated shell, consider using the debug shell D8.

/// Creates a new execution environment containing the built-in
/// functions.
pub unsafe fn CreateShellContext(ret: *mut Global<Context>, isolate: *mut Isolate) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Create a template for the global object.
    let global = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    // Bind the global 'print' function to the C++ Print callback.
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"print".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(Print),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    // Bind the global 'read' function to the C++ Read callback.
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"read".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(Read),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    // Bind the global 'load' function to the C++ Load callback.
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"load".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(Load),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    // Bind the 'quit' function
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"quit".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(Quit),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    // Bind the 'version' function
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"version".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(Version),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    // Return the context.
    let context = Context::New(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *ret = Global::<Context>::new_Isolate_ptr_T_367(isolate, context);
}

/// The callback that is invoked by v8 whenever the JavaScript 'print'
/// function is called.  Prints its arguments on stdout separated by
/// spaces and ending with a newline.
pub unsafe fn Print(info: *const FunctionCallbackInfo<Value>) {
    let mut first = true;
    let mut i: i32 = 0;
    while i < FunctionCallbackInfo::<Value>::Length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)));
            if first {
                first = false;
            } else {
                rt::printf(c" ".as_ptr(), rt::va!());
            }
            rt::local!(str_, String__Utf8Value);
            String__Utf8Value::ctor(
                str_,
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, i),
            );
            let _str = rt::guard(str_);
            let cstr = ToCString(str_);
            rt::printf(c"%s".as_ptr(), rt::va!(cstr));
        }
        i = i.wrapping_add(1);
    }
    rt::printf(c"\n".as_ptr(), rt::va!());
    fflush(*stdout.p());
}

/// The callback that is invoked by v8 whenever the JavaScript 'read'
/// function is called.  This function loads the content of the file named in
/// the argument into a JavaScript string.
pub unsafe fn Read(info: *const FunctionCallbackInfo<Value>) {
    if FunctionCallbackInfo::<Value>::Length(info) != 1 {
        Isolate::ThrowError_i8_array_ref::<15, 15>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Bad parameters".as_ptr() as *const [i8; 15],
        );
        return;
    }
    rt::local!(file, String__Utf8Value);
    String__Utf8Value::ctor(
        file,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0),
    );
    let _file = rt::guard(file);
    if String__Utf8Value::op_deref(file).is_null() {
        Isolate::ThrowError_i8_array_ref::<19, 19>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Error loading file".as_ptr() as *const [i8; 19],
        );
        return;
    }
    let mut source = Local::<String_>::new();
    if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
        &ReadFile(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            String__Utf8Value::op_deref(file),
        ),
        &raw mut source,
    ) {
        Isolate::ThrowError_i8_array_ref::<19, 19>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Error loading file".as_ptr() as *const [i8; 19],
        );
        return;
    }
    ReturnValue::<Value>::Set_T::<String_>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        source,
    );
}

/// The callback that is invoked by v8 whenever the JavaScript 'load'
/// function is called.  Loads, compiles and executes its argument
/// JavaScript file.
pub unsafe fn Load(info: *const FunctionCallbackInfo<Value>) {
    let mut i: i32 = 0;
    while i < FunctionCallbackInfo::<Value>::Length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)));
            rt::local!(file, String__Utf8Value);
            String__Utf8Value::ctor(
                file,
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, i),
            );
            let _file = rt::guard(file);
            if String__Utf8Value::op_deref(file).is_null() {
                Isolate::ThrowError_i8_array_ref::<19, 19>(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    c"Error loading file".as_ptr() as *const [i8; 19],
                );
                return;
            }
            let mut source = Local::<String_>::new();
            if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
                &ReadFile(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    String__Utf8Value::op_deref(file),
                ),
                &raw mut source,
            ) {
                Isolate::ThrowError_i8_array_ref::<19, 19>(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    c"Error loading file".as_ptr() as *const [i8; 19],
                );
                return;
            }
            if !ExecuteString(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                source,
                FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, i),
                false,
                false,
            ) {
                Isolate::ThrowError_i8_array_ref::<21, 21>(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    c"Error executing file".as_ptr() as *const [i8; 21],
                );
                return;
            }
        }
        i = i.wrapping_add(1);
    }
}

/// The callback that is invoked by v8 whenever the JavaScript 'quit'
/// function is called.  Quits.
pub unsafe fn Quit(info: *const FunctionCallbackInfo<Value>) {
    // If not arguments are given info[0] will yield undefined which
    // converts to the integer value 0.
    let exit_code = Value::Int32Value(
        Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)),
        Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
    )
    .FromMaybe(&0);
    fflush(*stdout.p());
    fflush(*stderr.p());
    exit(exit_code)
}

/// The callback that is invoked by v8 whenever the JavaScript 'version'
/// function is called.  Returns a string containing the current V8 version.
pub unsafe fn Version(info: *const FunctionCallbackInfo<Value>) {
    ReturnValue::<Value>::Set_T::<String_>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            V8::GetVersion(),
            new_string_type::kNormal,
            -1,
        )),
    );
}

/// Reads a file into a v8 string.
pub unsafe fn ReadFile(isolate: *mut Isolate, name: *const i8) -> MaybeLocal<String_> {
    let file = fopen(name, c"rb".as_ptr());
    if file.is_null() {
        return MaybeLocal::<String_>::new();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    let chars = rt::operator_new(rt::array_size::<i8>(size.wrapping_add(1), 0)) as *mut i8;
    *chars.add(size) = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.add(i) as *mut rt::c_void, 1, size.wrapping_sub(i), file));
        if ferror(file) != 0 {
            fclose(file);
            return MaybeLocal::<String_>::new();
        }
    }
    fclose(file);
    let result = String_::NewFromUtf8(isolate, chars, new_string_type::kNormal, size as i32);
    if !chars.is_null() {
        rt::operator_delete(chars as *mut rt::c_void);
    }
    result
}

/// Process remaining command line arguments and execute files
pub unsafe fn RunMain(
    isolate: *mut Isolate,
    context: *const Global<Context>,
    platform: *mut Platform,
    argc: i32,
    argv: *mut *mut i8,
) -> i32 {
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            let str_ = *argv.offset(i as isize) as *const i8;
            if strcmp(str_, c"--shell".as_ptr()) == 0 {
                *run_shell.p() = true;
            } else if strcmp(str_, c"-f".as_ptr()) == 0 {
                // Ignore any -f flags for compatibility with the other stand-
                // alone JavaScript engines.
                break 'next;
            } else if strncmp(str_, c"--".as_ptr(), 2) == 0 {
                rt::fprintf(
                    *stderr.p(),
                    c"Warning: unknown flag %s.\nTry --help for options\n".as_ptr(),
                    rt::va!(str_),
                );
            } else if strcmp(str_, c"-e".as_ptr()) == 0 && i.wrapping_add(1) < argc {
                // Execute argument given to -e option directly.
                let success: bool = {
                    // Enter the execution environment before evaluating any code.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    rt::local!(context_scope, Context_Scope);
                    Context_Scope::ctor(
                        context_scope,
                        PersistentBase::<Context>::Get(context as *const PersistentBase<Context>, isolate),
                    );
                    let _context_scope = rt::guard(context_scope);
                    let file_name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                        isolate,
                        c"unnamed".as_ptr() as *const [i8; 8],
                        new_string_type::kNormal,
                    );
                    let mut source = Local::<String_>::new();
                    i = i.wrapping_add(1);
                    if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
                        &String_::NewFromUtf8(isolate, *argv.offset(i as isize), new_string_type::kNormal, -1),
                        &raw mut source,
                    ) {
                        return 1;
                    }
                    ExecuteString(isolate, source, Local::<Value>::new_T_373::<String_>(file_name), false, true)
                };
                // It is important not to pump the message loop when there are v8::Local
                // handles on the stack, as this may trigger a stackless GC.
                while PumpMessageLoop(platform, isolate, message_loop_behavior::kDoNotWait) {}
                if !success {
                    return 1;
                }
            } else {
                // Use all other arguments as names of files to load and run.
                let success: bool = {
                    // Enter the execution environment before evaluating any code.
                    let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
                    rt::local!(context_scope, Context_Scope);
                    Context_Scope::ctor(
                        context_scope,
                        PersistentBase::<Context>::Get(context as *const PersistentBase<Context>, isolate),
                    );
                    let _context_scope_2 = rt::guard(context_scope);
                    let file_name = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        str_,
                        new_string_type::kNormal,
                        -1,
                    ));
                    let mut source = Local::<String_>::new();
                    if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(&ReadFile(isolate, str_), &raw mut source) {
                        rt::fprintf(*stderr.p(), c"Error reading '%s'\n".as_ptr(), rt::va!(str_));
                        break 'next;
                    }
                    ExecuteString(isolate, source, Local::<Value>::new_T_373::<String_>(file_name), false, true)
                };
                // It is important not to pump the message loop when there are v8::Local
                // handles on the stack, as this may trigger a stackless GC.
                while PumpMessageLoop(platform, isolate, message_loop_behavior::kDoNotWait) {}
                if !success {
                    return 1;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    0
}

/// The read-eval-execute loop of the shell.
pub unsafe fn RunShell(isolate: *mut Isolate, context: *const Global<Context>, platform: *mut Platform) {
    rt::fprintf(*stderr.p(), c"V8 version %s [sample shell]\n".as_ptr(), rt::va!(V8::GetVersion()));
    loop {
        rt::local!(buffer, [i8; RunShell_kBufferSize as usize]);
        rt::fprintf(*stderr.p(), c"> ".as_ptr(), rt::va!());
        let str_ = fgets(buffer as *mut i8, RunShell_kBufferSize, *stdin.p());
        if str_.is_null() {
            break;
        }
        {
            // Enter the execution environment before evaluating any code.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(
                context_scope,
                PersistentBase::<Context>::Get(context as *const PersistentBase<Context>, isolate),
            );
            let _context_scope = rt::guard(context_scope);
            let name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                isolate,
                c"(shell)".as_ptr() as *const [i8; 8],
                new_string_type::kNormal,
            );
            ExecuteString(
                isolate,
                MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    str_,
                    new_string_type::kNormal,
                    -1,
                )),
                Local::<Value>::new_T_373::<String_>(name),
                true,
                true,
            );
        }
        // It is important not to pump the message loop when there are v8::Local
        // handles on the stack, as this may trigger a stackless GC.
        while PumpMessageLoop(platform, isolate, message_loop_behavior::kDoNotWait) {}
    }
    rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
}

pub const RunShell_kBufferSize: i32 = 256;

/// Executes a string within the current v8 context.
pub unsafe fn ExecuteString(
    isolate: *mut Isolate,
    source: Local<String_>,
    name: Local<Value>,
    print_result: bool,
    report_exceptions: bool,
) -> bool {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    rt::local!(origin, ScriptOrigin);
    ScriptOrigin::ctor(origin, name, 0, 0, false, -1, Local::<Value>::new(), false, false, false, Local::<Data>::new());
    let context = Isolate::GetCurrentContext(isolate);
    let mut script = Local::<Script>::new();
    if !MaybeLocal::<Script>::v8_ToLocal_T_const_756_2b9e9(&Script::Compile(context, source, origin), &raw mut script) {
        // Print errors that happened during compilation.
        if report_exceptions {
            ReportException(isolate, try_catch);
        }
        false
    } else {
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Script::Run(Local::<Script>::op_arrow(&raw const script), context),
            &raw mut result,
        ) {
            // Print errors that happened during execution.
            if report_exceptions {
                ReportException(isolate, try_catch);
            }
            false
        } else {
            if print_result && !Value::IsUndefined(Local::<Value>::op_arrow(&raw const result)) {
                // If all went well and the result wasn't undefined then print
                // the returned value.
                rt::local!(str_, String__Utf8Value);
                String__Utf8Value::ctor(str_, isolate, result);
                let _str = rt::guard(str_);
                let cstr = ToCString(str_);
                rt::printf(c"%s\n".as_ptr(), rt::va!(cstr));
            }
            true
        }
    }
}

pub unsafe fn ReportException(isolate: *mut Isolate, try_catch: *mut TryCatch) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(exception, String__Utf8Value);
    String__Utf8Value::ctor(exception, isolate, TryCatch::Exception(try_catch));
    let _exception = rt::guard(exception);
    let exception_string = ToCString(exception);
    let message = TryCatch::Message(try_catch);
    if message.base.base.IsEmpty() {
        // V8 didn't provide any extra information about this error; just
        // print the exception.
        rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(exception_string));
    } else {
        // Print (filename):(line number): (message).
        rt::local!(filename, String__Utf8Value);
        String__Utf8Value::ctor(
            filename,
            isolate,
            ScriptOrigin::ResourceName(&Message::GetScriptOrigin(Local::<Message>::op_arrow(&raw const message))),
        );
        let _filename = rt::guard(filename);
        let context = Isolate::GetCurrentContext(isolate);
        let filename_string = ToCString(filename);
        let linenum = Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetLineNumber(
            Local::<Message>::op_arrow(&raw const message),
            context,
        ));
        rt::fprintf(*stderr.p(), c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, exception_string));
        // Print line of source code.
        rt::local!(sourceline, String__Utf8Value);
        String__Utf8Value::ctor(
            sourceline,
            isolate,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut Message::GetSourceLine(
                Local::<Message>::op_arrow(&raw const message),
                context,
            ))),
        );
        let _sourceline = rt::guard(sourceline);
        let sourceline_string = ToCString(sourceline);
        rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(sourceline_string));
        // Print wavy underline (GetUnderline is deprecated).
        let start = Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetStartColumn_Local_Context(
            Local::<Message>::op_arrow(&raw const message),
            context,
        ));
        for _ in 0..start {
            rt::fprintf(*stderr.p(), c" ".as_ptr(), rt::va!());
        }
        let end = Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetEndColumn_Local_Context(
            Local::<Message>::op_arrow(&raw const message),
            context,
        ));
        for _ in start..end {
            rt::fprintf(*stderr.p(), c"^".as_ptr(), rt::va!());
        }
        rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
        let mut stack_trace_string = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &TryCatch::StackTrace(try_catch, context),
            &raw mut stack_trace_string,
        ) && Value::IsString(Local::<Value>::op_arrow(&raw const stack_trace_string))
            && String_::Length(Local::<String_>::op_arrow(&stack_trace_string.v8_As_const_432_fa655::<String_>())) > 0
        {
            rt::local!(stack_trace, String__Utf8Value);
            String__Utf8Value::ctor(stack_trace, isolate, stack_trace_string);
            let _stack_trace = rt::guard(stack_trace);
            let err = ToCString(stack_trace);
            rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(err));
        }
    }
}
