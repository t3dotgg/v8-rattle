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
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_plain(p0: *const FunctionCallbackInfo<Value>) { print(Ptr::new(p0)) }

pub unsafe fn read_plain(p0: *const FunctionCallbackInfo<Value>) { read(Ptr::new(p0)) }

pub unsafe fn load_plain(p0: *const FunctionCallbackInfo<Value>) { load(Ptr::new(p0)) }

pub unsafe fn quit_plain(p0: *const FunctionCallbackInfo<Value>) { quit(Ptr::new(p0)) }

pub unsafe fn version_plain(p0: *const FunctionCallbackInfo<Value>) { version(Ptr::new(p0)) }

pub static RUN_SHELL: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn main_(mut argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    if !V8::initialize_icu_default_location(*argv.add(0), Ptr::null()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".p(), rt::va!());
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
    V8::initialize_platform(platform.get());
    V8::set_flags_from_command_line(argc.p(), argv, true);
    V8::initialize();
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    *RUN_SHELL.p().m() = argc == 1;
    let result: i32;
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        rt::object!(Global<Context>, context = create_shell_context(isolate));
        if context.is_empty() {
            rt::fprintf(*stderr.p(), c"Error creating context\n".p(), rt::va!());
            return 1;
        }
        result = run_main(isolate, context, platform.get(), argc, argv);
        if *RUN_SHELL.p() {
            run_shell(isolate, context, platform.get());
        }
    }
    isolate.dispose();
    V8::dispose();
    V8::dispose_platform();
    if !create_params.array_buffer_allocator.is_null() {
        create_params.array_buffer_allocator.delete();
    }
    result
}

/// Extracts a C string from a V8 Utf8Value.
pub unsafe fn to_c_string(value: Ptr<Utf8Value>) -> Ptr<i8> {
    if !(*value).deref().is_null() { (*value).deref() } else { c"<string conversion failed>".p() }
}

// This sample program shows how to implement a simple javascript shell
// based on V8.  This includes initializing V8 with command line options,
// creating global functions, compiling and executing strings.
//
// For a more sophisticated shell, consider using the debug shell D8.

