// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-stack-traces.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_debug::{ScriptIdAndContext, StackFrame, StackTrace, StackTraceScriptData};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Integer, NewStringType, Number, String, Utf8Value};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, UnboundScript,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::{add_str_string, string, strstr};
use crate::lib::vector::vector;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_eq_4, check_le_2, check_ne, check_not_null, check_null, cmp_eq_impl_global,
    cmp_eq_impl_i32, cmp_eq_impl_i32_lhs, cmp_eq_impl_local, cmp_ne_impl_3, v8_fatal,
};
use crate::src::base::strings::sn_print_f;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::heap::memory_pool::ConstructMove;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, LocalContext, RegisterThreadedTest, compile_run_str, compile_run_with_origin_str,
    compile_run_with_origin_str_with_line_number, compile_with_origin_str, compile_with_origin_str_str, v8_str,
};

pub unsafe fn prepare_stack_trace42(
    context: Local<Context>,
    error: Local<Value>,
    trace: Local<Array>,
) -> MaybeLocal<Value> {
    MaybeLocal::<Value>::from_local_2::<Number>(Number::make_i32(CcTest::isolate(), 42))
}

pub unsafe fn prepare_stack_trace42_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Value> {
    prepare_stack_trace42(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn prepare_stack_trace_throw(
    context: Local<Context>,
    error: Local<Value>,
    trace: Local<Array>,
) -> MaybeLocal<Value> {
    let isolate = CcTest::isolate();
    let message = v8_str(c"42".as_ptr());
    Isolate::throw_exception(isolate, Exception::error(message, Local::<Value>::new()));
    MaybeLocal::new()
}

pub unsafe fn prepare_stack_trace_throw_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Value> {
    prepare_stack_trace_throw(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn test_isolate_prepare_stack_trace() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::set_prepare_stack_trace_callback(isolate, Some(prepare_stack_trace42_plain));
    let v = compile_run_str(c"new Error().stack".as_ptr());
    check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
    check_eq!(
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Number>::arrow(&v.as_number()) as *const Value,
            LocalContext::local(context)
        )),
        42,
        c"v.As<v8::Number>()->Int32Value(context.local()).FromJust() == 42"
    );
}

pub static REGISTER_ISOLATE_PREPARE_STACK_TRACE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_isolate_prepare_stack_trace() {
    RegisterThreadedTest::construct(
        REGISTER_ISOLATE_PREPARE_STACK_TRACE.p(),
        Some(test_isolate_prepare_stack_trace),
        c"IsolatePrepareStackTrace".as_ptr(),
    );
}

pub static REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_prepare_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE.p(),
        Some(test_isolate_prepare_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"IsolatePrepareStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE.p());
}

pub unsafe fn test_isolate_prepare_stack_trace_throw() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::set_prepare_stack_trace_callback(isolate, Some(prepare_stack_trace_throw_plain));
    let v = compile_run_str(c"try { new Error().stack } catch (e) { e }".as_ptr());
    check!(Value::is_native_error(Local::<Value>::arrow(&raw const v)), c"v->IsNativeError()");
    let message = Message::get(Local::<Message>::arrow(&Exception::create_message(isolate, v)));
    check!(
        Value::strict_equals(
            Local::<String>::arrow(&raw const message) as *const Value,
            Local::<Value>::from_local(v8_str(c"Uncaught Error: 42".as_ptr()))
        ),
        c"message->StrictEquals(v8_str(\"Uncaught Error: 42\"))"
    );
}

pub static REGISTER_ISOLATE_PREPARE_STACK_TRACE_THROW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_isolate_prepare_stack_trace_throw() {
    RegisterThreadedTest::construct(
        REGISTER_ISOLATE_PREPARE_STACK_TRACE_THROW.p(),
        Some(test_isolate_prepare_stack_trace_throw),
        c"IsolatePrepareStackTraceThrow".as_ptr(),
    );
}

pub static REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE_THROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_prepare_stack_trace_throw() {
    CcTest::construct(
        REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE_THROW.p(),
        Some(test_isolate_prepare_stack_trace_throw),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"IsolatePrepareStackTraceThrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE_THROW.p());
}

pub unsafe fn throw_v8_exception(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::fuzz();
    let foo = v8_str(c"foo".as_ptr());
    let message = v8_str(c"message".as_ptr());
    let error = Exception::error(foo, Local::<Value>::new());
    check!(Value::is_object(Local::<Value>::arrow(&raw const error)), c"error->IsObject()");
    let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
    check!(
        Maybe::<bool>::from_just_move(&mut Value::equals(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&error.as_()),
                context,
                Local::<Value>::from_local(message)
            ))),
            context,
            Local::<Value>::from_local(foo)
        )),
        c"error.As<v8::Object>() ->Get(context, message) .ToLocalChecked() ->Equals(context, foo) .FromJust()"
    );
    Isolate::throw_exception(FunctionCallbackInfo::<Value>::get_isolate(info), error);
    ReturnValue::<Value>::set_undefined(&mut FunctionCallbackInfo::<Value>::get_return_value(info));
}

pub unsafe fn test_exception_create_message() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let foo_str = v8_str(c"foo".as_ptr());
    let message_str = v8_str(c"message".as_ptr());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(
        LocalContext::isolate(context),
        true,
        10,
        StackTrace::OVERVIEW,
    );
    let fun = FunctionTemplate::make(
        LocalContext::isolate(context),
        Some(throw_v8_exception),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let global = Context::global(LocalContext::arrow(context));
    check!(Maybe::<bool>::from_just_move(&mut Object::set(Local::<Object>::arrow(&raw const global), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"throwV8Exception".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const fun), LocalContext::local(context)))))), c"global ->Set(context.local(), v8_str(\"throwV8Exception\"), fun->GetFunction(context.local()).ToLocalChecked()) .FromJust()");
    rt::object!(try_catch = TryCatch::construct(LocalContext::isolate(context)));
    compile_run_str(c"function f1() {\n  throwV8Exception();\n};\nf1();".as_ptr());
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    let mut error = TryCatch::exception(try_catch);
    check!(Value::is_object(Local::<Value>::arrow(&raw const error)), c"error->IsObject()");
    check!(Maybe::<bool>::from_just_move(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&error.as_()), LocalContext::local(context), Local::<Value>::from_local(message_str)))), LocalContext::local(context), Local::<Value>::from_local(foo_str))), c"error.As<v8::Object>() ->Get(context.local(), message_str) .ToLocalChecked() ->Equals(context.local(), foo_str) .FromJust()");
    let mut message = Exception::create_message(LocalContext::isolate(context), error);
    check!(!message.base.base.is_empty(), c"!message.IsEmpty()");
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Message::get_line_number(
            Local::<Message>::arrow(&raw const message),
            LocalContext::local(context)
        )),
        c"2 == message->GetLineNumber(context.local()).FromJust()"
    );
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Message::get_start_column_with_context(
            Local::<Message>::arrow(&raw const message),
            LocalContext::local(context)
        )),
        c"2 == message->GetStartColumn(context.local()).FromJust()"
    );
    let mut stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check!(!stack_trace.base.base.is_empty(), c"!stackTrace.IsEmpty()");
    check_eq!(
        2,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"2 == stackTrace->GetFrameCount()"
    );
    stack_trace = Exception::get_stack_trace(error);
    check!(!stack_trace.base.base.is_empty(), c"!stackTrace.IsEmpty()");
    check_eq!(
        2,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"2 == stackTrace->GetFrameCount()"
    );
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(
        LocalContext::isolate(context),
        false,
        10,
        StackTrace::OVERVIEW,
    );
    // Now check message location when set_capture_stack_trace_for_uncaught_exceptions
    // is false.
    TryCatch::reset(try_catch);
    compile_run_str(c"function f2() {\n  return throwV8Exception();\n};\nf2();".as_ptr());
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    error = TryCatch::exception(try_catch);
    check!(Value::is_object(Local::<Value>::arrow(&raw const error)), c"error->IsObject()");
    check!(Maybe::<bool>::from_just_move(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&error.as_()), LocalContext::local(context), Local::<Value>::from_local(message_str)))), LocalContext::local(context), Local::<Value>::from_local(foo_str))), c"error.As<v8::Object>() ->Get(context.local(), message_str) .ToLocalChecked() ->Equals(context.local(), foo_str) .FromJust()");
    message = Exception::create_message(LocalContext::isolate(context), error);
    check!(!message.base.base.is_empty(), c"!message.IsEmpty()");
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Message::get_line_number(
            Local::<Message>::arrow(&raw const message),
            LocalContext::local(context)
        )),
        c"2 == message->GetLineNumber(context.local()).FromJust()"
    );
    check_eq!(
        9,
        Maybe::<i32>::from_just_move(&mut Message::get_start_column_with_context(
            Local::<Message>::arrow(&raw const message),
            LocalContext::local(context)
        )),
        c"9 == message->GetStartColumn(context.local()).FromJust()"
    );
    // Should be empty stack trace.
    stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check!(stack_trace.base.base.is_empty(), c"stackTrace.IsEmpty()");
    check!(Exception::get_stack_trace(error).base.base.is_empty(), c"v8::Exception::GetStackTrace(error).IsEmpty()");
}

pub static REGISTER_EXCEPTION_CREATE_MESSAGE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_exception_create_message() {
    RegisterThreadedTest::construct(
        REGISTER_EXCEPTION_CREATE_MESSAGE.p(),
        Some(test_exception_create_message),
        c"ExceptionCreateMessage".as_ptr(),
    );
}

pub static REGISTER_TEST_EXCEPTION_CREATE_MESSAGE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_exception_create_message() {
    CcTest::construct(
        REGISTER_TEST_EXCEPTION_CREATE_MESSAGE.p(),
        Some(test_exception_create_message),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"ExceptionCreateMessage".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXCEPTION_CREATE_MESSAGE.p());
}

/// TODO(szuend): Re-enable as a threaded test once investigated and fixed.
/// THREADED_TEST(StackTrace) {
pub unsafe fn test_stack_trace() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let source: *const i8 = c"function foo() { FAIL.FAIL; }; foo();".as_ptr();
    let src = v8_str(source);
    let origin = v8_str(c"stack-trace-test".as_ptr());
    rt::scoped!(
        ScriptCompilerSource,
        script_source = {
            let mut t = rt::room!(ScriptOrigin);
            ScriptOrigin::construct(
                &raw mut t,
                Local::<Value>::from_local(origin),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new(),
            );
            ScriptCompilerSource::with_origin(
                src,
                &raw mut t,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>(),
            )
        }
    );
    check!(Script::run(Local::<Script>::arrow(&UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(&MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(LocalContext::isolate(context), &raw mut script_source, ScriptCompiler::NO_COMPILE_OPTIONS, NoCacheReason::NoCacheNoReason))))), LocalContext::local(context)).is_empty(), c"v8::ScriptCompiler::CompileUnboundScript(context.isolate(), &script_source) .ToLocalChecked() ->BindToCurrentContext() ->Run(context.local()) .IsEmpty()");
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    rt::object!(
        stack = Utf8Value::construct(
            LocalContext::isolate(context),
            MaybeLocal::<Value>::to_local_checked(&mut TryCatch::stack_trace(try_catch, LocalContext::local(context)))
        )
    );
    check_not_null!(
        strstr(Utf8Value::deref_mut(stack), c"at foo (stack-trace-test".as_ptr()),
        c"(strstr(*stack, \"at foo (stack-trace-test\")) != nullptr"
    );
}

