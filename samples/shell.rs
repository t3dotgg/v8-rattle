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
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, Local_Data, Local_FunctionTemplate, Local_Message, Local_ObjectTemplate, Local_Signature,
    Local_String_, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_i32;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, side_effect_type};
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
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
        __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::SetFlagsFromCommandLine(&raw mut argc, argv, true);
    V8::Initialize();
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
    let isolate = Isolate::New(create_params);
    *run_shell.p() = argc == 1;
    let mut result: i32 = 0;
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let mut context = rt::room!(Global_Context);
        CreateShellContext(&raw mut context, isolate);
        let _context = rt::guard(&raw mut context);
        if context.base.base.IsEmpty() {
            rt::fprintf(*stderr.p(), c"Error creating context\n".as_ptr(), rt::va!());
            return 1;
        }
        result = RunMain(isolate, &raw const context, platform.get(), argc, argv);
        if *run_shell.p() {
            RunShell(isolate, &raw const context, platform.get());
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

// Extracts a C string from a V8 Utf8Value.
pub unsafe fn ToCString(value: *const String__Utf8Value) -> *const i8 {
    if !String__Utf8Value::op_deref_const(value).is_null() {
        String__Utf8Value::op_deref_const(value)
    } else {
        c"<string conversion failed>".as_ptr()
    }
}

// Creates a new execution environment containing the built-in
// functions.
pub unsafe fn CreateShellContext(ret: *mut Global_Context, isolate: *mut Isolate) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Create a template for the global object.
    let global = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
    // Bind the global 'print' function to the C++ Print callback.
    Template::Set_Isolate_ptr(
        Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"print".as_ptr(),
        Local_Data::new_FunctionTemplate(FunctionTemplate::New(
            isolate,
            Some(Print),
            Local_Data::new(),
            Local_Signature::new(),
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
        Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"read".as_ptr(),
        Local_Data::new_FunctionTemplate(FunctionTemplate::New(
            isolate,
            Some(Read),
            Local_Data::new(),
            Local_Signature::new(),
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
        Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"load".as_ptr(),
        Local_Data::new_FunctionTemplate(FunctionTemplate::New(
            isolate,
            Some(Load),
            Local_Data::new(),
            Local_Signature::new(),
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
        Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"quit".as_ptr(),
        Local_Data::new_FunctionTemplate(FunctionTemplate::New(
            isolate,
            Some(Quit),
            Local_Data::new(),
            Local_Signature::new(),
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
        Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
        isolate,
        c"version".as_ptr(),
        Local_Data::new_FunctionTemplate(FunctionTemplate::New(
            isolate,
            Some(Version),
            Local_Data::new(),
            Local_Signature::new(),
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
        MaybeLocal_ObjectTemplate::new_ObjectTemplate(global),
        MaybeLocal_Value::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *ret = Global_Context::new_Context(isolate, context);
}

// The callback that is invoked by v8 whenever the JavaScript 'print'
// function is called.  Prints its arguments on stdout separated by
// spaces and ending with a newline.
pub unsafe fn Print(info: *const FunctionCallbackInfo_Value) {
    let mut first: bool = true;
    let mut i: i32 = 0;
    while i < FunctionCallbackInfo_Value::Length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo_Value::GetIsolate(info)));
            if first {
                first = false;
            } else {
                rt::printf(c" ".as_ptr(), rt::va!());
            }
            let mut str_ = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut str_,
                FunctionCallbackInfo_Value::GetIsolate(info),
                FunctionCallbackInfo_Value::op_index(info, i),
            );
            let _str = rt::guard(&raw mut str_);
            let cstr = ToCString(&raw const str_);
            rt::printf(c"%s".as_ptr(), rt::va!(cstr));
        }
        i = i.wrapping_add(1);
    }
    rt::printf(c"\n".as_ptr(), rt::va!());
    fflush(*stdout.p());
}

// The callback that is invoked by v8 whenever the JavaScript 'read'
// function is called.  This function loads the content of the file named in
// the argument into a JavaScript string.
pub unsafe fn Read(info: *const FunctionCallbackInfo_Value) {
    if FunctionCallbackInfo_Value::Length(info) != 1 {
        Isolate::ThrowError_15(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"Bad parameters".as_ptr() as *const [i8; 15],
        );
        return;
    }
    let mut file = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut file,
        FunctionCallbackInfo_Value::GetIsolate(info),
        FunctionCallbackInfo_Value::op_index(info, 0),
    );
    let _file = rt::guard(&raw mut file);
    if String__Utf8Value::op_deref(&raw mut file).is_null() {
        Isolate::ThrowError_19(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"Error loading file".as_ptr() as *const [i8; 19],
        );
        return;
    }
    let mut source = Local_String_::new();
    if !MaybeLocal_String_::ToLocal_String_(
        &ReadFile(FunctionCallbackInfo_Value::GetIsolate(info), String__Utf8Value::op_deref(&raw mut file)),
        &raw mut source,
    ) {
        Isolate::ThrowError_19(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"Error loading file".as_ptr() as *const [i8; 19],
        );
        return;
    }
    ReturnValue_Value::Set_String_(&mut FunctionCallbackInfo_Value::GetReturnValue(info), source);
}

// The callback that is invoked by v8 whenever the JavaScript 'load'
// function is called.  Loads, compiles and executes its argument
// JavaScript file.
pub unsafe fn Load(info: *const FunctionCallbackInfo_Value) {
    let mut i: i32 = 0;
    while i < FunctionCallbackInfo_Value::Length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo_Value::GetIsolate(info)));
            let mut file = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut file,
                FunctionCallbackInfo_Value::GetIsolate(info),
                FunctionCallbackInfo_Value::op_index(info, i),
            );
            let _file = rt::guard(&raw mut file);
            if String__Utf8Value::op_deref(&raw mut file).is_null() {
                Isolate::ThrowError_19(
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    c"Error loading file".as_ptr() as *const [i8; 19],
                );
                return;
            }
            let mut source = Local_String_::new();
            if !MaybeLocal_String_::ToLocal_String_(
                &ReadFile(FunctionCallbackInfo_Value::GetIsolate(info), String__Utf8Value::op_deref(&raw mut file)),
                &raw mut source,
            ) {
                Isolate::ThrowError_19(
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    c"Error loading file".as_ptr() as *const [i8; 19],
                );
                return;
            }
            if !ExecuteString(
                FunctionCallbackInfo_Value::GetIsolate(info),
                source,
                FunctionCallbackInfo_Value::op_index(info, i),
                false,
                false,
            ) {
                Isolate::ThrowError_21(
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    c"Error executing file".as_ptr() as *const [i8; 21],
                );
                return;
            }
        }
        i = i.wrapping_add(1);
    }
}

