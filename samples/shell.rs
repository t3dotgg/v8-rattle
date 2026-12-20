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
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrPlatform, UniquePtrTracingController};
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};

pub static RUN_SHELL: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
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
    V8::set_flags_from_command_line(&raw mut argc, argv, true);
    V8::initialize();
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    *RUN_SHELL.p() = argc == 1;
    let result: i32;
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        rt::object!(Global<Context>, context = create_shell_context(isolate));
        if (*context).base.base.is_empty() {
            rt::fprintf(*stderr.p(), c"Error creating context\n".as_ptr(), rt::va!());
            return 1;
        }
        result = run_main(isolate, context, platform.get(), argc, argv);
        if *RUN_SHELL.p() {
            run_shell(isolate, context, platform.get());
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
    result
}

/// Extracts a C string from a V8 Utf8Value.
pub unsafe fn to_c_string(value: *const Utf8Value) -> *const i8 {
    if !Utf8Value::deref_const(value).is_null() {
        Utf8Value::deref_const(value)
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
pub unsafe fn create_shell_context(ret: *mut Global<Context>, isolate: *mut Isolate) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Create a template for the global object.
    let global = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    // Bind the global 'print' function to the C++ Print callback.
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
        isolate,
        c"print".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(print),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the global 'read' function to the C++ Read callback.
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
        isolate,
        c"read".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(read),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the global 'load' function to the C++ Load callback.
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
        isolate,
        c"load".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(load),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the 'quit' function
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
        isolate,
        c"quit".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(quit),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the 'version' function
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
        isolate,
        c"version".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(version),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Return the context.
    let context = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(global),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *ret = Global::<Context>::with_isolate(isolate, context);
}

/// The callback that is invoked by v8 whenever the JavaScript 'print'
/// function is called.  Prints its arguments on stdout separated by
/// spaces and ending with a newline.
pub unsafe fn print(info: *const FunctionCallbackInfo<Value>) {
    let mut first = true;
    let mut i: i32 = 0;
    while i < FunctionCallbackInfo::<Value>::length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
            if first {
                first = false;
            } else {
                rt::printf(c" ".as_ptr(), rt::va!());
            }
            rt::object!(
                str_ = Utf8Value::construct(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    FunctionCallbackInfo::<Value>::index(info, i)
                )
            );
            let cstr = to_c_string(str_);
            rt::printf(c"%s".as_ptr(), rt::va!(cstr));
        }
        i += 1;
    }
    rt::printf(c"\n".as_ptr(), rt::va!());
    fflush(*stdout.p());
}

/// The callback that is invoked by v8 whenever the JavaScript 'read'
/// function is called.  This function loads the content of the file named in
/// the argument into a JavaScript string.
pub unsafe fn read(info: *const FunctionCallbackInfo<Value>) {
    if FunctionCallbackInfo::<Value>::length(info) != 1 {
        Isolate::throw_error::<15, 15>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Bad parameters\0"),
        );
        return;
    }
    rt::object!(
        file = Utf8Value::construct(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            FunctionCallbackInfo::<Value>::index(info, 0)
        )
    );
    if Utf8Value::deref(file).is_null() {
        Isolate::throw_error::<19, 19>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Error loading file\0"),
        );
        return;
    }
    let mut source = Local::<String>::new();
    if !MaybeLocal::<String>::to_local(
        &read_file(FunctionCallbackInfo::<Value>::get_isolate(info), Utf8Value::deref(file)),
        &raw mut source,
    ) {
        Isolate::throw_error::<19, 19>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Error loading file\0"),
        );
        return;
    }
    ReturnValue::<Value>::set_local::<String>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), source);
}

/// The callback that is invoked by v8 whenever the JavaScript 'load'
/// function is called.  Loads, compiles and executes its argument
/// JavaScript file.
pub unsafe fn load(info: *const FunctionCallbackInfo<Value>) {
    let mut i: i32 = 0;
    while i < FunctionCallbackInfo::<Value>::length(info) {
        {
            let _handle_scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
            rt::object!(
                file = Utf8Value::construct(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    FunctionCallbackInfo::<Value>::index(info, i)
                )
            );
            if Utf8Value::deref(file).is_null() {
                Isolate::throw_error::<19, 19>(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    rt::literal(b"Error loading file\0"),
                );
                return;
            }
            let mut source = Local::<String>::new();
            if !MaybeLocal::<String>::to_local(
                &read_file(FunctionCallbackInfo::<Value>::get_isolate(info), Utf8Value::deref(file)),
                &raw mut source,
            ) {
                Isolate::throw_error::<19, 19>(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    rt::literal(b"Error loading file\0"),
                );
                return;
            }
            if !execute_string(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                source,
                FunctionCallbackInfo::<Value>::index(info, i),
                false,
                false,
            ) {
                Isolate::throw_error::<21, 21>(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    rt::literal(b"Error executing file\0"),
                );
                return;
            }
        }
        i += 1;
    }
}