pub static REGISTER_TEST_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_STACK_TRACE.p(),
        Some(test_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"StackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_TRACE.p());
}

/// Checks that a StackFrame has certain expected values.
pub unsafe fn check_stack_frame(
    expected_script_name: *const i8,
    expected_script_source: *const i8,
    expected_script_source_mapping_url: *const i8,
    expected_func_name: *const i8,
    expected_line_number: i32,
    expected_column: i32,
    expected_source_position: i32,
    is_eval: bool,
    is_constructor: bool,
    frame: Local<StackFrame>,
) {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        func_name = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(StackFrame::get_function_name(Local::<StackFrame>::arrow(&raw const frame)))
        )
    );
    rt::object!(
        script_name = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(StackFrame::get_script_name(Local::<StackFrame>::arrow(&raw const frame)))
        )
    );
    rt::object!(
        script_source = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(StackFrame::get_script_source(Local::<StackFrame>::arrow(&raw const frame)))
        )
    );
    rt::object!(
        script_source_mapping_url = Utf8Value::construct(
            CcTest::isolate(),
            Local::<Value>::from_local(StackFrame::get_script_source_mapping_url(Local::<StackFrame>::arrow(
                &raw const frame
            )))
        )
    );
    if Utf8Value::deref_mut(script_name).is_null() {
        // The situation where there is no associated script, like for evals.
        check_null!(expected_script_name, c"(expected_script_name) == nullptr");
    } else {
        check_not_null!(
            strstr(Utf8Value::deref_mut(script_name), expected_script_name),
            c"(strstr(*script_name, expected_script_name)) != nullptr"
        );
    }
    check_not_null!(
        strstr(Utf8Value::deref_mut(script_source), expected_script_source),
        c"(strstr(*script_source, expected_script_source)) != nullptr"
    );
    if Utf8Value::deref_mut(script_source_mapping_url).is_null() {
        check_null!(expected_script_source_mapping_url, c"(expected_script_source_mapping_url) == nullptr");
    } else {
        check_not_null!(expected_script_source_mapping_url, c"(expected_script_source_mapping_url) != nullptr");
        check_not_null!(
            strstr(Utf8Value::deref_mut(script_source_mapping_url), expected_script_source_mapping_url),
            c"(strstr(*script_source_mapping_url, expected_script_source_mapping_url)) != nullptr"
        );
    }
    if !StackFrame::get_function_name(Local::<StackFrame>::arrow(&raw const frame)).base.base.is_empty() {
        check_not_null!(
            strstr(Utf8Value::deref_mut(func_name), expected_func_name),
            c"(strstr(*func_name, expected_func_name)) != nullptr"
        );
    }
    check_eq!(
        expected_line_number,
        StackFrame::get_line_number(Local::<StackFrame>::arrow(&raw const frame)),
        c"expected_line_number == frame->GetLineNumber()"
    );
    check_eq!(
        expected_column,
        StackFrame::get_column(Local::<StackFrame>::arrow(&raw const frame)),
        c"expected_column == frame->GetColumn()"
    );
    check_eq_4!(
        is_eval,
        StackFrame::is_eval(Local::<StackFrame>::arrow(&raw const frame)),
        c"is_eval == frame->IsEval()"
    );
    check_eq_4!(
        is_constructor,
        StackFrame::is_constructor(Local::<StackFrame>::arrow(&raw const frame)),
        c"is_constructor == frame->IsConstructor()"
    );
    check_eq!(
        expected_source_position,
        StackFrame::get_source_position(Local::<StackFrame>::arrow(&raw const frame)),
        c"expected_source_position == frame->GetSourcePosition()"
    );
    check!(StackFrame::is_user_java_script(Local::<StackFrame>::arrow(&raw const frame)), c"frame->IsUserJavaScript()");
}

// Tests the C++ StackTrace API.

/// Test getting OVERVIEW information. Should ignore information that is not
/// script name, function name, line number, and column offset.
pub static OVERVIEW_SOURCE_EVAL: rt::Global<*const i8> = rt::Global::new(c"new foo();".as_ptr());

pub static OVERVIEW_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function bar() {\n  var y; AnalyzeStackInNativeCode(1);\n}\nfunction foo() {\n\n  bar();\n}\n//# sourceMappingURL=http://foobar.com/overview.ts\nvar x;eval('new foo();');".as_ptr());

/// Test getting DETAILED information.
pub static DETAILED_SOURCE: rt::Global<*const i8> = rt::Global::new(
    c"function bat() {AnalyzeStackInNativeCode(2);\n}\n\nfunction baz() {\n  bat();\n}\neval('new baz();');".as_ptr(),
);

/// Test using function.name and function.displayName in stack trace
pub static FUNCTION_NAME_SOURCE: rt::Const<[i8; 390]> = rt::Const::new(rt::chars(b"function bar(function_name, display_name, testGroup) {\n  var f = new Function(`AnalyzeStackInNativeCode(${testGroup});`);\n  if (function_name) {\n    Object.defineProperty(f, 'name', { value: function_name });\n  }\n  if (display_name) {\n    f.displayName = display_name;  }\n  f()\n}\nbar('function.name', undefined, 3);\nbar('function.name', 'function.displayName', 4);\nbar(239, undefined, 5);\n"));

/// Maybe it's a bit pathological to depend on the exact format of the wrapper
/// the Function constructor puts around it's input string. If this becomes a
/// hassle, maybe come up with some regex matching approach?
pub static FUNCTION_NAME_SOURCE_ANON3: rt::Const<[i8; 57]> =
    rt::Const::new(rt::chars(b"(function anonymous(\n) {\nAnalyzeStackInNativeCode(3);\n})"));

pub static FUNCTION_NAME_SOURCE_ANON4: rt::Const<[i8; 57]> =
    rt::Const::new(rt::chars(b"(function anonymous(\n) {\nAnalyzeStackInNativeCode(4);\n})"));

pub static FUNCTION_NAME_SOURCE_ANON5: rt::Const<[i8; 57]> =
    rt::Const::new(rt::chars(b"(function anonymous(\n) {\nAnalyzeStackInNativeCode(5);\n})"));

pub unsafe fn analyze_stack_in_native_code(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let origin: *const i8 = c"capture-stack-trace-test".as_ptr();
    let overview_test: i32 = 1;
    let detailed_test: i32 = 2;
    let function_name: i32 = 3;
    let function_name_and_display_name: i32 = 4;
    let function_name_is_not_string: i32 = 5;
    check_eq!(FunctionCallbackInfo::<Value>::length(info), 1, c"info.Length() == 1");
    let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let test_group = Maybe::<i32>::from_just_move(&mut Value::int32_value(
        Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
        context,
    ));
    if test_group == overview_test {
        let stack_trace =
            StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 10, StackTrace::OVERVIEW);
        check_eq!(
            4,
            StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
            c"4 == stackTrace->GetFrameCount()"
        );
        check_stack_frame(
            origin,
            *OVERVIEW_SOURCE.p(),
            c"//foobar.com/overview.ts".as_ptr(),
            c"bar".as_ptr(),
            2,
            10,
            26,
            false,
            false,
            StackTrace::get_frame(
                Local::<StackTrace>::arrow(&raw const stack_trace),
                FunctionCallbackInfo::<Value>::get_isolate(info),
                0,
            ),
        );
        check_stack_frame(
            origin,
            *OVERVIEW_SOURCE.p(),
            c"//foobar.com/overview.ts".as_ptr(),
            c"foo".as_ptr(),
            6,
            3,
            77,
            false,
            true,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 1),
        );
        // This is the source string inside the eval which has the call to foo.
        check_stack_frame(
            std::ptr::null::<i8>(),
            c"new foo();".as_ptr(),
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            1,
            1,
            0,
            true,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 2),
        );
        // The last frame is an anonymous function which has the initial eval call.
        check_stack_frame(
            origin,
            *OVERVIEW_SOURCE.p(),
            c"//foobar.com/overview.ts".as_ptr(),
            rt::EMPTY.as_ptr(),
            9,
            7,
            143,
            false,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 3),
        );
    } else if test_group == detailed_test {
        let stack_trace =
            StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 10, StackTrace::DETAILED);
        check_eq!(
            4,
            StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
            c"4 == stackTrace->GetFrameCount()"
        );
        check_stack_frame(
            origin,
            *DETAILED_SOURCE.p(),
            std::ptr::null::<i8>(),
            c"bat".as_ptr(),
            4,
            22,
            16,
            false,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0),
        );
        check_stack_frame(
            origin,
            *DETAILED_SOURCE.p(),
            std::ptr::null::<i8>(),
            c"baz".as_ptr(),
            8,
            3,
            67,
            false,
            true,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 1),
        );
        let is_eval = true;
        // This is the source string inside the eval which has the call to baz.
        check_stack_frame(
            std::ptr::null::<i8>(),
            c"new baz();".as_ptr(),
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            1,
            1,
            0,
            is_eval,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 2),
        );
        // The last frame is an anonymous function which has the initial eval call.
        check_stack_frame(
            origin,
            *DETAILED_SOURCE.p(),
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            10,
            1,
            76,
            false,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 3),
        );
    } else if test_group == function_name {
        let stack_trace =
            StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 5, StackTrace::OVERVIEW);
        check_eq!(
            3,
            StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
            c"3 == stackTrace->GetFrameCount()"
        );
        check_stack_frame(
            std::ptr::null::<i8>(),
            FUNCTION_NAME_SOURCE_ANON3.p() as *const i8,
            std::ptr::null::<i8>(),
            c"function.name".as_ptr(),
            3,
            1,
            25,
            true,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0),
        );
    } else if test_group == function_name_and_display_name {
        let stack_trace =
            StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 5, StackTrace::OVERVIEW);
        check_eq!(
            3,
            StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
            c"3 == stackTrace->GetFrameCount()"
        );
        check_stack_frame(
            std::ptr::null::<i8>(),
            FUNCTION_NAME_SOURCE_ANON4.p() as *const i8,
            std::ptr::null::<i8>(),
            c"function.name".as_ptr(),
            3,
            1,
            25,
            true,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0),
        );
    } else if test_group == function_name_is_not_string {
        let stack_trace =
            StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 5, StackTrace::OVERVIEW);
        check_eq!(
            3,
            StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
            c"3 == stackTrace->GetFrameCount()"
        );
        check_stack_frame(
            std::ptr::null::<i8>(),
            FUNCTION_NAME_SOURCE_ANON5.p() as *const i8,
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            3,
            1,
            25,
            true,
            false,
            StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0),
        );
    }
}