// The callback that is invoked by v8 whenever the JavaScript 'quit'
// function is called.  Quits.
pub unsafe fn Quit(info: *const FunctionCallbackInfo_Value) {
    // If not arguments are given info[0] will yield undefined which
    // converts to the integer value 0.
    let exit_code: i32 = Value::Int32Value(
        Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
        Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
    )
    .FromMaybe(&0);
    fflush(*stdout.p());
    fflush(*stderr.p());
    exit(exit_code)
}

// The callback that is invoked by v8 whenever the JavaScript 'version'
// function is called.  Returns a string containing the current V8 version.
pub unsafe fn Version(info: *const FunctionCallbackInfo_Value) {
    ReturnValue_Value::Set_String_(
        &mut FunctionCallbackInfo_Value::GetReturnValue(info),
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            FunctionCallbackInfo_Value::GetIsolate(info),
            V8::GetVersion(),
            new_string_type::kNormal,
            -1,
        )),
    );
}

// Reads a file into a v8 string.
pub unsafe fn ReadFile(isolate: *mut Isolate, name: *const i8) -> MaybeLocal_String_ {
    let file = fopen(name, c"rb".as_ptr());
    if file.is_null() {
        return MaybeLocal_String_::new();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    let n_1 = size.wrapping_add(1);
    let chars: *mut i8 = rt::operator_new(rt::array_size::<i8>(n_1, 0)) as *mut i8;
    *chars.add(size) = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.add(i) as *mut rt::c_void, 1, size.wrapping_sub(i), file));
        if ferror(file) != 0 {
            fclose(file);
            return MaybeLocal_String_::new();
        }
    }
    fclose(file);
    let result = String_::NewFromUtf8(isolate, chars, new_string_type::kNormal, size as i32);
    if !chars.is_null() {
        rt::operator_delete(chars as *mut rt::c_void);
    }
    result
}