/// Creates a new execution environment containing the built-in
/// functions.
pub unsafe fn create_shell_context(ret: Ptr<Global<Context>>, isolate: Ptr<Isolate>) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Create a template for the global object.
    let global = ObjectTemplate::make(isolate, Local::new());
    // Bind the global 'print' function to the C++ Print callback.
    global.set_isolate(
        isolate,
        c"print".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(print_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the global 'read' function to the C++ Read callback.
    global.set_isolate(
        isolate,
        c"read".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(read_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the global 'load' function to the C++ Load callback.
    global.set_isolate(
        isolate,
        c"load".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(load_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the 'quit' function
    global.set_isolate(
        isolate,
        c"quit".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(quit_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Bind the 'version' function
    global.set_isolate(
        isolate,
        c"version".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(version_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    // Return the context.
    let context = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::from_local(global),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    *ret.m() = Global::with_isolate(isolate, context);
}

/// The callback that is invoked by v8 whenever the JavaScript 'print'
/// function is called.  Prints its arguments on stdout separated by
/// spaces and ending with a newline.
pub unsafe fn print(info: Ptr<FunctionCallbackInfo<Value>>) {
    let mut first = true;
    let mut i: i32 = 0;
    while i < info.length() {
        {
            let _handle_scope = rt::scoped(HandleScope::new(info.get_isolate()));
            if first {
                first = false;
            } else {
                rt::printf(c" ".p(), rt::va!());
            }
            rt::object!(str_ = Utf8Value::construct(info.get_isolate(), info.index(i)));
            let cstr = to_c_string(str_);
            rt::printf(c"%s".p(), rt::va!(cstr));
        }
        i += 1;
    }
    rt::printf(c"\n".p(), rt::va!());
    fflush((*stdout.p()).raw());
}

/// The callback that is invoked by v8 whenever the JavaScript 'read'
/// function is called.  This function loads the content of the file named in
/// the argument into a JavaScript string.
pub unsafe fn read(info: Ptr<FunctionCallbackInfo<Value>>) {
    if info.length() != 1 {
        info.get_isolate().throw_error::<15, 15>(Ptr::new(rt::literal(b"Bad parameters\0")));
        return;
    }
    rt::object!(file = Utf8Value::construct(info.get_isolate(), info.index(0)));
    if (*file).deref_mut().is_null() {
        info.get_isolate().throw_error::<19, 19>(Ptr::new(rt::literal(b"Error loading file\0")));
        return;
    }
    let mut source = Local::<String>::new();
    if !read_file(info.get_isolate(), (*file).deref_mut()).to_local(source.p()) {
        info.get_isolate().throw_error::<19, 19>(Ptr::new(rt::literal(b"Error loading file\0")));
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(source);
}

/// The callback that is invoked by v8 whenever the JavaScript 'load'
/// function is called.  Loads, compiles and executes its argument
/// JavaScript file.
pub unsafe fn load(info: Ptr<FunctionCallbackInfo<Value>>) {
    let mut i: i32 = 0;
    while i < info.length() {
        {
            let _handle_scope = rt::scoped(HandleScope::new(info.get_isolate()));
            rt::object!(file = Utf8Value::construct(info.get_isolate(), info.index(i)));
            if (*file).deref_mut().is_null() {
                info.get_isolate().throw_error::<19, 19>(Ptr::new(rt::literal(b"Error loading file\0")));
                return;
            }
            let mut source = Local::<String>::new();
            if !read_file(info.get_isolate(), (*file).deref_mut()).to_local(source.p()) {
                info.get_isolate().throw_error::<19, 19>(Ptr::new(rt::literal(b"Error loading file\0")));
                return;
            }
            if !execute_string(info.get_isolate(), source, info.index(i), false, false) {
                info.get_isolate().throw_error::<21, 21>(Ptr::new(rt::literal(b"Error executing file\0")));
                return;
            }
        }
        i += 1;
    }
}

/// The callback that is invoked by v8 whenever the JavaScript 'quit'
/// function is called.  Quits.
pub unsafe fn quit(info: Ptr<FunctionCallbackInfo<Value>>) {
    // If not arguments are given info[0] will yield undefined which
    // converts to the integer value 0.
    let exit_code = info.index(0).int32_value(info.get_isolate().get_current_context()).from_maybe(Ptr::to(&mut 0));
    fflush((*stdout.p()).raw());
    fflush((*stderr.p()).raw());
    exit(exit_code)
}

/// The callback that is invoked by v8 whenever the JavaScript 'version'
/// function is called.  Returns a string containing the current V8 version.
pub unsafe fn version(info: Ptr<FunctionCallbackInfo<Value>>) {
    Ptr::to(&mut info.get_return_value()).set_local(
        Ptr::to(&mut String::new_from_utf8(info.get_isolate(), V8::get_version(), NewStringType::Normal, -1))
            .to_local_checked(),
    );
}

/// Reads a file into a v8 string.
pub unsafe fn read_file(isolate: Ptr<Isolate>, name: Ptr<i8>) -> MaybeLocal<String> {
    let file = Ptr::new(fopen(name.raw(), c"rb".as_ptr()));
    if file.is_null() {
        return MaybeLocal::new();
    }
    fseek(file.raw(), 0, 2);
    let size = ftell(file.raw()) as usize;
    rewind(file.raw());
    let chars = rt::operator_new_array(rt::array_size::<i8>(size.wrapping_add(1), 0)).cast::<i8>();
    *chars.add(size).m() = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.add(i).raw() as *mut rt::c_void, 1, size.wrapping_sub(i), file.raw()));
        if ferror(file.raw()) != 0 {
            fclose(file.raw());
            return MaybeLocal::new();
        }
    }
    fclose(file.raw());
    let result = String::new_from_utf8(isolate, chars, NewStringType::Normal, size as i32);
    if !chars.is_null() {
        rt::operator_delete_array(chars.cast::<rt::c_void>());
    }
    result
}

/// Process remaining command line arguments and execute files
pub unsafe fn run_main(
    isolate: Ptr<Isolate>,
    context: Ptr<Global<Context>>,
    platform: Ptr<Platform>,
    argc: i32,
    argv: Ptr<Ptr<i8>>,
) -> i32 {
    let mut i: i32 = 1;
    while i < argc {
        'next: {
            let str_ = *argv.offset(i as isize);
            if strcmp(str_.raw(), c"--shell".as_ptr()) == 0 {
                *RUN_SHELL.p().m() = true;
            } else if strcmp(str_.raw(), c"-f".as_ptr()) == 0 {
                // Ignore any -f flags for compatibility with the other stand-
                // alone JavaScript engines.
                break 'next;
            } else if strncmp(str_.raw(), c"--".as_ptr(), 2) == 0 {
                rt::fprintf(*stderr.p(), c"Warning: unknown flag %s.\nTry --help for options\n".p(), rt::va!(str_));
            } else if strcmp(str_.raw(), c"-e".as_ptr()) == 0 && i.wrapping_add(1) < argc {
                // Execute argument given to -e option directly.
                let success: bool = {
                    // Enter the execution environment before evaluating any code.
                    let _handle_scope = rt::scoped(HandleScope::new(isolate));
                    rt::object!(context_scope = ContextScope::construct(context.get(isolate)));
                    let file_name = String::new_from_utf8_literal_with_type::<8, 8>(
                        isolate,
                        Ptr::new(rt::literal(b"unnamed\0")),
                        NewStringType::Normal,
                    );
                    let mut source = Local::<String>::new();
                    i += 1;
                    if !String::new_from_utf8(isolate, *argv.offset(i as isize), NewStringType::Normal, -1)
                        .to_local(source.p())
                    {
                        return 1;
                    }
                    execute_string(isolate, source, Local::from_local(file_name), false, true)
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
                    rt::object!(context_scope = ContextScope::construct(context.get(isolate)));
                    let file_name = Ptr::to(&mut String::new_from_utf8(isolate, str_, NewStringType::Normal, -1))
                        .to_local_checked();
                    let mut source = Local::<String>::new();
                    if !read_file(isolate, str_).to_local(source.p()) {
                        rt::fprintf(*stderr.p(), c"Error reading '%s'\n".p(), rt::va!(str_));
                        break 'next;
                    }
                    execute_string(isolate, source, Local::from_local(file_name), false, true)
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
pub unsafe fn run_shell(isolate: Ptr<Isolate>, context: Ptr<Global<Context>>, platform: Ptr<Platform>) {
    rt::fprintf(*stderr.p(), c"V8 version %s [sample shell]\n".p(), rt::va!(V8::get_version()));
    loop {
        rt::local!(buffer, [i8; BUFFER_SIZE as usize]);
        rt::fprintf(*stderr.p(), c"> ".p(), rt::va!());
        let str_ = Ptr::new(fgets(buffer.raw() as *mut i8, BUFFER_SIZE, (*stdin.p()).raw()));
        if str_.is_null() {
            break;
        }
        {
            // Enter the execution environment before evaluating any code.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(context_scope = ContextScope::construct(context.get(isolate)));
            let name = String::new_from_utf8_literal_with_type::<8, 8>(
                isolate,
                Ptr::new(rt::literal(b"(shell)\0")),
                NewStringType::Normal,
            );
            execute_string(
                isolate,
                Ptr::to(&mut String::new_from_utf8(isolate, str_, NewStringType::Normal, -1)).to_local_checked(),
                Local::from_local(name),
                true,
                true,
            );
        }
        // It is important not to pump the message loop when there are v8::Local
        // handles on the stack, as this may trigger a stackless GC.
        while pump_message_loop(platform, isolate, MessageLoopBehavior::DoNotWait) {}
    }
    rt::fprintf(*stderr.p(), c"\n".p(), rt::va!());
}

pub const BUFFER_SIZE: i32 = 256;

/// Executes a string within the current v8 context.
pub unsafe fn execute_string(
    isolate: Ptr<Isolate>,
    source: Local<String>,
    name: Local<Value>,
    print_result: bool,
    report_exceptions: bool,
) -> bool {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::local!(
        origin = ScriptOrigin::construct(name, 0, 0, false, -1, Local::new(), false, false, false, Local::new())
    );
    let context = isolate.get_current_context();
    let mut script = Local::<Script>::new();
    if !Script::compile(context, source, origin).to_local(script.p()) {
        // Print errors that happened during compilation.
        if report_exceptions {
            report_exception(isolate, try_catch);
        }
        false
    } else {
        let mut result = Local::<Value>::new();
        if !script.run(context).to_local(result.p()) {
            // Print errors that happened during execution.
            if report_exceptions {
                report_exception(isolate, try_catch);
            }
            false
        } else {
            if print_result && !result.is_undefined() {
                // If all went well and the result wasn't undefined then print
                // the returned value.
                rt::object!(str_ = Utf8Value::construct(isolate, result));
                let cstr = to_c_string(str_);
                rt::printf(c"%s\n".p(), rt::va!(cstr));
            }
            true
        }
    }
}

pub unsafe fn report_exception(isolate: Ptr<Isolate>, try_catch: Ptr<TryCatch>) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(exception = Utf8Value::construct(isolate, try_catch.exception()));
    let exception_string = to_c_string(exception);
    let message = try_catch.message();
    if message.base.is_empty() {
        // V8 didn't provide any extra information about this error; just
        // print the exception.
        rt::fprintf(*stderr.p(), c"%s\n".p(), rt::va!(exception_string));
    } else {
        // Print (filename):(line number): (message).
        rt::object!(filename = Utf8Value::construct(isolate, message.get_script_origin().resource_name()));
        let context = isolate.get_current_context();
        let filename_string = to_c_string(filename);
        let linenum = Ptr::to(&mut message.get_line_number(context)).from_just_move();
        rt::fprintf(*stderr.p(), c"%s:%i: %s\n".p(), rt::va!(filename_string, linenum, exception_string));
        // Print line of source code.
        rt::object!(
            sourceline = Utf8Value::construct(
                isolate,
                Local::from_local(Ptr::to(&mut message.get_source_line(context)).to_local_checked())
            )
        );
        let sourceline_string = to_c_string(sourceline);
        rt::fprintf(*stderr.p(), c"%s\n".p(), rt::va!(sourceline_string));
        // Print wavy underline (GetUnderline is deprecated).
        let start = Ptr::to(&mut message.get_start_column_with_context(context)).from_just_move();
        for _ in 0..start {
            rt::fprintf(*stderr.p(), c" ".p(), rt::va!());
        }
        let end = Ptr::to(&mut message.get_end_column_with_context(context)).from_just_move();
        for _ in start..end {
            rt::fprintf(*stderr.p(), c"^".p(), rt::va!());
        }
        rt::fprintf(*stderr.p(), c"\n".p(), rt::va!());
        let mut stack_trace_string = Local::<Value>::new();
        if try_catch.stack_trace(context).to_local(stack_trace_string.p())
            && stack_trace_string.is_string()
            && stack_trace_string.as_string().length() > 0
        {
            rt::object!(stack_trace = Utf8Value::construct(isolate, stack_trace_string));
            let err = to_c_string(stack_trace);
            rt::fprintf(*stderr.p(), c"%s\n".p(), rt::va!(err));
        }
    }
}