pub unsafe fn test_capture_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let origin = v8_str(c"capture-stack-trace-test".as_ptr());
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackInNativeCode".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(analyze_stack_in_native_code),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let overview_src = v8_str(*OVERVIEW_SOURCE.p());
    rt::scoped!(
        ScriptCompilerSource,
        script_source = {
            let mut t = rt::room!(ScriptOrigin);
            ScriptOrigin::construct(
                &raw mut t,
                Local::<Value>::from_local(origin),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new(),
            );
            ScriptCompilerSource::with_origin(
                overview_src,
                &raw mut t,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>(),
            )
        }
    );
    let overview_result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(
            &MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(
                isolate,
                &raw mut script_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            )),
        ))),
        LocalContext::local(context),
    ));
    check!(!overview_result.base.base.is_empty(), c"!overview_result.IsEmpty()");
    check!(Value::is_object(Local::<Value>::arrow(&raw const overview_result)), c"overview_result->IsObject()");
    let detailed_src = v8_str(*DETAILED_SOURCE.p());
    // Make the script using a non-zero line and column offset.
    rt::local!(
        detailed_origin = ScriptOrigin::construct(
            Local::<Value>::from_local(origin),
            3,
            5,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new()
        )
    );
    rt::scoped!(
        ScriptCompilerSource,
        script_source2 = ScriptCompilerSource::with_origin(
            detailed_src,
            detailed_origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    let detailed_script = MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(
        isolate,
        &raw mut script_source2,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ));
    let detailed_result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(
            &raw const detailed_script,
        ))),
        LocalContext::local(context),
    ));
    check!(!detailed_result.base.base.is_empty(), c"!detailed_result.IsEmpty()");
    check!(Value::is_object(Local::<Value>::arrow(&raw const detailed_result)), c"detailed_result->IsObject()");
    let function_name_src =
        String::new_from_utf8_literal_with_type::<390, 390>(isolate, FUNCTION_NAME_SOURCE.p(), NewStringType::Normal);
    rt::scoped!(
        ScriptCompilerSource,
        script_source3 = {
            let mut t = rt::room!(ScriptOrigin);
            ScriptOrigin::construct(
                &raw mut t,
                Local::<Value>::from_local(origin),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new(),
            );
            ScriptCompilerSource::with_origin(
                function_name_src,
                &raw mut t,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>(),
            )
        }
    );
    let function_name_result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(
            &MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(
                isolate,
                &raw mut script_source3,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            )),
        ))),
        LocalContext::local(context),
    ));
    check!(!function_name_result.base.base.is_empty(), c"!function_name_result.IsEmpty()");
}

pub static REGISTER_CAPTURE_STACK_TRACE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_capture_stack_trace() {
    RegisterThreadedTest::construct(
        REGISTER_CAPTURE_STACK_TRACE.p(),
        Some(test_capture_stack_trace),
        c"CaptureStackTrace".as_ptr(),
    );
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_CAPTURE_STACK_TRACE.p(),
        Some(test_capture_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE.p());
}

pub static REPORT_COUNT: rt::Global<i32> = rt::Global::new(0);

/// Test uncaught exception
pub static UNCAUGHT_EXCEPTION_SOURCE: rt::Const<[i8; 60]> =
    rt::Const::new(rt::chars(b"function foo() {\n  throw 1;\n};\nfunction bar() {\n  foo();\n};"));

pub unsafe fn stack_trace_for_uncaught_exception_listener(message: Local<Message>, p2: Local<Value>) {
    *REPORT_COUNT.p() = (*REPORT_COUNT.p()).wrapping_add(1);
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check_eq!(
        2,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"2 == stack_trace->GetFrameCount()"
    );
    check_stack_frame(
        c"origin".as_ptr(),
        UNCAUGHT_EXCEPTION_SOURCE.p() as *const i8,
        std::ptr::null::<i8>(),
        c"foo".as_ptr(),
        2,
        3,
        19,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), CcTest::isolate(), 0),
    );
    check_stack_frame(
        c"origin".as_ptr(),
        UNCAUGHT_EXCEPTION_SOURCE.p() as *const i8,
        std::ptr::null::<i8>(),
        c"bar".as_ptr(),
        5,
        3,
        50,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), CcTest::isolate(), 1),
    );
}

pub unsafe fn stack_trace_for_uncaught_exception_listener_plain(p0: usize, p1: usize) {
    stack_trace_for_uncaught_exception_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn test_capture_stack_trace_for_uncaught_exception() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::add_message_listener(
        isolate,
        Some(stack_trace_for_uncaught_exception_listener_plain),
        Local::<Value>::new(),
    );
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_with_origin_str(UNCAUGHT_EXCEPTION_SOURCE.p() as *const i8, c"origin".as_ptr());
    let global = Context::global(LocalContext::arrow(env));
    let trouble = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const global),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"bar".as_ptr())),
    ));
    check!(Value::is_function(Local::<Value>::arrow(&raw const trouble)), c"trouble->IsFunction()");
    check!(
        Function::call(
            Function::cast(Local::<Value>::deref(&raw const trouble)),
            LocalContext::local(env),
            Local::<Value>::from_local_object(global),
            0,
            std::ptr::null_mut::<Local<Value>>()
        )
        .is_empty(),
        c"v8::Function::Cast(*trouble) ->Call(env.local(), global, 0, nullptr) .IsEmpty()"
    );
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(stack_trace_for_uncaught_exception_listener_plain));
    check_eq!(1, *REPORT_COUNT.p(), c"1 == report_count");
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_uncaught_exception() {
    CcTest::construct(
        REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION.p(),
        Some(test_capture_stack_trace_for_uncaught_exception),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForUncaughtException".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION.p());
}

pub unsafe fn test_capture_stack_trace_for_uncaught_exception_huge_stack_trace_limit() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_str(c"function foo() { return new Error().stack; }\nfunction bar() { return foo(); }\nfunction stackWithLimit(limit) {\n  Error.stackTraceLimit = limit;\n  return bar();\n}\n".as_ptr());
    let expected = compile_run_str(c"stackWithLimit(10)".as_ptr());
    check!(Value::is_string(Local::<Value>::arrow(&raw const expected)), c"expected->IsString()");
    // For these limits, limit * CallSiteInfo::Fields::Count overflows.
    {
        let mut t = rt::room!([*const i8; 3]);
        *(&raw mut t as *mut *const i8) = c"858993460".as_ptr();
        *(&raw mut t as *mut *const i8).add(1) = c"858993461".as_ptr();
        *(&raw mut t as *mut *const i8).add(2) = c"Infinity".as_ptr();
        let range = initializer_list::<*const i8>::of(&raw mut t);
        for limit in rt::values(range.begin(), range.end()) {
            let mut source = rt::room!(string);
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        *t_3.p() = string::with_s(c"stackWithLimit(".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    limit,
                );
                add_str_string(&raw mut source, t_2.live(), c")".as_ptr());
            }
            let _source = rt::guard(&raw mut source);
            check!(
                Value::strict_equals(
                    Local::<Value>::arrow(&compile_run_str(string::c_str(&raw const source))),
                    expected
                ),
                c"CompileRun(source.c_str())->StrictEquals(expected)"
            );
        }
    }
    // Small limits must still trim the stack trace.
    check!(
        Value::is_true(Local::<Value>::arrow(&compile_run_str(
            c"stackWithLimit(1).split('\\n').length === 2".as_ptr()
        ))),
        c"CompileRun(\"stackWithLimit(1).split('\\\\n').length === 2\")->IsTrue()"
    );
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_HUGE_STACK_TRACE_LIMIT: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_uncaught_exception_huge_stack_trace_limit() {
    CcTest::construct(
        REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_HUGE_STACK_TRACE_LIMIT.p(),
        Some(test_capture_stack_trace_for_uncaught_exception_huge_stack_trace_limit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_HUGE_STACK_TRACE_LIMIT.p());
}

/// Test uncaught exception in a setter
pub static UNCAUGHT_SETTER_EXCEPTION_SOURCE: rt::Const<[i8; 272]> = rt::Const::new(rt::chars(b"var setters = ['column', 'lineNumber', 'scriptName',\n    'scriptNameOrSourceURL', 'functionName', 'isEval',\n    'isConstructor'];\nfor (let i = 0; i < setters.length; i++) {\n  let prop = setters[i];\n  Object.prototype.__defineSetter__(prop, function() { throw prop; });\n}\n"));

pub unsafe fn stack_trace_for_uncaught_exception_and_setters_listener(message: Local<Message>, value: Local<Value>) {
    check!(Value::is_object(Local::<Value>::arrow(&raw const value)), c"value->IsObject()");
    let isolate = CcTest::isolate();
    let context = Isolate::get_current_context(isolate);
    *REPORT_COUNT.p() = (*REPORT_COUNT.p()).wrapping_add(1);
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check_eq!(
        1,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"1 == stack_trace->GetFrameCount()"
    );
    check_stack_frame(
        std::ptr::null::<i8>(),
        c"throw 'exception';".as_ptr(),
        std::ptr::null::<i8>(),
        std::ptr::null::<i8>(),
        1,
        1,
        0,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0),
    );
    let stack_frame = StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0);
    let object = Local::<Object>::cast(value);
    check!(Object::set(Local::<Object>::arrow(&raw const object), context, Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<11, 11>(isolate, rt::literal(b"lineNumber\0"), NewStringType::Normal)), Local::<Value>::from_local_integer(Integer::make(isolate, StackFrame::get_line_number(Local::<StackFrame>::arrow(&raw const stack_frame))))).is_nothing(), c"object ->Set(context, v8::String::NewFromUtf8Literal(isolate, \"lineNumber\"), v8::Integer::New(isolate, stack_frame->GetLineNumber())) .IsNothing()");
}

pub unsafe fn stack_trace_for_uncaught_exception_and_setters_listener_plain(p0: usize, p1: usize) {
    stack_trace_for_uncaught_exception_and_setters_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn test_capture_stack_trace_for_uncaught_exception_and_setters() {
    *REPORT_COUNT.p() = 0;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    Isolate::add_message_listener(
        isolate,
        Some(stack_trace_for_uncaught_exception_and_setters_listener_plain),
        Local::<Value>::from_local_object(object),
    );
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 1024, StackTrace::DETAILED);
    compile_run_str(UNCAUGHT_SETTER_EXCEPTION_SOURCE.p() as *const i8);
    compile_run_str(c"throw 'exception';".as_ptr());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(stack_trace_for_uncaught_exception_and_setters_listener_plain));
    check!(Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&raw const object), Isolate::get_current_context(isolate), Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<11, 11>(isolate, rt::literal(b"lineNumber\0"), NewStringType::Normal)))))), c"object ->Get(isolate->GetCurrentContext(), v8::String::NewFromUtf8Literal(isolate, \"lineNumber\")) .ToLocalChecked() ->IsUndefined()");
    check_eq!(*REPORT_COUNT.p(), 1, c"report_count == 1");
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_AND_SETTERS: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_uncaught_exception_and_setters() {
    CcTest::construct(
        REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_AND_SETTERS.p(),
        Some(test_capture_stack_trace_for_uncaught_exception_and_setters),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForUncaughtExceptionAndSetters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_AND_SETTERS.p());
}