// Process remaining command line arguments and execute files
pub unsafe fn RunMain(
    isolate: *mut Isolate,
    context: *const Global_Context,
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
                let mut success = false;
                {
                    // Enter the execution environment before evaluating any code.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    let mut context_scope = rt::room!(Context_Scope);
                    Context_Scope::ctor(
                        &raw mut context_scope,
                        PersistentBase_Context::Get(context as *const PersistentBase_Context, isolate),
                    );
                    let _context_scope = rt::guard(&raw mut context_scope);
                    let file_name = String_::NewFromUtf8Literal_8(
                        isolate,
                        c"unnamed".as_ptr() as *const [i8; 8],
                        new_string_type::kNormal,
                    );
                    let mut source = Local_String_::new();
                    i = i.wrapping_add(1);
                    if !MaybeLocal_String_::ToLocal_String_(
                        &String_::NewFromUtf8(isolate, *argv.offset(i as isize), new_string_type::kNormal, -1),
                        &raw mut source,
                    ) {
                        return 1;
                    }
                    success = ExecuteString(isolate, source, Local_Value::new_String_(file_name), false, true);
                }
                // It is important not to pump the message loop when there are v8::Local
                // handles on the stack, as this may trigger a stackless GC.
                while PumpMessageLoop(platform, isolate, message_loop_behavior::kDoNotWait) {}
                if !success {
                    return 1;
                }
            } else {
                // Use all other arguments as names of files to load and run.
                let mut success = false;
                {
                    // Enter the execution environment before evaluating any code.
                    let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
                    let mut context_scope = rt::room!(Context_Scope);
                    Context_Scope::ctor(
                        &raw mut context_scope,
                        PersistentBase_Context::Get(context as *const PersistentBase_Context, isolate),
                    );
                    let _context_scope_2 = rt::guard(&raw mut context_scope);
                    let file_name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        str_,
                        new_string_type::kNormal,
                        -1,
                    ));
                    let mut source = Local_String_::new();
                    if !MaybeLocal_String_::ToLocal_String_(&ReadFile(isolate, str_), &raw mut source) {
                        rt::fprintf(*stderr.p(), c"Error reading '%s'\n".as_ptr(), rt::va!(str_));
                        break 'next;
                    }
                    success = ExecuteString(isolate, source, Local_Value::new_String_(file_name), false, true);
                }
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