/// The callback that is invoked by v8 whenever the JavaScript 'quit'
/// function is called.  Quits.
pub unsafe fn quit(info: *const FunctionCallbackInfo<Value>) {
    // If not arguments are given info[0] will yield undefined which
    // converts to the integer value 0.
    let exit_code = Value::int32_value(
        Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
        Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
    )
    .from_maybe(&0);
    fflush(*stdout.p());
    fflush(*stderr.p());
    exit(exit_code)
}

/// The callback that is invoked by v8 whenever the JavaScript 'version'
/// function is called.  Returns a string containing the current V8 version.
pub unsafe fn version(info: *const FunctionCallbackInfo<Value>) {
    ReturnValue::<Value>::set_local::<String>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            V8::get_version(),
            NewStringType::Normal,
            -1,
        )),
    );
}

/// Reads a file into a v8 string.
pub unsafe fn read_file(isolate: *mut Isolate, name: *const i8) -> MaybeLocal<String> {
    let file = fopen(name, c"rb".as_ptr());
    if file.is_null() {
        return MaybeLocal::new();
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
            return MaybeLocal::new();
        }
    }
    fclose(file);
    let result = String::new_from_utf8(isolate, chars, NewStringType::Normal, size as i32);
    if !chars.is_null() {
        rt::operator_delete(chars as *mut rt::c_void);
    }
    result
}

/// Process remaining command line arguments and execute files
pub unsafe fn run_main(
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
                *RUN_SHELL.p() = true;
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
                    rt::object!(
                        context_scope = ContextScope::construct(PersistentBase::<Context>::get(
                            context as *const PersistentBase<Context>,
                            isolate
                        ))
                    );
                    let file_name = String::new_from_utf8_literal_with_type::<8, 8>(
                        isolate,
                        rt::literal(b"unnamed\0"),
                        NewStringType::Normal,
                    );
                    let mut source = Local::<String>::new();
                    i += 1;
                    if !MaybeLocal::<String>::to_local(
                        &String::new_from_utf8(isolate, *argv.offset(i as isize), NewStringType::Normal, -1),
                        &raw mut source,
                    ) {
                        return 1;
                    }
                    execute_string(isolate, source, Local::<Value>::from_local(file_name), false, true)
                };
                // It is important not to pump the message loop when there are v8::Local
                // handles on the stack, as this may trigger a stackless GC.
                while pump_message_loop(platform, isolate, MessageLoopBehavior::DoNotWait) {}
                if !success {
                    return 1;
                }
            } else {
                // Use all other arguments as names of files to load and run.
                let success: bool = {
                    // Enter the execution environment before evaluating any code.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    rt::object!(
                        context_scope = ContextScope::construct(PersistentBase::<Context>::get(
                            context as *const PersistentBase<Context>,
                            isolate
                        ))
                    );
                    let file_name = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                        isolate,
                        str_,
                        NewStringType::Normal,
                        -1,
                    ));
                    let mut source = Local::<String>::new();
                    if !MaybeLocal::<String>::to_local(&read_file(isolate, str_), &raw mut source) {
                        rt::fprintf(*stderr.p(), c"Error reading '%s'\n".as_ptr(), rt::va!(str_));
                        break 'next;
                    }
                    execute_string(isolate, source, Local::<Value>::from_local(file_name), false, true)
                };
                // It is important not to pump the message loop when there are v8::Local
                // handles on the stack, as this may trigger a stackless GC.
                while pump_message_loop(platform, isolate, MessageLoopBehavior::DoNotWait) {}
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
pub unsafe fn run_shell(isolate: *mut Isolate, context: *const Global<Context>, platform: *mut Platform) {
    rt::fprintf(*stderr.p(), c"V8 version %s [sample shell]\n".as_ptr(), rt::va!(V8::get_version()));
    loop {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::fprintf(*stderr.p(), c"> ".as_ptr(), rt::va!());
        let str_ = fgets(buffer as *mut i8, BUFFER_SIZE, *stdin.p());
        if str_.is_null() {
            break;
        }
        {
            // Enter the execution environment before evaluating any code.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(
                context_scope = ContextScope::construct(PersistentBase::<Context>::get(
                    context as *const PersistentBase<Context>,
                    isolate
                ))
            );
            let name = String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                rt::literal(b"(shell)\0"),
                NewStringType::Normal,
            );
            execute_string(
                isolate,
                MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    isolate,
                    str_,
                    NewStringType::Normal,
                    -1,
                )),
                Local::<Value>::from_local(name),
                true,
                true,
            );
        }
        // It is important not to pump the message loop when there are v8::Local
        // handles on the stack, as this may trigger a stackless GC.
        while pump_message_loop(platform, isolate, MessageLoopBehavior::DoNotWait) {}
    }
    rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
}