pub static FUNCTIONS_WITH_FUNCTION_NAME: rt::Const<[i8; 435]> = rt::Const::new(rt::chars(b"function gen(name, counter) {\n  var f = function foo() {\n    if (counter === 0)\n      throw 1;\n    gen(name, counter - 1)();\n  };\n  if (counter == 3) {\n    Object.defineProperty(f, 'name', {get: function(){ throw 239; }});\n  } else {\n    Object.defineProperty(f, 'name', {writable:true});\n    if (counter == 2)\n      f.name = 42;\n    else\n      f.name = name + ':' + counter;\n  }\n  return f;\n};//# sourceMappingURL=local/functional.sc"));

pub static FUNCTIONS_WITH_FUNCTION_NAME_CALLER: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"gen('foo', 3)();"));

pub unsafe fn stack_trace_function_name_listener(message: Local<Message>, p2: Local<Value>) {
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    let isolate = CcTest::isolate();
    check_eq!(
        5,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"5 == stack_trace->GetFrameCount()"
    );
    check_stack_frame(
        c"origin".as_ptr(),
        FUNCTIONS_WITH_FUNCTION_NAME.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo:0".as_ptr(),
        4,
        7,
        86,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 0),
    );
    check_stack_frame(
        c"origin".as_ptr(),
        FUNCTIONS_WITH_FUNCTION_NAME.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo:1".as_ptr(),
        5,
        27,
        121,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 1),
    );
    check_stack_frame(
        c"origin".as_ptr(),
        FUNCTIONS_WITH_FUNCTION_NAME.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo".as_ptr(),
        5,
        27,
        121,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 2),
    );
    check_stack_frame(
        c"origin".as_ptr(),
        FUNCTIONS_WITH_FUNCTION_NAME.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo".as_ptr(),
        5,
        27,
        121,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 3),
    );
    check_stack_frame(
        c"origin".as_ptr(),
        FUNCTIONS_WITH_FUNCTION_NAME_CALLER.p() as *const i8,
        std::ptr::null::<i8>(),
        rt::EMPTY.as_ptr(),
        1,
        14,
        13,
        false,
        false,
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack_trace), isolate, 4),
    );
}

pub unsafe fn stack_trace_function_name_listener_plain(p0: usize, p1: usize) {
    stack_trace_function_name_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn test_get_stack_trace_contains_functions_with_function_name() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    compile_run_with_origin_str(FUNCTIONS_WITH_FUNCTION_NAME.p() as *const i8, c"origin".as_ptr());
    Isolate::add_message_listener(isolate, Some(stack_trace_function_name_listener_plain), Local::<Value>::new());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_with_origin_str(FUNCTIONS_WITH_FUNCTION_NAME_CALLER.p() as *const i8, c"origin".as_ptr());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(stack_trace_function_name_listener_plain));
}

pub static REGISTER_TEST_GET_STACK_TRACE_CONTAINS_FUNCTIONS_WITH_FUNCTION_NAME: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_get_stack_trace_contains_functions_with_function_name() {
    CcTest::construct(
        REGISTER_TEST_GET_STACK_TRACE_CONTAINS_FUNCTIONS_WITH_FUNCTION_NAME.p(),
        Some(test_get_stack_trace_contains_functions_with_function_name),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"GetStackTraceContainsFunctionsWithFunctionName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_STACK_TRACE_CONTAINS_FUNCTIONS_WITH_FUNCTION_NAME.p());
}

pub unsafe fn rethrow_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check!(!stack_trace.base.base.is_empty(), c"!stack_trace.IsEmpty()");
    let frame_count = StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace));
    check_eq!(3, frame_count, c"3 == frame_count");
    let mut line_number: [i32; 3] = [1, 2, 5];
    for i in 0..frame_count {
        check_eq!(
            *(&raw mut line_number as *mut i32).offset(i as isize),
            StackFrame::get_line_number(Local::<StackFrame>::arrow(&StackTrace::get_frame(
                Local::<StackTrace>::arrow(&raw const stack_trace),
                CcTest::isolate(),
                i as u32
            ))),
            c"line_number[i] == stack_trace->GetFrame(CcTest::isolate(), i)->GetLineNumber()"
        );
    }
}

pub unsafe fn rethrow_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that we only return the stack trace at the site where the exception
/// is first thrown (not where it is rethrown).
pub unsafe fn test_rethrow_stack_trace() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // We make sure that
    // - the stack trace of the reference_error in g() is reported.
    // - the stack trace is not overwritten when e1 is rethrown by t().
    // - the stack trace of e2 does not overwrite that of e1.
    let source: *const i8 = c"function g() { error; }          \nfunction f() { g(); }            \nfunction t(e) { throw e; }       \ntry {                            \n  f();                           \n} catch (e1) {                   \n  try {                          \n    error;                       \n  } catch (e2) {                 \n    t(e1);                       \n  }                              \n}                                \n".as_ptr();
    Isolate::add_message_listener(isolate, Some(rethrow_stack_trace_handler_plain), Local::<Value>::new());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(rethrow_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_RETHROW_STACK_TRACE.p(),
        Some(test_rethrow_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_STACK_TRACE.p());
}

pub unsafe fn rethrow_primitive_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check!(!stack_trace.base.base.is_empty(), c"!stack_trace.IsEmpty()");
    let frame_count = StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace));
    check_eq!(2, frame_count, c"2 == frame_count");
    let mut line_number: [i32; 2] = [3, 7];
    for i in 0..frame_count {
        check_eq!(
            *(&raw mut line_number as *mut i32).offset(i as isize),
            StackFrame::get_line_number(Local::<StackFrame>::arrow(&StackTrace::get_frame(
                Local::<StackTrace>::arrow(&raw const stack_trace),
                CcTest::isolate(),
                i as u32
            ))),
            c"line_number[i] == stack_trace->GetFrame(CcTest::isolate(), i)->GetLineNumber()"
        );
    }
}

pub unsafe fn rethrow_primitive_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_primitive_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that we do not recognize identity for primitive exceptions.
pub unsafe fn test_rethrow_primitive_stack_trace() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // We do not capture stack trace for non Error objects on creation time.
    // Instead, we capture the stack trace on last throw.
    let source: *const i8 = c"function g() { throw 404; }      \nfunction f() { g(); }            \nfunction t(e) { throw e; }       \ntry {                            \n  f();                           \n} catch (e1) {                   \n  t(e1)                          \n}                                \n".as_ptr();
    Isolate::add_message_listener(isolate, Some(rethrow_primitive_stack_trace_handler_plain), Local::<Value>::new());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(rethrow_primitive_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_PRIMITIVE_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_primitive_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_RETHROW_PRIMITIVE_STACK_TRACE.p(),
        Some(test_rethrow_primitive_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowPrimitiveStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_PRIMITIVE_STACK_TRACE.p());
}

pub unsafe fn rethrow_existing_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check!(!stack_trace.base.base.is_empty(), c"!stack_trace.IsEmpty()");
    check_eq!(
        1,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"1 == stack_trace->GetFrameCount()"
    );
    check_eq!(
        1,
        StackFrame::get_line_number(Local::<StackFrame>::arrow(&StackTrace::get_frame(
            Local::<StackTrace>::arrow(&raw const stack_trace),
            CcTest::isolate(),
            0
        ))),
        c"1 == stack_trace->GetFrame(CcTest::isolate(), 0)->GetLineNumber()"
    );
}

pub unsafe fn rethrow_existing_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_existing_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that the stack trace is captured when the error object is created and
/// not where it is thrown.
pub unsafe fn test_rethrow_existing_stack_trace() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source: *const i8 = c"var e = new Error();           \nthrow e;                       \n".as_ptr();
    Isolate::add_message_listener(isolate, Some(rethrow_existing_stack_trace_handler_plain), Local::<Value>::new());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(rethrow_existing_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_EXISTING_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_existing_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_RETHROW_EXISTING_STACK_TRACE.p(),
        Some(test_rethrow_existing_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowExistingStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_EXISTING_STACK_TRACE.p());
}

pub unsafe fn rethrow_bogus_error_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
    check!(!stack_trace.base.base.is_empty(), c"!stack_trace.IsEmpty()");
    check_eq!(
        1,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"1 == stack_trace->GetFrameCount()"
    );
    check_eq!(
        1,
        StackFrame::get_line_number(Local::<StackFrame>::arrow(&StackTrace::get_frame(
            Local::<StackTrace>::arrow(&raw const stack_trace),
            CcTest::isolate(),
            0
        ))),
        c"1 == stack_trace->GetFrame(CcTest::isolate(), 0)->GetLineNumber()"
    );
}

pub unsafe fn rethrow_bogus_error_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_bogus_error_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that the stack trace is captured where the bogus Error object is created
/// and not where it is thrown.
pub unsafe fn test_rethrow_bogus_error_stack_trace() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source: *const i8 = c"var e = {__proto__: new Error()} \nthrow e.__proto__;               \n".as_ptr();
    Isolate::add_message_listener(isolate, Some(rethrow_bogus_error_stack_trace_handler_plain), Local::<Value>::new());
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, false, 10, StackTrace::OVERVIEW);
    Isolate::remove_message_listeners(isolate, Some(rethrow_bogus_error_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_BOGUS_ERROR_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_bogus_error_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_RETHROW_BOGUS_ERROR_STACK_TRACE.p(),
        Some(test_rethrow_bogus_error_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowBogusErrorStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_BOGUS_ERROR_STACK_TRACE.p());
}

pub unsafe fn analyze_stack_of_eval_with_source_url(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let stack_trace =
        StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 10, StackTrace::DETAILED);
    check_eq!(
        5,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"5 == stackTrace->GetFrameCount()"
    );
    let url = v8_str(c"eval_url".as_ptr());
    for i in 0..3i32 {
        let name = StackFrame::get_script_name_or_source_url(Local::<StackFrame>::arrow(&StackTrace::get_frame(
            Local::<StackTrace>::arrow(&raw const stack_trace),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            i as u32,
        )));
        check!(!name.base.base.is_empty(), c"!name.IsEmpty()");
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<String>::arrow(&raw const url) as *const Value,
                Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
                Local::<Value>::from_local(name)
            )),
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn test_source_url_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackOfEvalWithSourceURL".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(analyze_stack_of_eval_with_source_url),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfEvalWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\neval('(' + outer +')()%s');".as_ptr();
    rt::local!(code, array<i8, 1024>);
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//# sourceURL=eval_url".as_ptr()),
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_str(array::<i8, 1024>::data_mut(code)))),
        c"CompileRun(code.data())->IsUndefined()"
    );
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//@ sourceURL=eval_url".as_ptr()),
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_str(array::<i8, 1024>::data_mut(code)))),
        c"CompileRun(code.data())->IsUndefined()"
    );
}