// The read-eval-execute loop of the shell.
pub unsafe fn RunShell(isolate: *mut Isolate, context: *const Global_Context, platform: *mut Platform) {
    rt::fprintf(*stderr.p(), c"V8 version %s [sample shell]\n".as_ptr(), rt::va!(V8::GetVersion()));
    loop {
        rt::large!(buffer, [i8; 256]);
        rt::fprintf(*stderr.p(), c"> ".as_ptr(), rt::va!());
        let str_ = fgets(buffer as *mut i8, RunShell_kBufferSize, *stdin.p());
        if str_.is_null() {
            break;
        }
        {
            // Enter the execution environment before evaluating any code.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(
                &raw mut context_scope,
                PersistentBase_Context::Get(context as *const PersistentBase_Context, isolate),
            );
            let _context_scope = rt::guard(&raw mut context_scope);
            let name =
                String_::NewFromUtf8Literal_8(isolate, c"(shell)".as_ptr() as *const [i8; 8], new_string_type::kNormal);
            ExecuteString(
                isolate,
                MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                    isolate,
                    str_,
                    new_string_type::kNormal,
                    -1,
                )),
                Local_Value::new_String_(name),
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

// Executes a string within the current v8 context.
pub unsafe fn ExecuteString(
    isolate: *mut Isolate,
    source: Local_String_,
    name: Local_Value,
    print_result: bool,
    report_exceptions: bool,
) -> bool {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    let mut origin = rt::room!(ScriptOrigin);
    ScriptOrigin::ctor(
        &raw mut origin,
        name,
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
    let context = Isolate::GetCurrentContext(isolate);
    let mut script = v8_Local_Script_c65f6::new();
    if !v8_MaybeLocal_Script_d6e5f::ToLocal_Script(&Script::Compile(context, source, &raw mut origin), &raw mut script)
    {
        // Print errors that happened during compilation.
        if report_exceptions {
            ReportException(isolate, &raw mut try_catch);
        }
        false
    } else {
        let mut result = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context),
            &raw mut result,
        ) {
            // Print errors that happened during execution.
            if report_exceptions {
                ReportException(isolate, &raw mut try_catch);
            }
            false
        } else {
            if print_result && !Value::IsUndefined(Local_Value::op_arrow(&raw const result)) {
                // If all went well and the result wasn't undefined then print
                // the returned value.
                let mut str_ = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(&raw mut str_, isolate, result);
                let _str = rt::guard(&raw mut str_);
                let cstr = ToCString(&raw const str_);
                rt::printf(c"%s\n".as_ptr(), rt::va!(cstr));
            }
            true
        }
    }
}

pub unsafe fn ReportException(isolate: *mut Isolate, try_catch: *mut TryCatch) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut exception = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut exception, isolate, TryCatch::Exception(try_catch));
    let _exception = rt::guard(&raw mut exception);
    let exception_string = ToCString(&raw const exception);
    let message = TryCatch::Message(try_catch);
    if message.base.base.IsEmpty() {
        // V8 didn't provide any extra information about this error; just
        // print the exception.
        rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(exception_string));
    } else {
        // Print (filename):(line number): (message).
        let mut filename = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(
            &raw mut filename,
            isolate,
            ScriptOrigin::ResourceName(&Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message))),
        );
        let _filename = rt::guard(&raw mut filename);
        let context = Isolate::GetCurrentContext(isolate);
        let filename_string = ToCString(&raw const filename);
        let linenum =
            Maybe_i32::FromJust(&mut Message::GetLineNumber(Local_Message::op_arrow(&raw const message), context));
        rt::fprintf(*stderr.p(), c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, exception_string));
        // Print line of source code.
        let mut sourceline = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(
            &raw mut sourceline,
            isolate,
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut Message::GetSourceLine(
                Local_Message::op_arrow(&raw const message),
                context,
            ))),
        );
        let _sourceline = rt::guard(&raw mut sourceline);
        let sourceline_string = ToCString(&raw const sourceline);
        rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(sourceline_string));
        // Print wavy underline (GetUnderline is deprecated).
        let start = Maybe_i32::FromJust(&mut Message::GetStartColumn_Local_Context(
            Local_Message::op_arrow(&raw const message),
            context,
        ));
        for _ in 0..start {
            rt::fprintf(*stderr.p(), c" ".as_ptr(), rt::va!());
        }
        let end = Maybe_i32::FromJust(&mut Message::GetEndColumn_Local_Context(
            Local_Message::op_arrow(&raw const message),
            context,
        ));
        for _ in start..end {
            rt::fprintf(*stderr.p(), c"^".as_ptr(), rt::va!());
        }
        rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
        let mut stack_trace_string = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(&TryCatch::StackTrace(try_catch, context), &raw mut stack_trace_string)
            && Value::IsString(Local_Value::op_arrow(&raw const stack_trace_string))
            && String_::Length(Local_String_::op_arrow(&stack_trace_string.As_String_())) > 0
        {
            let mut stack_trace = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut stack_trace, isolate, stack_trace_string);
            let _stack_trace = rt::guard(&raw mut stack_trace);
            let err = ToCString(&raw const stack_trace);
            rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(err));
        }
    }
}