pub const BUFFER_SIZE: i32 = 256;

/// Executes a string within the current v8 context.
pub unsafe fn execute_string(
    isolate: *mut Isolate,
    source: Local<String>,
    name: Local<Value>,
    print_result: bool,
    report_exceptions: bool,
) -> bool {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::local!(
        origin = ScriptOrigin::construct(
            name,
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
    let context = Isolate::get_current_context(isolate);
    let mut script = Local::<Script>::new();
    if !MaybeLocal::<Script>::to_local(&Script::compile(context, source, origin), &raw mut script) {
        // Print errors that happened during compilation.
        if report_exceptions {
            report_exception(isolate, try_catch);
        }
        false
    } else {
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Script::run(Local::<Script>::arrow(&raw const script), context),
            &raw mut result,
        ) {
            // Print errors that happened during execution.
            if report_exceptions {
                report_exception(isolate, try_catch);
            }
            false
        } else {
            if print_result && !Value::is_undefined(Local::<Value>::arrow(&raw const result)) {
                // If all went well and the result wasn't undefined then print
                // the returned value.
                rt::object!(str_ = Utf8Value::construct(isolate, result));
                let cstr = to_c_string(str_);
                rt::printf(c"%s\n".as_ptr(), rt::va!(cstr));
            }
            true
        }
    }
}

pub unsafe fn report_exception(isolate: *mut Isolate, try_catch: *mut TryCatch) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(exception = Utf8Value::construct(isolate, TryCatch::exception(try_catch)));
    let exception_string = to_c_string(exception);
    let message = TryCatch::message(try_catch);
    if message.base.base.is_empty() {
        // V8 didn't provide any extra information about this error; just
        // print the exception.
        rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(exception_string));
    } else {
        // Print (filename):(line number): (message).
        rt::object!(
            filename = Utf8Value::construct(
                isolate,
                ScriptOrigin::resource_name(&Message::get_script_origin(Local::<Message>::arrow(&raw const message)))
            )
        );
        let context = Isolate::get_current_context(isolate);
        let filename_string = to_c_string(filename);
        let linenum = Maybe::<i32>::from_just_mut(&mut Message::get_line_number(
            Local::<Message>::arrow(&raw const message),
            context,
        ));
        rt::fprintf(*stderr.p(), c"%s:%i: %s\n".as_ptr(), rt::va!(filename_string, linenum, exception_string));
        // Print line of source code.
        rt::object!(
            sourceline = Utf8Value::construct(
                isolate,
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut Message::get_source_line(
                    Local::<Message>::arrow(&raw const message),
                    context
                )))
            )
        );
        let sourceline_string = to_c_string(sourceline);
        rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(sourceline_string));
        // Print wavy underline (GetUnderline is deprecated).
        let start = Maybe::<i32>::from_just_mut(&mut Message::get_start_column_with_context(
            Local::<Message>::arrow(&raw const message),
            context,
        ));
        for _ in 0..start {
            rt::fprintf(*stderr.p(), c" ".as_ptr(), rt::va!());
        }
        let end = Maybe::<i32>::from_just_mut(&mut Message::get_end_column_with_context(
            Local::<Message>::arrow(&raw const message),
            context,
        ));
        for _ in start..end {
            rt::fprintf(*stderr.p(), c"^".as_ptr(), rt::va!());
        }
        rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
        let mut stack_trace_string = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(&TryCatch::stack_trace(try_catch, context), &raw mut stack_trace_string)
            && Value::is_string(Local::<Value>::arrow(&raw const stack_trace_string))
            && String::length(Local::<String>::arrow(&stack_trace_string.as_string())) > 0
        {
            rt::object!(stack_trace = Utf8Value::construct(isolate, stack_trace_string));
            let err = to_c_string(stack_trace);
            rt::fprintf(*stderr.p(), c"%s\n".as_ptr(), rt::va!(err));
        }
    }
}