pub static REGISTER_TEST_SOURCE_URL_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_source_url_in_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_SOURCE_URL_IN_STACK_TRACE.p(),
        Some(test_source_url_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"SourceURLInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SOURCE_URL_IN_STACK_TRACE.p());
}

pub static SCRIPT_ID_IN_STACK: rt::Global<[i32; 2]> = rt::Global::zeroed();

pub unsafe fn analyze_script_id_in_stack(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let stack_trace =
        StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 10, StackTrace::SCRIPT_ID);
    check_eq!(
        2,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"2 == stackTrace->GetFrameCount()"
    );
    for i in 0..2i32 {
        *(SCRIPT_ID_IN_STACK.p() as *mut i32).offset(i as isize) =
            StackFrame::get_script_id(Local::<StackFrame>::arrow(&StackTrace::get_frame(
                Local::<StackTrace>::arrow(&raw const stack_trace),
                FunctionCallbackInfo::<Value>::get_isolate(info),
                i as u32,
            )));
    }
}

pub unsafe fn test_script_id_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeScriptIdInStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(analyze_script_id_in_stack),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let script_source = v8_str(c"function foo() {\n  AnalyzeScriptIdInStack();}\nfoo();\n".as_ptr());
    let script = compile_with_origin_str(script_source, c"test".as_ptr(), false);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    for i in 0..2i32 {
        let _cmp = cmp_ne_impl_3(*(SCRIPT_ID_IN_STACK.p() as *mut i32).offset(i as isize), Message::NO_SCRIPT_ID_INFO);
        rt::check!(_cmp, v8_fatal, c"scriptIdInStack[i] != v8::Message::kNoScriptIdInfo");
        check_eq!(
            *(SCRIPT_ID_IN_STACK.p() as *mut i32).offset(i as isize),
            Script::script_id(Local::<Script>::arrow(&raw const script)),
            c"scriptIdInStack[i] == script->ScriptId()"
        );
    }
}

pub static REGISTER_TEST_SCRIPT_ID_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_script_id_in_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_SCRIPT_ID_IN_STACK_TRACE.p(),
        Some(test_script_id_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"ScriptIdInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SCRIPT_ID_IN_STACK_TRACE.p());
}

pub static CURRENT_SCRIPT_ID: rt::Global<i32> = rt::Global::new(-1);

pub unsafe fn analyze_current_script_id_in_stack(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    *CURRENT_SCRIPT_ID.p() = StackTrace::current_script_id(FunctionCallbackInfo::<Value>::get_isolate(info));
}

pub unsafe fn test_current_script_id_id() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeCurrentScriptIdInStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_current_script_id_in_stack),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 =
        c"\n    function foo() {\n      AnalyzeCurrentScriptIdInStack();\n    }\n    foo();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"test".as_ptr(), false);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    check_eq!(
        *CURRENT_SCRIPT_ID.p(),
        Script::script_id(Local::<Script>::arrow(&raw const script)),
        c"currentScriptId == script->ScriptId()"
    );
    // When nothing is on the stack, we should get the default response.
    let _cmp = cmp_eq_impl_i32(Message::NO_SCRIPT_ID_INFO, StackTrace::current_script_id(CcTest::isolate()));
    rt::check!(_cmp, v8_fatal, c"v8::Message::kNoScriptIdInfo == v8::StackTrace::CurrentScriptId(CcTest::isolate())");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_ID_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_id_id() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_ID_ID.p(),
        Some(test_current_script_id_id),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptId_Id".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_ID_ID.p());
}

pub static EXPECTED_FRAMES: rt::Global<vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>> =
    rt::Global::zeroed();

pub unsafe fn start_expected_frames() {
    rt::at_exit!(EXPECTED_FRAMES.p());
}

pub unsafe fn capture_stack_ids_and_contexts(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let mut frame_limit: i32 = 10;
    // Was a frame limit specified in script?
    if FunctionCallbackInfo::<Value>::length(info) == 1 {
        frame_limit = Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            context,
        ));
    }
    check_le_2!(frame_limit, 10, c"frame_limit <= 10");
    rt::scoped!(vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>, results = vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n(10));
    let result_span = StackTrace::current_script_ids_and_contexts(
        isolate,
        <span<ScriptIdAndContext>>::with_first(
            vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::data_mut(&raw mut results),
            frame_limit as usize,
        ),
    );
    check_eq_3!(
        result_span.size(),
        vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::size(EXPECTED_FRAMES.p()),
        c"result_span.size() == expectedFrames.size()"
    );
    for i in 0..result_span.size() {
        check_eq!(
            (*result_span.index(i)).id,
            (*vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::index_mut(EXPECTED_FRAMES.p(), i)).id,
            c"result_span[i].id == expectedFrames[i].id"
        );
        let _cmp = cmp_eq_impl_local::<Context, Context>(
            &raw const (*result_span.index(i)).context,
            &raw const (*vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::index_mut(
                EXPECTED_FRAMES.p(),
                i,
            ))
            .context,
        );
        rt::check!(_cmp, v8_fatal, c"result_span[i].context == expectedFrames[i].context");
    }
}

/// Verify that `current_script_ids_and_contexts` will follow an `eval`to the script
/// id that initiated the `eval`.
pub unsafe fn test_current_script_ids_and_contexts_follows_eval() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function test() { eval('CaptureStack()'); } test();".as_ptr();
    let script = compile_with_origin_str_str(source, c"origin_script".as_ptr(), false);
    // 0: The eval function which calls CaptureStack
    // 1: The test() function
    // 2: The top-level function
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_move(
        EXPECTED_FRAMES.p(),
        &mut rt::scoped(vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n_and_x(
            3,
            &ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) },
        ))
        .0,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_follows_eval() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_EVAL.p(),
        Some(test_current_script_ids_and_contexts_follows_eval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FollowsEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_EVAL.p());
}

/// Verify that `current_script_ids_and_contexts` will follow the `new Function`
/// constructor back to the script id that initiated the creation.
pub unsafe fn test_current_script_ids_and_contexts_follows_new_function() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 =
        c"function test() {  var dynamicFn = new Function('CaptureStack()');  dynamicFn();} test();".as_ptr();
    let script = compile_with_origin_str_str(source, c"origin_script_new_fn".as_ptr(), false);
    // 0: The dynamic function which calls CaptureStack
    // 1: The test() function
    // 2: The top-level function
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_move(
        EXPECTED_FRAMES.p(),
        &mut rt::scoped(vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n_and_x(
            3,
            &ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) },
        ))
        .0,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NEW_FUNCTION: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_follows_new_function() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NEW_FUNCTION.p(),
        Some(test_current_script_ids_and_contexts_follows_new_function),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FollowsNewFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NEW_FUNCTION.p());
}

/// Verify that `current_script_ids_and_contexts` will follow an `eval`to the script
/// id that initiated the `eval`, even through nested evals.
pub unsafe fn test_current_script_ids_and_contexts_follows_nested_eval() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 =
        c"\n    function test() {\n      eval(\"eval(\\\"CaptureStack();\\\")\");\n    }\n    test();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"origin_script".as_ptr(), false);
    // The stack should have 2 eval frames and a test() frame.
    // All should point back to the original script ID.
    // 0: Outer eval
    // 1: Inner eval
    // 2: Test function
    // 3: Top-level function
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_move(
        EXPECTED_FRAMES.p(),
        &mut rt::scoped(vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n_and_x(
            4,
            &ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) },
        ))
        .0,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NESTED_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_follows_nested_eval() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NESTED_EVAL.p(),
        Some(test_current_script_ids_and_contexts_follows_nested_eval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FollowsNestedEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NESTED_EVAL.p());
}

/// Verify that stacks with multiple contexts show up appropriately.
pub unsafe fn test_current_script_ids_and_contexts_cross_context_scripting() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context_a =
            LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    rt::object!(
        context_b =
            LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    // Give the contexts a shared security token.
    let shared_token = v8_str(c"https://example.com".as_ptr());
    Context::set_security_token(LocalContext::arrow(context_a), Local::<Value>::from_local(shared_token));
    Context::set_security_token(LocalContext::arrow(context_b), Local::<Value>::from_local(shared_token));
    // Define a method in the first context, that will later be called from the
    // second.
    let actor_function: Local<Function>;
    let script_a_id: i32;
    {
        rt::object!(context_scope = ContextScope::construct(LocalContext::local(context_a)));
        let source_a: *const i8 = c"function publicMethod() { CaptureStack(); }".as_ptr();
        let script_a = compile_with_origin_str_str(source_a, c"script_a".as_ptr(), false);
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script_a),
            LocalContext::local(context_a),
        ));
        script_a_id =
            UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(
                Local::<Script>::arrow(&raw const script_a),
            )));
        actor_function = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context_a))),
            LocalContext::local(context_a),
            Local::<Value>::from_local(v8_str(c"publicMethod".as_ptr())),
        ))
        .as_function();
    }
    // The second context's script, which calls into the first.
    let script_b_id: i32;
    {
        rt::object!(context_scope = ContextScope::construct(LocalContext::local(context_b)));
        // Inject actor into B
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context_b))),
            LocalContext::local(context_b),
            Local::<Value>::from_local(v8_str(c"publicMethod".as_ptr())),
            Local::<Value>::from_local_function(actor_function),
        ));
        // Wrap the call in a function to ensure a visible stack frame in Context B
        let source_b: *const i8 = c"function foo() { publicMethod.call(globalThis); } foo();".as_ptr();
        let script_b = compile_with_origin_str_str(source_b, c"script_b".as_ptr(), false);
        // frame 0: context a: publicMethod()
        // frame 1: context b: foo()
        // frame 2: context b: top-level
        script_b_id =
            UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(
                Local::<Script>::arrow(&raw const script_b),
            )));
        vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_initializer_list(
            EXPECTED_FRAMES.p(),
            initializer_list::of(&[
                ScriptIdAndContext { id: script_a_id, context: LocalContext::local(context_a) },
                ScriptIdAndContext { id: script_b_id, context: LocalContext::local(context_b) },
                ScriptIdAndContext { id: script_b_id, context: LocalContext::local(context_b) },
            ]),
        );
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script_b),
            LocalContext::local(context_b),
        ));
    }
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_CROSS_CONTEXT_SCRIPTING: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_cross_context_scripting() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_CROSS_CONTEXT_SCRIPTING.p(),
        Some(test_current_script_ids_and_contexts_cross_context_scripting),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_CrossContextScripting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_CROSS_CONTEXT_SCRIPTING.p());
}

/// Ensure that the stack walk honors the provided frame limit.
pub unsafe fn test_current_script_ids_and_contexts_frame_limit() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"\n    function a() { b(); }\n    function b() { c(); }\n    function c() { d(); }\n    function d() { CaptureStack(3); }  // frame limit 3 set here.\n    a();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"limit_test".as_ptr(), false);
    // Even though the stack is ~5 frames deep (d, c, b, a, global),
    // we specifically requested a limit of 3.
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_move(
        EXPECTED_FRAMES.p(),
        &mut rt::scoped(vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n_and_x(
            3,
            &ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) },
        ))
        .0,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FRAME_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_frame_limit() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FRAME_LIMIT.p(),
        Some(test_current_script_ids_and_contexts_frame_limit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FrameLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FRAME_LIMIT.p());
}

pub unsafe fn test_current_script_ids_and_contexts_zero_limit() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_initializer_list(
        EXPECTED_FRAMES.p(),
        initializer_list::<ScriptIdAndContext>::new(),
    );
    // This should not crash and should return a span of size 0
    compile_run_str(c"CaptureStack(0);".as_ptr());
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_ZERO_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_zero_limit() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_ZERO_LIMIT.p(),
        Some(test_current_script_ids_and_contexts_zero_limit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_ZeroLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_ZERO_LIMIT.p());
}

pub unsafe fn test_current_script_ids_and_contexts_skips_builtins() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function userFunc() { CaptureStack(); } [1].forEach(userFunc);".as_ptr();
    let script = compile_with_origin_str_str(source, c"builtin_test".as_ptr(), false);
    // The full stack should look like:
    // [userFunc (JS), forEach (Builtin), top-level (JS)]
    // However, we should skip over the forEach builtin.
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_move(
        EXPECTED_FRAMES.p(),
        &mut rt::scoped(vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n_and_x(
            2,
            &ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) },
        ))
        .0,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_SKIPS_BUILTINS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_skips_builtins() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_SKIPS_BUILTINS.p(),
        Some(test_current_script_ids_and_contexts_skips_builtins),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_SkipsBuiltins".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_SKIPS_BUILTINS.p());
}

pub unsafe fn test_current_script_ids_and_contexts_bound_function() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"\n    function target() { CaptureStack(); }\n    const bound = target.bind(null);\n    function caller() { bound(); }\n    caller();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"bound_test".as_ptr(), false);
    // Should see: target, caller, global script.
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::assign_move(
        EXPECTED_FRAMES.p(),
        &mut rt::scoped(vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n_and_x(
            3,
            &ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) },
        ))
        .0,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_BOUND_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_bound_function() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_BOUND_FUNCTION.p(),
        Some(test_current_script_ids_and_contexts_bound_function),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_BoundFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_BOUND_FUNCTION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentScriptData {
    pub id: i32,
    pub function: Global<Function>,
    pub context: Global<Context>,
}

impl PersistentScriptData {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).id = (*other).id;
        Global::<Function>::construct_move(&raw mut (*this).function, &raw mut (*other).function);
        Global::<Context>::construct_move(&raw mut (*this).context, &raw mut (*other).context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<Context>::destroy(&raw mut (*this).context);
        Global::<Function>::destroy(&raw mut (*this).function);
    }
}

rt::forward!(PersistentScriptData as ConstructMove<*mut PersistentScriptData, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(PersistentScriptData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for PersistentScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentScriptData) { PersistentScriptData::destroy(this) }
}

pub static CAPTURED_FRAMES_SCRIPT_DATA: rt::Global<vector<PersistentScriptData, allocator<PersistentScriptData>>> =
    rt::Global::zeroed();

pub unsafe fn start_captured_frames_script_data() {
    rt::at_exit!(CAPTURED_FRAMES_SCRIPT_DATA.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedFramesScope {
    pub _empty: u8,
}

impl CapturedFramesScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::clear_2(CAPTURED_FRAMES_SCRIPT_DATA.p());
    }
}

impl rt::Destroy for CapturedFramesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CapturedFramesScope) { CapturedFramesScope::destroy(this) }
}

pub unsafe fn capture_script_data(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let mut frame_limit: i32 = 10;
    // Was a frame limit specified in script?
    if FunctionCallbackInfo::<Value>::length(info) == 1 {
        frame_limit = Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            context,
        ));
    }
    check_le_2!(frame_limit, 10, c"frame_limit <= 10");
    rt::scoped!(vector<StackTraceScriptData, allocator<StackTraceScriptData>>, results = vector::<StackTraceScriptData, allocator<StackTraceScriptData>>::with_n(10));
    let result_span = StackTrace::current_script_data(
        isolate,
        <span<StackTraceScriptData>>::with_first(
            vector::<StackTraceScriptData, allocator<StackTraceScriptData>>::data_mut(&raw mut results),
            frame_limit as usize,
        ),
    );
    vector::<PersistentScriptData, allocator<PersistentScriptData>>::clear_2(CAPTURED_FRAMES_SCRIPT_DATA.p());
    for i in 0..result_span.size() {
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::push_back_move_2(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            &mut rt::scoped(PersistentScriptData {
                id: (*result_span.index(i)).id,
                function: Global::<Function>::with_isolate(isolate, (*result_span.index(i)).function),
                context: Global::<Context>::with_isolate(isolate, (*result_span.index(i)).context),
            })
            .0,
        );
    }
}

/// Verify that `current_script_data` will follow an `eval`to the script
/// id that initiated the `eval`.
pub unsafe fn test_current_script_data_follows_eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function test() { eval('CaptureStack()'); } function main() { test(); } main();".as_ptr();
    let script = compile_with_origin_str_str(source, c"origin_script".as_ptr(), false);
    // 0: The eval function which calls CaptureStack
    // 1: The test() function
    // 2: The main() function
    // 3: The top-level function
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let test_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"test".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        4,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const test_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == test_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            2,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_follows_eval() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_EVAL.p(),
        Some(test_current_script_data_follows_eval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FollowsEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_EVAL.p());
}

/// Verify that `current_script_data` will follow the `new Function`
/// constructor back to the script id that initiated the creation.
pub unsafe fn test_current_script_data_follows_new_function() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function test() {  var dynamicFn = new Function('CaptureStack()');  dynamicFn();} function main() { test(); } main();".as_ptr();
    let script = compile_with_origin_str_str(source, c"origin_script_new_fn".as_ptr(), false);
    // 0: The dynamic function which calls CaptureStack
    // 1: The test() function
    // 2: The main() function
    // 3: The top-level function
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let test_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"test".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        4,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const test_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == test_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            2,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NEW_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_follows_new_function() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NEW_FUNCTION.p(),
        Some(test_current_script_data_follows_new_function),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FollowsNewFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NEW_FUNCTION.p());
}

/// Verify that `current_script_data` will follow an `eval`to the script
/// id that initiated the `eval`, even through nested evals.
pub unsafe fn test_current_script_data_follows_nested_eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"\n    function test() {\n      eval(\"eval(\\\"CaptureStack();\\\")\");\n    }\n    function main() { test(); }\n    main();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"origin_script".as_ptr(), false);
    // The stack should have 2 eval frames and a test() frame.
    // All should point back to the original script ID.
    // 0: Outer eval
    // 1: Inner eval
    // 2: Test function
    // 3: Main function
    // 4: Top-level function
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let test_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"test".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        5,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 5");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            2,
        ))
        .function,
        &raw const test_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == test_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            3,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[3].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NESTED_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_follows_nested_eval() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NESTED_EVAL.p(),
        Some(test_current_script_data_follows_nested_eval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FollowsNestedEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NESTED_EVAL.p());
}

/// Verify that stacks with multiple contexts show up appropriately.
pub unsafe fn test_current_script_data_cross_context_scripting() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context_a =
            LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    rt::object!(
        context_b =
            LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    // Give the contexts a shared security token.
    let shared_token = v8_str(c"https://example.com".as_ptr());
    Context::set_security_token(LocalContext::arrow(context_a), Local::<Value>::from_local(shared_token));
    Context::set_security_token(LocalContext::arrow(context_b), Local::<Value>::from_local(shared_token));
    // Define a method in the first context, that will later be called from the
    // second.
    let actor_function: Local<Function>;
    let script_a_id: i32;
    {
        rt::object!(context_scope = ContextScope::construct(LocalContext::local(context_a)));
        let source_a: *const i8 = c"function publicMethod() { CaptureStack(); }".as_ptr();
        let script_a = compile_with_origin_str_str(source_a, c"script_a".as_ptr(), false);
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script_a),
            LocalContext::local(context_a),
        ));
        script_a_id =
            UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(
                Local::<Script>::arrow(&raw const script_a),
            )));
        actor_function = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context_a))),
            LocalContext::local(context_a),
            Local::<Value>::from_local(v8_str(c"publicMethod".as_ptr())),
        ))
        .as_function();
    }
    // The second context's script, which calls into the first.
    let script_b_id: i32;
    {
        rt::object!(context_scope = ContextScope::construct(LocalContext::local(context_b)));
        // Inject actor into B
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context_b))),
            LocalContext::local(context_b),
            Local::<Value>::from_local(v8_str(c"publicMethod".as_ptr())),
            Local::<Value>::from_local_function(actor_function),
        ));
        // Wrap the call in a function to ensure a visible stack frame in Context B
        let source_b: *const i8 = c"function foo() { publicMethod.call(globalThis); } foo();".as_ptr();
        let script_b = compile_with_origin_str_str(source_b, c"script_b".as_ptr(), false);
        // frame 0: context a: publicMethod()
        // frame 1: context b: foo()
        // frame 2: context b: top-level
        script_b_id =
            UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(
                Local::<Script>::arrow(&raw const script_b),
            )));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script_b),
            LocalContext::local(context_b),
        ));
        let foo_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context_b))),
            LocalContext::local(context_b),
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
        ))
        .as_function();
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
            3,
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 3");
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                0
            ))
            .id,
            script_a_id,
            c"capturedFramesScriptData[0].id == script_a_id"
        );
        let _cmp = cmp_eq_impl_global::<Function>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                0,
            ))
            .function,
            &raw const actor_function,
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == actor_function");
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                0,
            ))
            .context,
            &LocalContext::local(context_a),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].context == context_a.local()");
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                1
            ))
            .id,
            script_b_id,
            c"capturedFramesScriptData[1].id == script_b_id"
        );
        let _cmp = cmp_eq_impl_global::<Function>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                1,
            ))
            .function,
            &raw const foo_func,
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == foo_func");
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                1,
            ))
            .context,
            &LocalContext::local(context_b),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].context == context_b.local()");
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                2
            ))
            .id,
            script_b_id,
            c"capturedFramesScriptData[2].id == script_b_id"
        );
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                2
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[2].function.IsEmpty()"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                2,
            ))
            .context,
            &LocalContext::local(context_b),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].context == context_b.local()");
    }
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_CROSS_CONTEXT_SCRIPTING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_cross_context_scripting() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_CROSS_CONTEXT_SCRIPTING.p(),
        Some(test_current_script_data_cross_context_scripting),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_CrossContextScripting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_CROSS_CONTEXT_SCRIPTING.p());
}

/// Ensure that the stack walk honors the provided frame limit.
pub unsafe fn test_current_script_data_frame_limit() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"\n    function a() { b(); }\n    function b() { c(); }\n    function c() { d(); }\n    function d() { CaptureStack(3); }  // frame limit 3 set here.\n    a();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"limit_test".as_ptr(), false);
    // Even though the stack is ~5 frames deep (d, c, b, a, global),
    // we specifically requested a limit of 3.
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let b_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"b".as_ptr())),
    ))
    .as_function();
    let c_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"c".as_ptr())),
    ))
    .as_function();
    let d_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"d".as_ptr())),
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        3,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .function,
        &raw const d_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == d_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const c_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == c_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            2,
        ))
        .function,
        &raw const b_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == b_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FRAME_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_frame_limit() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_FRAME_LIMIT.p(),
        Some(test_current_script_data_frame_limit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FrameLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FRAME_LIMIT.p());
}

pub unsafe fn test_current_script_data_zero_limit() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    // This should not crash and should return a span of size 0
    compile_run_str(c"CaptureStack(0);".as_ptr());
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        0,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 0");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_ZERO_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_zero_limit() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_ZERO_LIMIT.p(),
        Some(test_current_script_data_zero_limit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_ZeroLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_ZERO_LIMIT.p());
}

pub unsafe fn test_current_script_data_skips_builtins() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 =
        c"function userFunc() { CaptureStack(); } function main() { [1].forEach(userFunc); } main();".as_ptr();
    let script = compile_with_origin_str_str(source, c"builtin_test".as_ptr(), false);
    // The full stack should look like:
    // [userFunc (JS), forEach (Builtin), main (JS), top-level (JS)]
    // However, we should skip over the forEach builtin.
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let user_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"userFunc".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        3,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .function,
        &raw const user_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == user_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_SKIPS_BUILTINS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_skips_builtins() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_SKIPS_BUILTINS.p(),
        Some(test_current_script_data_skips_builtins),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_SkipsBuiltins".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_SKIPS_BUILTINS.p());
}

pub unsafe fn test_current_script_data_bound_function() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"\n    function target() { CaptureStack(); }\n    const bound = target.bind(null);\n    function caller() { bound(); }\n    function main() { caller(); }\n    main();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"bound_test".as_ptr(), false);
    // Should see: target, caller, main, global script.
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let target_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"target".as_ptr())),
    ))
    .as_function();
    let caller_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"caller".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        4,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .function,
        &raw const target_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == target_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const caller_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == caller_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            2,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_BOUND_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_bound_function() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_BOUND_FUNCTION.p(),
        Some(test_current_script_data_bound_function),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_BoundFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_BOUND_FUNCTION.p());
}

pub unsafe fn test_current_script_data_regexp() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function replacer() { CaptureStack(); return 'A'; } function main() { 'abc'.replace(/a/, replacer); } main();".as_ptr();
    let script = compile_with_origin_str_str(source, c"regexp_test".as_ptr(), false);
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let replacer_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"replacer".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    // Expected stack: replacer, [RegExp Builtin], main, top-level
    // RegExp builtin should be skipped.
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        3,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .function,
        &raw const replacer_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == replacer_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_REGEXP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_regexp() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_REGEXP.p(),
        Some(test_current_script_data_regexp),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_RegExp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_REGEXP.p());
}

pub unsafe fn test_current_script_data_wasm() {
    // Exit early if we don't have executable memory.
    if V8_FLAGS.jitless.to_bool() {
        return;
    }
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(scope = rt::room!(CapturedFramesScope));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    // Wasm module that calls back to JS.
    // (module (import "m" "f" (func $f)) (func (export "g") (call $f)))
    let source: *const i8 = c"\n    function userFunc() { CaptureStack(); }\n    const bytes = new Uint8Array([\n      0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,\n      0x01, 0x04, 0x01, 0x60, 0x00, 0x00,\n      0x02, 0x07, 0x01, 0x01, 0x6d, 0x01, 0x66, 0x00, 0x00,\n      0x03, 0x02, 0x01, 0x00,\n      0x07, 0x05, 0x01, 0x01, 0x67, 0x00, 0x01,\n      0x0a, 0x06, 0x01, 0x04, 0x00, 0x10, 0x00, 0x0b\n    ]);\n    const module = new WebAssembly.Module(bytes);\n    const instance = new WebAssembly.Instance(module, {m: {f: userFunc}});\n    function main() { instance.exports.g(); }\n    main();\n  ".as_ptr();
    let script = compile_with_origin_str_str(source, c"wasm_test".as_ptr(), false);
    let expected_id =
        UnboundScript::script_id(Local::<UnboundScript>::arrow(&Script::get_unbound_script(Local::<Script>::arrow(
            &raw const script,
        ))));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(context),
    ));
    let user_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"userFunc".as_ptr())),
    ))
    .as_function();
    let main_func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"main".as_ptr())),
    ))
    .as_function();
    // Expected stack: userFunc, [Wasm Frame], main, top-level
    // Wasm frame should be skipped because it's not JavaScript.
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        3,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()) {
        check_eq!(
            (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp = cmp_eq_impl_global::<Context>(
            &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i,
            ))
            .context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
                CAPTURED_FRAMES_SCRIPT_DATA.p(),
                i
            ))
            .function
            .base
            .base
            .is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .function,
        &raw const user_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == user_func");
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            1,
        ))
        .function,
        &raw const main_func,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_WASM: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_wasm() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_WASM.p(),
        Some(test_current_script_data_wasm),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_Wasm".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_WASM.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicScriptCompiledEvent {
    pub context: Global<Context>,
    pub script_id: i32,
}

impl DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        Global::<Context>::construct_move(&raw mut (*this).context, &raw mut (*other).context);
        (*this).script_id = (*other).script_id;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Global::<Context>::destroy(&raw mut (*this).context); }
}

rt::forward!(DynamicScriptCompiledEvent as ConstructMove<*mut DynamicScriptCompiledEvent, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(DynamicScriptCompiledEvent as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for DynamicScriptCompiledEvent {
    #[inline(always)]
    unsafe fn destroy(this: *mut DynamicScriptCompiledEvent) { DynamicScriptCompiledEvent::destroy(this) }
}

pub static DYNAMIC_SCRIPT_COMPILED_EVENTS: rt::Global<
    vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>,
> = rt::Global::zeroed();

pub unsafe fn start_dynamic_script_compiled_events() {
    rt::at_exit!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p());
}

pub unsafe fn record_dynamic_script_compiled(context: Local<Context>, script_id: i32) {
    vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::push_back_move_2(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        &mut rt::scoped(DynamicScriptCompiledEvent {
            context: Global::<Context>::with_isolate(CcTest::isolate(), context),
            script_id,
        })
        .0,
    );
}

pub unsafe fn record_dynamic_script_compiled_plain(p0: usize, p1: i32) {
    record_dynamic_script_compiled(rt::same_bytes(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicScriptCallbackScope {
    pub isolate: *mut Isolate,
}

impl DynamicScriptCallbackScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate };
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::clear_2(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        );
        Isolate::set_dynamic_script_compiled_from_embedder_callback(
            this.isolate,
            Some(record_dynamic_script_compiled_plain),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_dynamic_script_compiled_from_embedder_callback((*this).isolate, None);
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::clear_2(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        );
    }
}

impl rt::Destroy for DynamicScriptCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DynamicScriptCallbackScope) { DynamicScriptCallbackScope::destroy(this) }
}

pub unsafe fn test_current_script_data_dynamic_script_compiled_from_embedder_eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(captured_frames_scope = rt::room!(CapturedFramesScope));
    let _callback_scope = rt::scoped(DynamicScriptCallbackScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let eval_fn = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"eval".as_ptr())),
    ))
    .as_function();
    let mut arg = Local::<Value>::from_local(v8_str(c"CaptureStack()".as_ptr()));
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const eval_fn),
        LocalContext::local(context),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(context))),
        1,
        &raw mut arg,
    ));
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::size(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        ),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = cmp_eq_impl_global::<Context>(
        &raw const (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
            0,
        ))
        .context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents[0].context == context.local()");
    let script_id = (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        0,
    ))
    .script_id;
    let _cmp = cmp_ne_impl_3(script_id, UnboundScript::NO_SCRIPT_ID);
    rt::check!(_cmp, v8_fatal, c"script_id != v8::UnboundScript::kNoScriptId");
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 1");
    check_eq!(
        (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0
        ))
        .id,
        script_id,
        c"capturedFramesScriptData[0].id == script_id"
    );
    let _cmp = cmp_eq_impl_global::<Context>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].context == context.local()");
    check!(
        !(*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0
        ))
        .function
        .base
        .base
        .is_empty(),
        c"!capturedFramesScriptData[0].function.IsEmpty()"
    );
    // When eval is called from a normal JS script with a JS caller on the stack,
    // DynamicScriptCompiledFromEmbedderCallback should not be called.
    vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::clear_2(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
    );
    compile_run_str(c"(0, eval)('CaptureStack()');".as_ptr());
    check!(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::empty(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p()
        ),
        c"dynamicScriptCompiledEvents.empty()"
    );
    // A subsequent embedder call with the same source string must not hit the
    // compilation cache and must trigger the callback with a fresh script ID.
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const eval_fn),
        LocalContext::local(context),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(context))),
        1,
        &raw mut arg,
    ));
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::size(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        ),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents.size() == 1");
    check_ne!(
        (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
            0
        ))
        .script_id,
        script_id,
        c"dynamicScriptCompiledEvents[0].script_id != script_id"
    );
    check_eq!(
        (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0
        ))
        .id,
        (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
            0
        ))
        .script_id,
        c"capturedFramesScriptData[0].id == dynamicScriptCompiledEvents[0].script_id"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_EVAL: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_dynamic_script_compiled_from_embedder_eval() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_EVAL.p(),
        Some(test_current_script_data_dynamic_script_compiled_from_embedder_eval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_EVAL.p());
}

pub unsafe fn test_current_script_data_dynamic_script_compiled_from_embedder_function_constructor() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(captured_frames_scope = rt::room!(CapturedFramesScope));
    let _callback_scope = rt::scoped(DynamicScriptCallbackScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let func_ctor = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"Function".as_ptr())),
    ))
    .as_function();
    let mut arg = Local::<Value>::from_local(v8_str(c"CaptureStack()".as_ptr()));
    let created_fn = MaybeLocal::<Value>::to_local_checked(&mut Object::call_as_constructor(
        Local::<Function>::arrow(&raw const func_ctor) as *mut Object,
        LocalContext::local(context),
        1,
        &raw mut arg,
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::size(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        ),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = cmp_eq_impl_global::<Context>(
        &raw const (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
            0,
        ))
        .context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents[0].context == context.local()");
    let script_id = (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        0,
    ))
    .script_id;
    let _cmp = cmp_ne_impl_3(script_id, UnboundScript::NO_SCRIPT_ID);
    rt::check!(_cmp, v8_fatal, c"script_id != v8::UnboundScript::kNoScriptId");
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const created_fn),
        LocalContext::local(context),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(context))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::size(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        ),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::size(CAPTURED_FRAMES_SCRIPT_DATA.p()),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData.size() == 1");
    check_eq!(
        (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0
        ))
        .id,
        script_id,
        c"capturedFramesScriptData[0].id == script_id"
    );
    let _cmp = cmp_eq_impl_global::<Function>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .function,
        &raw const created_fn,
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == created_fn");
    let _cmp = cmp_eq_impl_global::<Context>(
        &raw const (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0,
        ))
        .context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].context == context.local()");
    // When Function constructor is called from a normal JS script with a JS
    // caller on the stack, DynamicScriptCompiledFromEmbedderCallback should not
    // be called.
    vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::clear_2(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
    );
    compile_run_str(c"new Function('CaptureStack()')();".as_ptr());
    check!(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::empty(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p()
        ),
        c"dynamicScriptCompiledEvents.empty()"
    );
    // A subsequent embedder call with the same source string must not hit the
    // compilation cache and must trigger the callback with a fresh script ID.
    let created_fn2 = MaybeLocal::<Value>::to_local_checked(&mut Object::call_as_constructor(
        Local::<Function>::arrow(&raw const func_ctor) as *mut Object,
        LocalContext::local(context),
        1,
        &raw mut arg,
    ))
    .as_function();
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::size(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
        ),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents.size() == 1");
    check_ne!(
        (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
            0
        ))
        .script_id,
        script_id,
        c"dynamicScriptCompiledEvents[0].script_id != script_id"
    );
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const created_fn2),
        LocalContext::local(context),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(context))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    check_eq!(
        (*vector::<PersistentScriptData, allocator<PersistentScriptData>>::index_mut(
            CAPTURED_FRAMES_SCRIPT_DATA.p(),
            0
        ))
        .id,
        (*vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::index_mut(
            DYNAMIC_SCRIPT_COMPILED_EVENTS.p(),
            0
        ))
        .script_id,
        c"capturedFramesScriptData[0].id == dynamicScriptCompiledEvents[0].script_id"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_FUNCTION_CONSTRUCTOR: rt::Global<
    CcTest,
> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_dynamic_script_compiled_from_embedder_function_constructor() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_FUNCTION_CONSTRUCTOR.p(),
        Some(test_current_script_data_dynamic_script_compiled_from_embedder_function_constructor),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_FUNCTION_CONSTRUCTOR.p());
}

pub unsafe fn analyze_stack_of_inline_script_with_source_url(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let stack_trace =
        StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 10, StackTrace::DETAILED);
    check_eq!(
        4,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"4 == stackTrace->GetFrameCount()"
    );
    let url = v8_str(c"source_url".as_ptr());
    for i in 0..3i32 {
        let name = StackFrame::get_script_name_or_source_url(Local::<StackFrame>::arrow(&StackTrace::get_frame(
            Local::<StackTrace>::arrow(&raw const stack_trace),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            i as u32,
        )));
        check!(!name.base.base.is_empty(), c"!name.IsEmpty()");
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<String>::arrow(&raw const url) as *const Value,
                Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
                Local::<Value>::from_local(name)
            )),
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn test_inline_script_with_source_url_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackOfInlineScriptWithSourceURL".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_stack_of_inline_script_with_source_url),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfInlineScriptWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\nouter()\n%s".as_ptr();
    rt::local!(code, array<i8, 1024>);
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//# sourceURL=source_url".as_ptr()),
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_with_origin_str_with_line_number(
            array::<i8, 1024>::data_mut(code),
            c"url".as_ptr(),
            0,
            1
        ))),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 1)->IsUndefined()"
    );
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//@ sourceURL=source_url".as_ptr()),
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_with_origin_str_with_line_number(
            array::<i8, 1024>::data_mut(code),
            c"url".as_ptr(),
            0,
            1
        ))),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 1)->IsUndefined()"
    );
}

pub static REGISTER_TEST_INLINE_SCRIPT_WITH_SOURCE_URL_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inline_script_with_source_url_in_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_INLINE_SCRIPT_WITH_SOURCE_URL_IN_STACK_TRACE.p(),
        Some(test_inline_script_with_source_url_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"InlineScriptWithSourceURLInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINE_SCRIPT_WITH_SOURCE_URL_IN_STACK_TRACE.p());
}

pub unsafe fn analyze_stack_of_dynamic_script_with_source_url(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let stack_trace =
        StackTrace::current_stack_trace(FunctionCallbackInfo::<Value>::get_isolate(info), 10, StackTrace::DETAILED);
    check_eq!(
        4,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)),
        c"4 == stackTrace->GetFrameCount()"
    );
    let url = v8_str(c"source_url".as_ptr());
    for i in 0..3i32 {
        let name = StackFrame::get_script_name_or_source_url(Local::<StackFrame>::arrow(&StackTrace::get_frame(
            Local::<StackTrace>::arrow(&raw const stack_trace),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            i as u32,
        )));
        check!(!name.base.base.is_empty(), c"!name.IsEmpty()");
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<String>::arrow(&raw const url) as *const Value,
                Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
                Local::<Value>::from_local(name)
            )),
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn test_dynamic_with_source_url_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackOfDynamicScriptWithSourceURL".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_stack_of_dynamic_script_with_source_url),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfDynamicScriptWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\nouter()\n%s".as_ptr();
    rt::local!(code, array<i8, 1024>);
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//# sourceURL=source_url".as_ptr()),
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_with_origin_str_with_line_number(
            array::<i8, 1024>::data_mut(code),
            c"url".as_ptr(),
            0,
            0
        ))),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 0)->IsUndefined()"
    );
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//@ sourceURL=source_url".as_ptr()),
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_with_origin_str_with_line_number(
            array::<i8, 1024>::data_mut(code),
            c"url".as_ptr(),
            0,
            0
        ))),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 0)->IsUndefined()"
    );
}

pub static REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_with_source_url_in_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE.p(),
        Some(test_dynamic_with_source_url_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"DynamicWithSourceURLInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE.p());
}

pub unsafe fn test_dynamic_with_source_url_in_stack_trace_string() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let source: *const i8 =
        c"function outer() {\n  function foo() {\n    FAIL.FAIL;\n  }\n  foo();\n}\nouter()\n%s".as_ptr();
    rt::local!(code, array<i8, 1024>);
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(code),
        source,
        rt::va!(c"//# sourceURL=source_url".as_ptr()),
    );
    rt::object!(try_catch = TryCatch::construct(LocalContext::isolate(context)));
    compile_run_with_origin_str_with_line_number(array::<i8, 1024>::data_mut(code), rt::EMPTY.as_ptr(), 0, 0);
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    rt::object!(
        stack = Utf8Value::construct(
            LocalContext::isolate(context),
            MaybeLocal::<Value>::to_local_checked(&mut TryCatch::stack_trace(try_catch, LocalContext::local(context)))
        )
    );
    check_not_null!(
        strstr(Utf8Value::deref_mut(stack), c"at foo (source_url:3:5)".as_ptr()),
        c"(strstr(*stack, \"at foo (source_url:3:5)\")) != nullptr"
    );
}

pub static REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_with_source_url_in_stack_trace_string() {
    CcTest::construct(
        REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE_STRING.p(),
        Some(test_dynamic_with_source_url_in_stack_trace_string),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"DynamicWithSourceURLInStackTraceString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE_STRING.p());
}

pub unsafe fn test_capture_stack_trace_for_stack_overflow() {
    // We must set v8_flags.stack_size before initializing the isolate.
    FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).stack_size, 150);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    Isolate::enter(isolate);
    {
        rt::object!(
            current = LocalContext::construct_with_isolate(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::DETAILED);
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"(function f(x) { f(x+1); })(0)".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
    Isolate::exit(isolate);
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_STACK_OVERFLOW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_stack_overflow() {
    CcTest::construct(
        REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_STACK_OVERFLOW.p(),
        Some(test_capture_stack_trace_for_stack_overflow),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForStackOverflow".as_ptr(),
        true,
        false,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_STACK_OVERFLOW.p());
}

pub unsafe fn analyze_script_name_in_stack(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let name = StackTrace::current_script_name_or_source_url(FunctionCallbackInfo::<Value>::get_isolate(info));
    check!(!name.base.base.is_empty(), c"!name.IsEmpty()");
    check!(
        String::string_equals(Local::<String>::arrow(&raw const name), v8_str(c"test.js".as_ptr())),
        c"name->StringEquals(v8_str(\"test.js\"))"
    );
}

pub unsafe fn test_current_script_name_or_source_url_name() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeScriptNameInStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_script_name_in_stack),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 =
        c"\n    function foo() {\n      AnalyzeScriptNameInStack();\n    }\n    foo();\n  ".as_ptr();
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_with_origin_str(source, c"test.js".as_ptr()))),
        c"CompileRunWithOrigin(source, \"test.js\")->IsUndefined()"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_name_or_source_url_name() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_NAME.p(),
        Some(test_current_script_name_or_source_url_name),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptNameOrSourceURL_Name".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_NAME.p());
}

pub unsafe fn analyze_script_url_in_stack(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
    let name = StackTrace::current_script_name_or_source_url(FunctionCallbackInfo::<Value>::get_isolate(info));
    check!(!name.base.base.is_empty(), c"!name.IsEmpty()");
    check!(
        String::string_equals(Local::<String>::arrow(&raw const name), v8_str(c"foo.js".as_ptr())),
        c"name->StringEquals(v8_str(\"foo.js\"))"
    );
}

pub unsafe fn test_current_script_name_or_source_url_source_url() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeScriptURLInStack".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_script_url_in_stack),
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
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let source: *const i8 =
        c"\n    function foo() {\n      AnalyzeScriptURLInStack();\n    }\n    foo();\n    //# sourceURL=foo.js\n  "
            .as_ptr();
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_with_origin_str(source, rt::EMPTY.as_ptr()))),
        c"CompileRunWithOrigin(source, \"\")->IsUndefined()"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_SOURCE_URL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_name_or_source_url_source_url() {
    CcTest::construct(
        REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_SOURCE_URL.p(),
        Some(test_current_script_name_or_source_url_source_url),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptNameOrSourceURL_SourceURL".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_SOURCE_URL.p());
}
