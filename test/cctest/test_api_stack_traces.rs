// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-stack-traces.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_debug::{ScriptIdAndContext, StackFrame, StackTrace, StackTraceScriptData};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Integer, NewStringType, Number, String, Utf8Value};
use crate::include::v8_script::{NoCacheReason, ScriptCompiler, ScriptCompilerSource, UnboundScript};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::{add_string, string, strstr};
use crate::lib::vector::vector;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_le, check_ne, check_not_null, check_null, cmp_eq_impl_8, cmp_eq_impl_local_2,
    v8_fatal,
};
use crate::src::base::strings::snprintf;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, LocalContext, RegisterThreadedTest, compile_run_str, compile_run_with_origin_str,
    compile_run_with_origin_str_with_line_number, compile_with_origin_str, compile_with_origin_str_str, v8_str,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn prepare_stack_trace42(
    context: Local<Context>,
    error: Local<Value>,
    trace: Local<Array>,
) -> MaybeLocal<Value> {
    MaybeLocal::from_local_2(Number::make_i32(CcTest::isolate(), 42))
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
    let message = v8_str(c"42".p());
    isolate.throw_exception(Exception::error(message, Local::new()));
    MaybeLocal::new()
}

pub unsafe fn prepare_stack_trace_throw_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Value> {
    prepare_stack_trace_throw(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn test_isolate_prepare_stack_trace() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.set_prepare_stack_trace_callback(Some(prepare_stack_trace42_plain));
    let v = compile_run_str(c"new Error().stack".p());
    check!(v.is_number(), c"v->IsNumber()");
    check_eq!(
        Ptr::to(&mut v.as_number().int32_value(context.local())).from_just_move(),
        42,
        c"v.As<v8::Number>()->Int32Value(context.local()).FromJust() == 42"
    );
}

pub static REGISTER_ISOLATE_PREPARE_STACK_TRACE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_isolate_prepare_stack_trace() {
    REGISTER_ISOLATE_PREPARE_STACK_TRACE
        .p()
        .construct(Some(test_isolate_prepare_stack_trace), c"IsolatePrepareStackTrace".p());
}

pub static REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_prepare_stack_trace() {
    REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE.p().construct(
        Some(test_isolate_prepare_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"IsolatePrepareStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE.p());
}

pub unsafe fn test_isolate_prepare_stack_trace_throw() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.set_prepare_stack_trace_callback(Some(prepare_stack_trace_throw_plain));
    let v = compile_run_str(c"try { new Error().stack } catch (e) { e }".p());
    check!(v.is_native_error(), c"v->IsNativeError()");
    let message = Exception::create_message(isolate, v).get();
    check!(
        message.strict_equals(Local::from_local(v8_str(c"Uncaught Error: 42".p()))),
        c"message->StrictEquals(v8_str(\"Uncaught Error: 42\"))"
    );
}

pub static REGISTER_ISOLATE_PREPARE_STACK_TRACE_THROW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_isolate_prepare_stack_trace_throw() {
    REGISTER_ISOLATE_PREPARE_STACK_TRACE_THROW
        .p()
        .construct(Some(test_isolate_prepare_stack_trace_throw), c"IsolatePrepareStackTraceThrow".p());
}

pub static REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE_THROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_prepare_stack_trace_throw() {
    REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE_THROW.p().construct(
        Some(test_isolate_prepare_stack_trace_throw),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"IsolatePrepareStackTraceThrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_PREPARE_STACK_TRACE_THROW.p());
}

pub unsafe fn throw_v8_exception(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::fuzz();
    let foo = v8_str(c"foo".p());
    let message = v8_str(c"message".p());
    let error = Exception::error(foo, Local::new());
    check!(error.is_object(), c"error->IsObject()");
    let context = info.get_isolate().get_current_context();
    check!(
        Ptr::to(
            &mut Ptr::to(&mut error.as_().get(context, Local::from_local(message)))
                .to_local_checked()
                .equals(context, Local::from_local(foo))
        )
        .from_just_move(),
        c"error.As<v8::Object>() ->Get(context, message) .ToLocalChecked() ->Equals(context, foo) .FromJust()"
    );
    info.get_isolate().throw_exception(error);
    Ptr::to(&mut info.get_return_value()).set_undefined();
}

pub unsafe fn throw_v8_exception_plain(p0: *const FunctionCallbackInfo<Value>) { throw_v8_exception(Ptr::new(p0)) }

pub unsafe fn test_exception_create_message() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(context.isolate()));
    let foo_str = v8_str(c"foo".p());
    let message_str = v8_str(c"message".p());
    context.isolate().set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    let fun = FunctionTemplate::make(
        context.isolate(),
        Some(throw_v8_exception_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let global = context.arrow().global();
    check!(Ptr::to(&mut global.set(context.local(), Local::from_local(v8_str(c"throwV8Exception".p())), Local::from_local_function(Ptr::to(&mut fun.get_function(context.local())).to_local_checked()))).from_just_move(), c"global ->Set(context.local(), v8_str(\"throwV8Exception\"), fun->GetFunction(context.local()).ToLocalChecked()) .FromJust()");
    rt::object!(try_catch = TryCatch::construct(context.isolate()));
    compile_run_str(c"function f1() {\n  throwV8Exception();\n};\nf1();".p());
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    let mut error = try_catch.exception();
    check!(error.is_object(), c"error->IsObject()");
    check!(Ptr::to(&mut Ptr::to(&mut error.as_().get(context.local(), Local::from_local(message_str))).to_local_checked().equals(context.local(), Local::from_local(foo_str))).from_just_move(), c"error.As<v8::Object>() ->Get(context.local(), message_str) .ToLocalChecked() ->Equals(context.local(), foo_str) .FromJust()");
    let mut message = Exception::create_message(context.isolate(), error);
    check!(!message.base.is_empty(), c"!message.IsEmpty()");
    check_eq!(
        2,
        Ptr::to(&mut message.get_line_number(context.local())).from_just_move(),
        c"2 == message->GetLineNumber(context.local()).FromJust()"
    );
    check_eq!(
        2,
        Ptr::to(&mut message.get_start_column_with_context(context.local())).from_just_move(),
        c"2 == message->GetStartColumn(context.local()).FromJust()"
    );
    let mut stack_trace = message.get_stack_trace();
    check!(!stack_trace.base.is_empty(), c"!stackTrace.IsEmpty()");
    check_eq!(2, stack_trace.get_frame_count(), c"2 == stackTrace->GetFrameCount()");
    stack_trace = Exception::get_stack_trace(error);
    check!(!stack_trace.base.is_empty(), c"!stackTrace.IsEmpty()");
    check_eq!(2, stack_trace.get_frame_count(), c"2 == stackTrace->GetFrameCount()");
    context.isolate().set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    // Now check message location when set_capture_stack_trace_for_uncaught_exceptions
    // is false.
    try_catch.reset();
    compile_run_str(c"function f2() {\n  return throwV8Exception();\n};\nf2();".p());
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    error = try_catch.exception();
    check!(error.is_object(), c"error->IsObject()");
    check!(Ptr::to(&mut Ptr::to(&mut error.as_().get(context.local(), Local::from_local(message_str))).to_local_checked().equals(context.local(), Local::from_local(foo_str))).from_just_move(), c"error.As<v8::Object>() ->Get(context.local(), message_str) .ToLocalChecked() ->Equals(context.local(), foo_str) .FromJust()");
    message = Exception::create_message(context.isolate(), error);
    check!(!message.base.is_empty(), c"!message.IsEmpty()");
    check_eq!(
        2,
        Ptr::to(&mut message.get_line_number(context.local())).from_just_move(),
        c"2 == message->GetLineNumber(context.local()).FromJust()"
    );
    check_eq!(
        9,
        Ptr::to(&mut message.get_start_column_with_context(context.local())).from_just_move(),
        c"9 == message->GetStartColumn(context.local()).FromJust()"
    );
    // Should be empty stack trace.
    stack_trace = message.get_stack_trace();
    check!(stack_trace.base.is_empty(), c"stackTrace.IsEmpty()");
    check!(Exception::get_stack_trace(error).base.is_empty(), c"v8::Exception::GetStackTrace(error).IsEmpty()");
}

pub static REGISTER_EXCEPTION_CREATE_MESSAGE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_exception_create_message() {
    REGISTER_EXCEPTION_CREATE_MESSAGE.p().construct(Some(test_exception_create_message), c"ExceptionCreateMessage".p());
}

pub static REGISTER_TEST_EXCEPTION_CREATE_MESSAGE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_exception_create_message() {
    REGISTER_TEST_EXCEPTION_CREATE_MESSAGE.p().construct(
        Some(test_exception_create_message),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"ExceptionCreateMessage".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXCEPTION_CREATE_MESSAGE.p());
}

/// TODO(szuend): Re-enable as a threaded test once investigated and fixed.
/// THREADED_TEST(StackTrace) {
pub unsafe fn test_stack_trace() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let source = c"function foo() { FAIL.FAIL; }; foo();".p();
    let src = v8_str(source);
    let origin = v8_str(c"stack-trace-test".p());
    rt::scoped!(
        ScriptCompilerSource,
        script_source = {
            let mut t = rt::room!(ScriptOrigin);
            t.construct(Local::from_local(origin), 0, 0, false, -1, Local::new(), false, false, false, Local::new());
            ScriptCompilerSource::with_origin(src, t.p(), Ptr::null(), Ptr::null())
        }
    );
    check!(Ptr::to(&mut ScriptCompiler::compile_unbound_script(context.isolate(), script_source.p(), ScriptCompiler::NO_COMPILE_OPTIONS, NoCacheReason::NoCacheNoReason)).to_local_checked().bind_to_current_context().run(context.local()).is_empty(), c"v8::ScriptCompiler::CompileUnboundScript(context.isolate(), &script_source) .ToLocalChecked() ->BindToCurrentContext() ->Run(context.local()) .IsEmpty()");
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    rt::object!(
        stack = Utf8Value::construct(
            context.isolate(),
            Ptr::to(&mut try_catch.stack_trace(context.local())).to_local_checked()
        )
    );
    check_not_null!(
        strstr((*stack).deref_mut(), c"at foo (stack-trace-test".p()),
        c"(strstr(*stack, \"at foo (stack-trace-test\")) != nullptr"
    );
}

pub static REGISTER_TEST_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_trace() {
    REGISTER_TEST_STACK_TRACE.p().construct(
        Some(test_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"StackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_TRACE.p());
}

/// Checks that a StackFrame has certain expected values.
pub unsafe fn check_stack_frame(
    expected_script_name: Ptr<i8>,
    expected_script_source: Ptr<i8>,
    expected_script_source_mapping_url: Ptr<i8>,
    expected_func_name: Ptr<i8>,
    expected_line_number: i32,
    expected_column: i32,
    expected_source_position: i32,
    is_eval: bool,
    is_constructor: bool,
    frame: Local<StackFrame>,
) {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(func_name = Utf8Value::construct(CcTest::isolate(), Local::from_local(frame.get_function_name())));
    rt::object!(script_name = Utf8Value::construct(CcTest::isolate(), Local::from_local(frame.get_script_name())));
    rt::object!(script_source = Utf8Value::construct(CcTest::isolate(), Local::from_local(frame.get_script_source())));
    rt::object!(
        script_source_mapping_url =
            Utf8Value::construct(CcTest::isolate(), Local::from_local(frame.get_script_source_mapping_url()))
    );
    if (*script_name).deref_mut().is_null() {
        // The situation where there is no associated script, like for evals.
        check_null!(expected_script_name, c"(expected_script_name) == nullptr");
    } else {
        check_not_null!(
            strstr((*script_name).deref_mut(), expected_script_name),
            c"(strstr(*script_name, expected_script_name)) != nullptr"
        );
    }
    check_not_null!(
        strstr((*script_source).deref_mut(), expected_script_source),
        c"(strstr(*script_source, expected_script_source)) != nullptr"
    );
    if (*script_source_mapping_url).deref_mut().is_null() {
        check_null!(expected_script_source_mapping_url, c"(expected_script_source_mapping_url) == nullptr");
    } else {
        check_not_null!(expected_script_source_mapping_url, c"(expected_script_source_mapping_url) != nullptr");
        check_not_null!(
            strstr((*script_source_mapping_url).deref_mut(), expected_script_source_mapping_url),
            c"(strstr(*script_source_mapping_url, expected_script_source_mapping_url)) != nullptr"
        );
    }
    if !frame.get_function_name().base.is_empty() {
        check_not_null!(
            strstr((*func_name).deref_mut(), expected_func_name),
            c"(strstr(*func_name, expected_func_name)) != nullptr"
        );
    }
    check_eq!(expected_line_number, frame.get_line_number(), c"expected_line_number == frame->GetLineNumber()");
    check_eq!(expected_column, frame.get_column(), c"expected_column == frame->GetColumn()");
    check_eq!(is_eval, frame.is_eval(), c"is_eval == frame->IsEval()");
    check_eq!(is_constructor, frame.is_constructor(), c"is_constructor == frame->IsConstructor()");
    check_eq!(
        expected_source_position,
        frame.get_source_position(),
        c"expected_source_position == frame->GetSourcePosition()"
    );
    check!(frame.is_user_java_script(), c"frame->IsUserJavaScript()");
}

// Tests the C++ StackTrace API.

/// Test getting OVERVIEW information. Should ignore information that is not
/// script name, function name, line number, and column offset.
pub static OVERVIEW_SOURCE_EVAL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"new foo();".as_ptr()));

pub static OVERVIEW_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function bar() {\n  var y; AnalyzeStackInNativeCode(1);\n}\nfunction foo() {\n\n  bar();\n}\n//# sourceMappingURL=http://foobar.com/overview.ts\nvar x;eval('new foo();');".as_ptr()));

/// Test getting DETAILED information.
pub static DETAILED_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function bat() {AnalyzeStackInNativeCode(2);\n}\n\nfunction baz() {\n  bat();\n}\neval('new baz();');".as_ptr(),
));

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

pub unsafe fn analyze_stack_in_native_code(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let origin = c"capture-stack-trace-test".p();
    let overview_test: i32 = 1;
    let detailed_test: i32 = 2;
    let function_name: i32 = 3;
    let function_name_and_display_name: i32 = 4;
    let function_name_is_not_string: i32 = 5;
    check_eq!(info.length(), 1, c"info.Length() == 1");
    let context = info.get_isolate().get_current_context();
    let isolate = info.get_isolate();
    let test_group = Ptr::to(&mut info.index(0).int32_value(context)).from_just_move();
    if test_group == overview_test {
        let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 10, StackTrace::OVERVIEW);
        check_eq!(4, stack_trace.get_frame_count(), c"4 == stackTrace->GetFrameCount()");
        check_stack_frame(
            origin,
            *OVERVIEW_SOURCE.p(),
            c"//foobar.com/overview.ts".p(),
            c"bar".p(),
            2,
            10,
            26,
            false,
            false,
            stack_trace.get_frame(info.get_isolate(), 0),
        );
        check_stack_frame(
            origin,
            *OVERVIEW_SOURCE.p(),
            c"//foobar.com/overview.ts".p(),
            c"foo".p(),
            6,
            3,
            77,
            false,
            true,
            stack_trace.get_frame(isolate, 1),
        );
        // This is the source string inside the eval which has the call to foo.
        check_stack_frame(
            Ptr::null(),
            c"new foo();".p(),
            Ptr::null(),
            Ptr::new(rt::EMPTY.as_ptr()),
            1,
            1,
            0,
            true,
            false,
            stack_trace.get_frame(isolate, 2),
        );
        // The last frame is an anonymous function which has the initial eval call.
        check_stack_frame(
            origin,
            *OVERVIEW_SOURCE.p(),
            c"//foobar.com/overview.ts".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            9,
            7,
            143,
            false,
            false,
            stack_trace.get_frame(isolate, 3),
        );
    } else if test_group == detailed_test {
        let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 10, StackTrace::DETAILED);
        check_eq!(4, stack_trace.get_frame_count(), c"4 == stackTrace->GetFrameCount()");
        check_stack_frame(
            origin,
            *DETAILED_SOURCE.p(),
            Ptr::null(),
            c"bat".p(),
            4,
            22,
            16,
            false,
            false,
            stack_trace.get_frame(isolate, 0),
        );
        check_stack_frame(
            origin,
            *DETAILED_SOURCE.p(),
            Ptr::null(),
            c"baz".p(),
            8,
            3,
            67,
            false,
            true,
            stack_trace.get_frame(isolate, 1),
        );
        let is_eval = true;
        // This is the source string inside the eval which has the call to baz.
        check_stack_frame(
            Ptr::null(),
            c"new baz();".p(),
            Ptr::null(),
            Ptr::new(rt::EMPTY.as_ptr()),
            1,
            1,
            0,
            is_eval,
            false,
            stack_trace.get_frame(isolate, 2),
        );
        // The last frame is an anonymous function which has the initial eval call.
        check_stack_frame(
            origin,
            *DETAILED_SOURCE.p(),
            Ptr::null(),
            Ptr::new(rt::EMPTY.as_ptr()),
            10,
            1,
            76,
            false,
            false,
            stack_trace.get_frame(isolate, 3),
        );
    } else if test_group == function_name {
        let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 5, StackTrace::OVERVIEW);
        check_eq!(3, stack_trace.get_frame_count(), c"3 == stackTrace->GetFrameCount()");
        check_stack_frame(
            Ptr::null(),
            FUNCTION_NAME_SOURCE_ANON3.p().cast(),
            Ptr::null(),
            c"function.name".p(),
            3,
            1,
            25,
            true,
            false,
            stack_trace.get_frame(isolate, 0),
        );
    } else if test_group == function_name_and_display_name {
        let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 5, StackTrace::OVERVIEW);
        check_eq!(3, stack_trace.get_frame_count(), c"3 == stackTrace->GetFrameCount()");
        check_stack_frame(
            Ptr::null(),
            FUNCTION_NAME_SOURCE_ANON4.p().cast(),
            Ptr::null(),
            c"function.name".p(),
            3,
            1,
            25,
            true,
            false,
            stack_trace.get_frame(isolate, 0),
        );
    } else if test_group == function_name_is_not_string {
        let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 5, StackTrace::OVERVIEW);
        check_eq!(3, stack_trace.get_frame_count(), c"3 == stackTrace->GetFrameCount()");
        check_stack_frame(
            Ptr::null(),
            FUNCTION_NAME_SOURCE_ANON5.p().cast(),
            Ptr::null(),
            Ptr::new(rt::EMPTY.as_ptr()),
            3,
            1,
            25,
            true,
            false,
            stack_trace.get_frame(isolate, 0),
        );
    }
}

pub unsafe fn analyze_stack_in_native_code_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_stack_in_native_code(Ptr::new(p0))
}

pub unsafe fn test_capture_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let origin = v8_str(c"capture-stack-trace-test".p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeStackInNativeCode".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(analyze_stack_in_native_code_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let overview_src = v8_str(*OVERVIEW_SOURCE.p());
    rt::scoped!(
        ScriptCompilerSource,
        script_source = {
            let mut t = rt::room!(ScriptOrigin);
            t.construct(Local::from_local(origin), 0, 0, false, -1, Local::new(), false, false, false, Local::new());
            ScriptCompilerSource::with_origin(overview_src, t.p(), Ptr::null(), Ptr::null())
        }
    );
    let overview_result = Ptr::to(
        &mut Ptr::to(&mut ScriptCompiler::compile_unbound_script(
            isolate,
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked()
        .bind_to_current_context()
        .run(context.local()),
    )
    .to_local_checked();
    check!(!overview_result.base.is_empty(), c"!overview_result.IsEmpty()");
    check!(overview_result.is_object(), c"overview_result->IsObject()");
    let detailed_src = v8_str(*DETAILED_SOURCE.p());
    // Make the script using a non-zero line and column offset.
    rt::local!(
        detailed_origin = ScriptOrigin::construct(
            Local::from_local(origin),
            3,
            5,
            false,
            -1,
            Local::new(),
            false,
            false,
            false,
            Local::new()
        )
    );
    rt::scoped!(
        ScriptCompilerSource,
        script_source2 = ScriptCompilerSource::with_origin(detailed_src, detailed_origin, Ptr::null(), Ptr::null())
    );
    let detailed_script = Ptr::to(&mut ScriptCompiler::compile_unbound_script(
        isolate,
        script_source2.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
    .to_local_checked();
    let detailed_result =
        Ptr::to(&mut detailed_script.bind_to_current_context().run(context.local())).to_local_checked();
    check!(!detailed_result.base.is_empty(), c"!detailed_result.IsEmpty()");
    check!(detailed_result.is_object(), c"detailed_result->IsObject()");
    let function_name_src =
        String::new_from_utf8_literal_with_type::<390, 390>(isolate, FUNCTION_NAME_SOURCE.p(), NewStringType::Normal);
    rt::scoped!(
        ScriptCompilerSource,
        script_source3 = {
            let mut t = rt::room!(ScriptOrigin);
            t.construct(Local::from_local(origin), 0, 0, false, -1, Local::new(), false, false, false, Local::new());
            ScriptCompilerSource::with_origin(function_name_src, t.p(), Ptr::null(), Ptr::null())
        }
    );
    let function_name_result = Ptr::to(
        &mut Ptr::to(&mut ScriptCompiler::compile_unbound_script(
            isolate,
            script_source3.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked()
        .bind_to_current_context()
        .run(context.local()),
    )
    .to_local_checked();
    check!(!function_name_result.base.is_empty(), c"!function_name_result.IsEmpty()");
}

pub static REGISTER_CAPTURE_STACK_TRACE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_capture_stack_trace() {
    REGISTER_CAPTURE_STACK_TRACE.p().construct(Some(test_capture_stack_trace), c"CaptureStackTrace".p());
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace() {
    REGISTER_TEST_CAPTURE_STACK_TRACE.p().construct(
        Some(test_capture_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CaptureStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE.p());
}

pub static REPORT_COUNT: rt::Global<i32> = rt::Global::new(0);

/// Test uncaught exception
pub static UNCAUGHT_EXCEPTION_SOURCE: rt::Const<[i8; 60]> =
    rt::Const::new(rt::chars(b"function foo() {\n  throw 1;\n};\nfunction bar() {\n  foo();\n};"));

pub unsafe fn stack_trace_for_uncaught_exception_listener(message: Local<Message>, p2: Local<Value>) {
    *REPORT_COUNT.p().m() = (*REPORT_COUNT.p()).wrapping_add(1);
    let stack_trace = message.get_stack_trace();
    check_eq!(2, stack_trace.get_frame_count(), c"2 == stack_trace->GetFrameCount()");
    check_stack_frame(
        c"origin".p(),
        UNCAUGHT_EXCEPTION_SOURCE.p().cast(),
        Ptr::null(),
        c"foo".p(),
        2,
        3,
        19,
        false,
        false,
        stack_trace.get_frame(CcTest::isolate(), 0),
    );
    check_stack_frame(
        c"origin".p(),
        UNCAUGHT_EXCEPTION_SOURCE.p().cast(),
        Ptr::null(),
        c"bar".p(),
        5,
        3,
        50,
        false,
        false,
        stack_trace.get_frame(CcTest::isolate(), 1),
    );
}

pub unsafe fn stack_trace_for_uncaught_exception_listener_plain(p0: usize, p1: usize) {
    stack_trace_for_uncaught_exception_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn test_capture_stack_trace_for_uncaught_exception() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.add_message_listener(Some(stack_trace_for_uncaught_exception_listener_plain), Local::new());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_with_origin_str(UNCAUGHT_EXCEPTION_SOURCE.p().cast(), c"origin".p());
    let global = env.arrow().global();
    let trouble = Ptr::to(&mut global.get(env.local(), Local::from_local(v8_str(c"bar".p())))).to_local_checked();
    check!(trouble.is_function(), c"trouble->IsFunction()");
    check!(
        Function::cast(trouble.deref()).call(env.local(), Local::from_local_object(global), 0, Ptr::null()).is_empty(),
        c"v8::Function::Cast(*trouble) ->Call(env.local(), global, 0, nullptr) .IsEmpty()"
    );
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(stack_trace_for_uncaught_exception_listener_plain));
    check_eq!(1, *REPORT_COUNT.p(), c"1 == report_count");
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_uncaught_exception() {
    REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION.p().construct(
        Some(test_capture_stack_trace_for_uncaught_exception),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CaptureStackTraceForUncaughtException".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION.p());
}

pub unsafe fn test_capture_stack_trace_for_uncaught_exception_huge_stack_trace_limit() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_str(c"function foo() { return new Error().stack; }\nfunction bar() { return foo(); }\nfunction stackWithLimit(limit) {\n  Error.stackTraceLimit = limit;\n  return bar();\n}\n".p());
    let expected = compile_run_str(c"stackWithLimit(10)".p());
    check!(expected.is_string(), c"expected->IsString()");
    // For these limits, limit * CallSiteInfo::Fields::Count overflows.
    {
        let mut t = rt::room!([Ptr<i8>; 3]);
        *t.p().cast::<Ptr<i8>>().m() = c"858993460".p();
        *t.p().cast::<Ptr<i8>>().add(1).m() = c"858993461".p();
        *t.p().cast::<Ptr<i8>>().add(2).m() = c"Infinity".p();
        let range = initializer_list::<Ptr<i8>>::of(t.p().raw());
        for limit in rt::values(range.begin(), range.end()) {
            let mut source = rt::room!(string);
            {
                rt::scoped!(string, t_3 = string::with_value(c"stackWithLimit(".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = add_string(t_3.p(), limit));
                add_string(source.p(), t_2, c")".p());
            }
            let _source = rt::guard(source.p());
            check!(
                compile_run_str(source.c_str()).strict_equals(expected),
                c"CompileRun(source.c_str())->StrictEquals(expected)"
            );
        }
    }
    // Small limits must still trim the stack trace.
    check!(
        compile_run_str(c"stackWithLimit(1).split('\\n').length === 2".p()).is_true(),
        c"CompileRun(\"stackWithLimit(1).split('\\\\n').length === 2\")->IsTrue()"
    );
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_HUGE_STACK_TRACE_LIMIT: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_uncaught_exception_huge_stack_trace_limit() {
    REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_HUGE_STACK_TRACE_LIMIT.p().construct(
        Some(test_capture_stack_trace_for_uncaught_exception_huge_stack_trace_limit),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_HUGE_STACK_TRACE_LIMIT.p());
}

/// Test uncaught exception in a setter
pub static UNCAUGHT_SETTER_EXCEPTION_SOURCE: rt::Const<[i8; 272]> = rt::Const::new(rt::chars(b"var setters = ['column', 'lineNumber', 'scriptName',\n    'scriptNameOrSourceURL', 'functionName', 'isEval',\n    'isConstructor'];\nfor (let i = 0; i < setters.length; i++) {\n  let prop = setters[i];\n  Object.prototype.__defineSetter__(prop, function() { throw prop; });\n}\n"));

pub unsafe fn stack_trace_for_uncaught_exception_and_setters_listener(message: Local<Message>, value: Local<Value>) {
    check!(value.is_object(), c"value->IsObject()");
    let isolate = CcTest::isolate();
    let context = isolate.get_current_context();
    *REPORT_COUNT.p().m() = (*REPORT_COUNT.p()).wrapping_add(1);
    let stack_trace = message.get_stack_trace();
    check_eq!(1, stack_trace.get_frame_count(), c"1 == stack_trace->GetFrameCount()");
    check_stack_frame(
        Ptr::null(),
        c"throw 'exception';".p(),
        Ptr::null(),
        Ptr::null(),
        1,
        1,
        0,
        false,
        false,
        stack_trace.get_frame(isolate, 0),
    );
    let stack_frame = stack_trace.get_frame(isolate, 0);
    let object = Local::<Object>::cast(value);
    check!(object.set(context, Local::from_local(String::new_from_utf8_literal_with_type::<11, 11>(isolate, Ptr::new(rt::literal(b"lineNumber\0")), NewStringType::Normal)), Local::from_local_integer(Integer::make(isolate, stack_frame.get_line_number()))).is_nothing(), c"object ->Set(context, v8::String::NewFromUtf8Literal(isolate, \"lineNumber\"), v8::Integer::New(isolate, stack_frame->GetLineNumber())) .IsNothing()");
}

pub unsafe fn stack_trace_for_uncaught_exception_and_setters_listener_plain(p0: usize, p1: usize) {
    stack_trace_for_uncaught_exception_and_setters_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn test_capture_stack_trace_for_uncaught_exception_and_setters() {
    *REPORT_COUNT.p().m() = 0;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::make(isolate);
    isolate.add_message_listener(
        Some(stack_trace_for_uncaught_exception_and_setters_listener_plain),
        Local::from_local_object(object),
    );
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 1024, StackTrace::DETAILED);
    compile_run_str(UNCAUGHT_SETTER_EXCEPTION_SOURCE.p().cast());
    compile_run_str(c"throw 'exception';".p());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(stack_trace_for_uncaught_exception_and_setters_listener_plain));
    check!(Ptr::to(&mut object.get(isolate.get_current_context(), Local::from_local(String::new_from_utf8_literal_with_type::<11, 11>(isolate, Ptr::new(rt::literal(b"lineNumber\0")), NewStringType::Normal)))).to_local_checked().is_undefined(), c"object ->Get(isolate->GetCurrentContext(), v8::String::NewFromUtf8Literal(isolate, \"lineNumber\")) .ToLocalChecked() ->IsUndefined()");
    check_eq!(*REPORT_COUNT.p(), 1, c"report_count == 1");
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_AND_SETTERS: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_uncaught_exception_and_setters() {
    REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_AND_SETTERS.p().construct(
        Some(test_capture_stack_trace_for_uncaught_exception_and_setters),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CaptureStackTraceForUncaughtExceptionAndSetters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_UNCAUGHT_EXCEPTION_AND_SETTERS.p());
}

pub static FUNCTIONS_WITH_FUNCTION_NAME: rt::Const<[i8; 435]> = rt::Const::new(rt::chars(b"function gen(name, counter) {\n  var f = function foo() {\n    if (counter === 0)\n      throw 1;\n    gen(name, counter - 1)();\n  };\n  if (counter == 3) {\n    Object.defineProperty(f, 'name', {get: function(){ throw 239; }});\n  } else {\n    Object.defineProperty(f, 'name', {writable:true});\n    if (counter == 2)\n      f.name = 42;\n    else\n      f.name = name + ':' + counter;\n  }\n  return f;\n};//# sourceMappingURL=local/functional.sc"));

pub static FUNCTIONS_WITH_FUNCTION_NAME_CALLER: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"gen('foo', 3)();"));

pub unsafe fn stack_trace_function_name_listener(message: Local<Message>, p2: Local<Value>) {
    let stack_trace = message.get_stack_trace();
    let isolate = CcTest::isolate();
    check_eq!(5, stack_trace.get_frame_count(), c"5 == stack_trace->GetFrameCount()");
    check_stack_frame(
        c"origin".p(),
        FUNCTIONS_WITH_FUNCTION_NAME.p().cast(),
        c"local/functional.sc".p(),
        c"foo:0".p(),
        4,
        7,
        86,
        false,
        false,
        stack_trace.get_frame(isolate, 0),
    );
    check_stack_frame(
        c"origin".p(),
        FUNCTIONS_WITH_FUNCTION_NAME.p().cast(),
        c"local/functional.sc".p(),
        c"foo:1".p(),
        5,
        27,
        121,
        false,
        false,
        stack_trace.get_frame(isolate, 1),
    );
    check_stack_frame(
        c"origin".p(),
        FUNCTIONS_WITH_FUNCTION_NAME.p().cast(),
        c"local/functional.sc".p(),
        c"foo".p(),
        5,
        27,
        121,
        false,
        false,
        stack_trace.get_frame(isolate, 2),
    );
    check_stack_frame(
        c"origin".p(),
        FUNCTIONS_WITH_FUNCTION_NAME.p().cast(),
        c"local/functional.sc".p(),
        c"foo".p(),
        5,
        27,
        121,
        false,
        false,
        stack_trace.get_frame(isolate, 3),
    );
    check_stack_frame(
        c"origin".p(),
        FUNCTIONS_WITH_FUNCTION_NAME_CALLER.p().cast(),
        Ptr::null(),
        Ptr::new(rt::EMPTY.as_ptr()),
        1,
        14,
        13,
        false,
        false,
        stack_trace.get_frame(isolate, 4),
    );
}

pub unsafe fn stack_trace_function_name_listener_plain(p0: usize, p1: usize) {
    stack_trace_function_name_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn test_get_stack_trace_contains_functions_with_function_name() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    compile_run_with_origin_str(FUNCTIONS_WITH_FUNCTION_NAME.p().cast(), c"origin".p());
    isolate.add_message_listener(Some(stack_trace_function_name_listener_plain), Local::new());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_with_origin_str(FUNCTIONS_WITH_FUNCTION_NAME_CALLER.p().cast(), c"origin".p());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(stack_trace_function_name_listener_plain));
}

pub static REGISTER_TEST_GET_STACK_TRACE_CONTAINS_FUNCTIONS_WITH_FUNCTION_NAME: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_get_stack_trace_contains_functions_with_function_name() {
    REGISTER_TEST_GET_STACK_TRACE_CONTAINS_FUNCTIONS_WITH_FUNCTION_NAME.p().construct(
        Some(test_get_stack_trace_contains_functions_with_function_name),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"GetStackTraceContainsFunctionsWithFunctionName".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_STACK_TRACE_CONTAINS_FUNCTIONS_WITH_FUNCTION_NAME.p());
}

pub unsafe fn rethrow_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = message.get_stack_trace();
    check!(!stack_trace.base.is_empty(), c"!stack_trace.IsEmpty()");
    let frame_count = stack_trace.get_frame_count();
    check_eq!(3, frame_count, c"3 == frame_count");
    let mut line_number: [i32; 3] = [1, 2, 5];
    for i in 0..frame_count {
        check_eq!(
            *line_number.p().cast::<i32>().offset(i as isize),
            stack_trace.get_frame(CcTest::isolate(), i as u32).get_line_number(),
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
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // We make sure that
    // - the stack trace of the reference_error in g() is reported.
    // - the stack trace is not overwritten when e1 is rethrown by t().
    // - the stack trace of e2 does not overwrite that of e1.
    let source = c"function g() { error; }          \nfunction f() { g(); }            \nfunction t(e) { throw e; }       \ntry {                            \n  f();                           \n} catch (e1) {                   \n  try {                          \n    error;                       \n  } catch (e2) {                 \n    t(e1);                       \n  }                              \n}                                \n".p();
    isolate.add_message_listener(Some(rethrow_stack_trace_handler_plain), Local::new());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(rethrow_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_stack_trace() {
    REGISTER_TEST_RETHROW_STACK_TRACE.p().construct(
        Some(test_rethrow_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"RethrowStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_STACK_TRACE.p());
}

pub unsafe fn rethrow_primitive_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    let stack_trace = message.get_stack_trace();
    check!(!stack_trace.base.is_empty(), c"!stack_trace.IsEmpty()");
    let frame_count = stack_trace.get_frame_count();
    check_eq!(2, frame_count, c"2 == frame_count");
    let mut line_number: [i32; 2] = [3, 7];
    for i in 0..frame_count {
        check_eq!(
            *line_number.p().cast::<i32>().offset(i as isize),
            stack_trace.get_frame(CcTest::isolate(), i as u32).get_line_number(),
            c"line_number[i] == stack_trace->GetFrame(CcTest::isolate(), i)->GetLineNumber()"
        );
    }
}

pub unsafe fn rethrow_primitive_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_primitive_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that we do not recognize identity for primitive exceptions.
pub unsafe fn test_rethrow_primitive_stack_trace() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // We do not capture stack trace for non Error objects on creation time.
    // Instead, we capture the stack trace on last throw.
    let source = c"function g() { throw 404; }      \nfunction f() { g(); }            \nfunction t(e) { throw e; }       \ntry {                            \n  f();                           \n} catch (e1) {                   \n  t(e1)                          \n}                                \n".p();
    isolate.add_message_listener(Some(rethrow_primitive_stack_trace_handler_plain), Local::new());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(rethrow_primitive_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_PRIMITIVE_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_primitive_stack_trace() {
    REGISTER_TEST_RETHROW_PRIMITIVE_STACK_TRACE.p().construct(
        Some(test_rethrow_primitive_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"RethrowPrimitiveStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_PRIMITIVE_STACK_TRACE.p());
}

pub unsafe fn rethrow_existing_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = message.get_stack_trace();
    check!(!stack_trace.base.is_empty(), c"!stack_trace.IsEmpty()");
    check_eq!(1, stack_trace.get_frame_count(), c"1 == stack_trace->GetFrameCount()");
    check_eq!(
        1,
        stack_trace.get_frame(CcTest::isolate(), 0).get_line_number(),
        c"1 == stack_trace->GetFrame(CcTest::isolate(), 0)->GetLineNumber()"
    );
}

pub unsafe fn rethrow_existing_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_existing_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that the stack trace is captured when the error object is created and
/// not where it is thrown.
pub unsafe fn test_rethrow_existing_stack_trace() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = c"var e = new Error();           \nthrow e;                       \n".p();
    isolate.add_message_listener(Some(rethrow_existing_stack_trace_handler_plain), Local::new());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(rethrow_existing_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_EXISTING_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_existing_stack_trace() {
    REGISTER_TEST_RETHROW_EXISTING_STACK_TRACE.p().construct(
        Some(test_rethrow_existing_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"RethrowExistingStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_EXISTING_STACK_TRACE.p());
}

pub unsafe fn rethrow_bogus_error_stack_trace_handler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = message.get_stack_trace();
    check!(!stack_trace.base.is_empty(), c"!stack_trace.IsEmpty()");
    check_eq!(1, stack_trace.get_frame_count(), c"1 == stack_trace->GetFrameCount()");
    check_eq!(
        1,
        stack_trace.get_frame(CcTest::isolate(), 0).get_line_number(),
        c"1 == stack_trace->GetFrame(CcTest::isolate(), 0)->GetLineNumber()"
    );
}

pub unsafe fn rethrow_bogus_error_stack_trace_handler_plain(p0: usize, p1: usize) {
    rethrow_bogus_error_stack_trace_handler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that the stack trace is captured where the bogus Error object is created
/// and not where it is thrown.
pub unsafe fn test_rethrow_bogus_error_stack_trace() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = c"var e = {__proto__: new Error()} \nthrow e.__proto__;               \n".p();
    isolate.add_message_listener(Some(rethrow_bogus_error_stack_trace_handler_plain), Local::new());
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    compile_run_str(source);
    isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
    isolate.remove_message_listeners(Some(rethrow_bogus_error_stack_trace_handler_plain));
}

pub static REGISTER_TEST_RETHROW_BOGUS_ERROR_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_rethrow_bogus_error_stack_trace() {
    REGISTER_TEST_RETHROW_BOGUS_ERROR_STACK_TRACE.p().construct(
        Some(test_rethrow_bogus_error_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"RethrowBogusErrorStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RETHROW_BOGUS_ERROR_STACK_TRACE.p());
}

pub unsafe fn analyze_stack_of_eval_with_source_url(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 10, StackTrace::DETAILED);
    check_eq!(5, stack_trace.get_frame_count(), c"5 == stackTrace->GetFrameCount()");
    let url = v8_str(c"eval_url".p());
    for i in 0..3i32 {
        let name = stack_trace.get_frame(info.get_isolate(), i as u32).get_script_name_or_source_url();
        check!(!name.base.is_empty(), c"!name.IsEmpty()");
        check!(
            Ptr::to(&mut url.equals(info.get_isolate().get_current_context(), Local::from_local(name)))
                .from_just_move(),
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn analyze_stack_of_eval_with_source_url_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_stack_of_eval_with_source_url(Ptr::new(p0))
}

pub unsafe fn test_source_url_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeStackOfEvalWithSourceURL".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(analyze_stack_of_eval_with_source_url_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfEvalWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\neval('(' + outer +')()%s');".p();
    rt::local!(code, array<i8, 1024>);
    snprintf(span::from_array_mut(code), source, rt::va!(c"//# sourceURL=eval_url".p()));
    check!(compile_run_str(code.data_mut()).is_undefined(), c"CompileRun(code.data())->IsUndefined()");
    snprintf(span::from_array_mut(code), source, rt::va!(c"//@ sourceURL=eval_url".p()));
    check!(compile_run_str(code.data_mut()).is_undefined(), c"CompileRun(code.data())->IsUndefined()");
}

pub static REGISTER_TEST_SOURCE_URL_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_source_url_in_stack_trace() {
    REGISTER_TEST_SOURCE_URL_IN_STACK_TRACE.p().construct(
        Some(test_source_url_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"SourceURLInStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SOURCE_URL_IN_STACK_TRACE.p());
}

pub static SCRIPT_ID_IN_STACK: rt::Global<[i32; 2]> = rt::Global::zeroed();

pub unsafe fn analyze_script_id_in_stack(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 10, StackTrace::SCRIPT_ID);
    check_eq!(2, stack_trace.get_frame_count(), c"2 == stackTrace->GetFrameCount()");
    for i in 0..2i32 {
        *SCRIPT_ID_IN_STACK.p().cast::<i32>().offset(i as isize).m() =
            stack_trace.get_frame(info.get_isolate(), i as u32).get_script_id();
    }
}

pub unsafe fn analyze_script_id_in_stack_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_script_id_in_stack(Ptr::new(p0))
}

pub unsafe fn test_script_id_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeScriptIdInStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(analyze_script_id_in_stack_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let script_source = v8_str(c"function foo() {\n  AnalyzeScriptIdInStack();}\nfoo();\n".p());
    let script = compile_with_origin_str(script_source, c"test".p(), false);
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    for i in 0..2i32 {
        let _cmp = *SCRIPT_ID_IN_STACK.p().cast::<i32>().offset(i as isize) != Message::NO_SCRIPT_ID_INFO;
        rt::check!(_cmp, v8_fatal, c"scriptIdInStack[i] != v8::Message::kNoScriptIdInfo");
        check_eq!(
            *SCRIPT_ID_IN_STACK.p().cast::<i32>().offset(i as isize),
            script.script_id(),
            c"scriptIdInStack[i] == script->ScriptId()"
        );
    }
}

pub static REGISTER_TEST_SCRIPT_ID_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_script_id_in_stack_trace() {
    REGISTER_TEST_SCRIPT_ID_IN_STACK_TRACE.p().construct(
        Some(test_script_id_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"ScriptIdInStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SCRIPT_ID_IN_STACK_TRACE.p());
}

pub static CURRENT_SCRIPT_ID: rt::Global<i32> = rt::Global::new(-1);

pub unsafe fn analyze_current_script_id_in_stack(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    *CURRENT_SCRIPT_ID.p().m() = StackTrace::current_script_id(info.get_isolate());
}

pub unsafe fn analyze_current_script_id_in_stack_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_current_script_id_in_stack(Ptr::new(p0))
}

pub unsafe fn test_current_script_id_id() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeCurrentScriptIdInStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_current_script_id_in_stack_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function foo() {\n      AnalyzeCurrentScriptIdInStack();\n    }\n    foo();\n  ".p();
    let script = compile_with_origin_str_str(source, c"test".p(), false);
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    check_eq!(*CURRENT_SCRIPT_ID.p(), script.script_id(), c"currentScriptId == script->ScriptId()");
    // When nothing is on the stack, we should get the default response.
    let _cmp = Message::NO_SCRIPT_ID_INFO == StackTrace::current_script_id(CcTest::isolate());
    rt::check!(_cmp, v8_fatal, c"v8::Message::kNoScriptIdInfo == v8::StackTrace::CurrentScriptId(CcTest::isolate())");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_ID_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_id_id() {
    REGISTER_TEST_CURRENT_SCRIPT_ID_ID.p().construct(
        Some(test_current_script_id_id),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptId_Id".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_ID_ID.p());
}

pub static EXPECTED_FRAMES: rt::Global<vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>> =
    rt::Global::zeroed();

pub unsafe fn start_expected_frames() {
    rt::at_exit!(EXPECTED_FRAMES.p());
}

pub unsafe fn capture_stack_ids_and_contexts(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let mut frame_limit: i32 = 10;
    // Was a frame limit specified in script?
    if info.length() == 1 {
        frame_limit = Ptr::to(&mut info.index(0).int32_value(context)).from_just_move();
    }
    check_le!(frame_limit, 10, c"frame_limit <= 10");
    rt::scoped!(vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>, results = vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::with_n(10));
    let result_span = StackTrace::current_script_ids_and_contexts(
        isolate,
        span::with_first(results.data_mut(), frame_limit as usize),
    );
    check_eq!(result_span.size(), EXPECTED_FRAMES.p().size(), c"result_span.size() == expectedFrames.size()");
    for i in 0..result_span.size() {
        check_eq!(
            result_span.index(i).id,
            EXPECTED_FRAMES.p().index_mut(i).id,
            c"result_span[i].id == expectedFrames[i].id"
        );
        let _cmp = cmp_eq_impl_local_2(result_span.index(i).context.p(), EXPECTED_FRAMES.p().index_mut(i).context.p());
        rt::check!(_cmp, v8_fatal, c"result_span[i].context == expectedFrames[i].context");
    }
}

pub unsafe fn capture_stack_ids_and_contexts_plain(p0: *const FunctionCallbackInfo<Value>) {
    capture_stack_ids_and_contexts(Ptr::new(p0))
}

/// Verify that `current_script_ids_and_contexts` will follow an `eval`to the script
/// id that initiated the `eval`.
pub unsafe fn test_current_script_ids_and_contexts_follows_eval() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function test() { eval('CaptureStack()'); } test();".p();
    let script = compile_with_origin_str_str(source, c"origin_script".p(), false);
    // 0: The eval function which calls CaptureStack
    // 1: The test() function
    // 2: The top-level function
    let expected_id = script.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_move(Ptr::to(
        &mut rt::scoped(vector::with_n_and_value_2(
            3,
            Ptr::to(&mut ScriptIdAndContext { id: expected_id, context: context.local() }),
        ))
        .0,
    ));
    Ptr::to(&mut script.run(context.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_follows_eval() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_EVAL.p().construct(
        Some(test_current_script_ids_and_contexts_follows_eval),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_FollowsEval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_EVAL.p());
}

/// Verify that `current_script_ids_and_contexts` will follow the `new Function`
/// constructor back to the script id that initiated the creation.
pub unsafe fn test_current_script_ids_and_contexts_follows_new_function() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function test() {  var dynamicFn = new Function('CaptureStack()');  dynamicFn();} test();".p();
    let script = compile_with_origin_str_str(source, c"origin_script_new_fn".p(), false);
    // 0: The dynamic function which calls CaptureStack
    // 1: The test() function
    // 2: The top-level function
    let expected_id = script.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_move(Ptr::to(
        &mut rt::scoped(vector::with_n_and_value_2(
            3,
            Ptr::to(&mut ScriptIdAndContext { id: expected_id, context: context.local() }),
        ))
        .0,
    ));
    Ptr::to(&mut script.run(context.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NEW_FUNCTION: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_follows_new_function() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NEW_FUNCTION.p().construct(
        Some(test_current_script_ids_and_contexts_follows_new_function),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_FollowsNewFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NEW_FUNCTION.p());
}

/// Verify that `current_script_ids_and_contexts` will follow an `eval`to the script
/// id that initiated the `eval`, even through nested evals.
pub unsafe fn test_current_script_ids_and_contexts_follows_nested_eval() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function test() {\n      eval(\"eval(\\\"CaptureStack();\\\")\");\n    }\n    test();\n  ".p();
    let script = compile_with_origin_str_str(source, c"origin_script".p(), false);
    // The stack should have 2 eval frames and a test() frame.
    // All should point back to the original script ID.
    // 0: Outer eval
    // 1: Inner eval
    // 2: Test function
    // 3: Top-level function
    let expected_id = script.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_move(Ptr::to(
        &mut rt::scoped(vector::with_n_and_value_2(
            4,
            Ptr::to(&mut ScriptIdAndContext { id: expected_id, context: context.local() }),
        ))
        .0,
    ));
    Ptr::to(&mut script.run(context.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NESTED_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_follows_nested_eval() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NESTED_EVAL.p().construct(
        Some(test_current_script_ids_and_contexts_follows_nested_eval),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_FollowsNestedEval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FOLLOWS_NESTED_EVAL.p());
}

/// Verify that stacks with multiple contexts show up appropriately.
pub unsafe fn test_current_script_ids_and_contexts_cross_context_scripting() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context_a = LocalContext::construct(Ptr::null(), templ, Local::new()));
    rt::object!(context_b = LocalContext::construct(Ptr::null(), templ, Local::new()));
    // Give the contexts a shared security token.
    let shared_token = v8_str(c"https://example.com".p());
    context_a.arrow().set_security_token(Local::from_local(shared_token));
    context_b.arrow().set_security_token(Local::from_local(shared_token));
    // Define a method in the first context, that will later be called from the
    // second.
    let actor_function: Local<Function>;
    let script_a_id: i32;
    {
        rt::object!(context_scope = ContextScope::construct(context_a.local()));
        let source_a = c"function publicMethod() { CaptureStack(); }".p();
        let script_a = compile_with_origin_str_str(source_a, c"script_a".p(), false);
        Ptr::to(&mut script_a.run(context_a.local())).to_local_checked();
        script_a_id = script_a.get_unbound_script().script_id();
        actor_function = Ptr::to(
            &mut context_a.arrow().global().get(context_a.local(), Local::from_local(v8_str(c"publicMethod".p()))),
        )
        .to_local_checked()
        .as_function();
    }
    // The second context's script, which calls into the first.
    let script_b_id: i32;
    rt::object!(context_scope = ContextScope::construct(context_b.local()));
    // Inject actor into B
    Ptr::to(&mut context_b.arrow().global().set(
        context_b.local(),
        Local::from_local(v8_str(c"publicMethod".p())),
        Local::from_local_function(actor_function),
    ))
    .from_just_move();
    // Wrap the call in a function to ensure a visible stack frame in Context B
    let source_b = c"function foo() { publicMethod.call(globalThis); } foo();".p();
    let script_b = compile_with_origin_str_str(source_b, c"script_b".p(), false);
    // frame 0: context a: publicMethod()
    // frame 1: context b: foo()
    // frame 2: context b: top-level
    script_b_id = script_b.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_initializer_list(initializer_list::of(&[
        ScriptIdAndContext { id: script_a_id, context: context_a.local() },
        ScriptIdAndContext { id: script_b_id, context: context_b.local() },
        ScriptIdAndContext { id: script_b_id, context: context_b.local() },
    ]));
    Ptr::to(&mut script_b.run(context_b.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_CROSS_CONTEXT_SCRIPTING: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_cross_context_scripting() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_CROSS_CONTEXT_SCRIPTING.p().construct(
        Some(test_current_script_ids_and_contexts_cross_context_scripting),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_CrossContextScripting".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_CROSS_CONTEXT_SCRIPTING.p());
}

/// Ensure that the stack walk honors the provided frame limit.
pub unsafe fn test_current_script_ids_and_contexts_frame_limit() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function a() { b(); }\n    function b() { c(); }\n    function c() { d(); }\n    function d() { CaptureStack(3); }  // frame limit 3 set here.\n    a();\n  ".p();
    let script = compile_with_origin_str_str(source, c"limit_test".p(), false);
    // Even though the stack is ~5 frames deep (d, c, b, a, global),
    // we specifically requested a limit of 3.
    let expected_id = script.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_move(Ptr::to(
        &mut rt::scoped(vector::with_n_and_value_2(
            3,
            Ptr::to(&mut ScriptIdAndContext { id: expected_id, context: context.local() }),
        ))
        .0,
    ));
    Ptr::to(&mut script.run(context.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FRAME_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_frame_limit() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FRAME_LIMIT.p().construct(
        Some(test_current_script_ids_and_contexts_frame_limit),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_FrameLimit".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_FRAME_LIMIT.p());
}

pub unsafe fn test_current_script_ids_and_contexts_zero_limit() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    EXPECTED_FRAMES.p().assign_initializer_list(initializer_list::<ScriptIdAndContext>::new());
    // This should not crash and should return a span of size 0
    compile_run_str(c"CaptureStack(0);".p());
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_ZERO_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_zero_limit() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_ZERO_LIMIT.p().construct(
        Some(test_current_script_ids_and_contexts_zero_limit),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_ZeroLimit".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_ZERO_LIMIT.p());
}

pub unsafe fn test_current_script_ids_and_contexts_skips_builtins() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function userFunc() { CaptureStack(); } [1].forEach(userFunc);".p();
    let script = compile_with_origin_str_str(source, c"builtin_test".p(), false);
    // The full stack should look like:
    // [userFunc (JS), forEach (Builtin), top-level (JS)]
    // However, we should skip over the forEach builtin.
    let expected_id = script.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_move(Ptr::to(
        &mut rt::scoped(vector::with_n_and_value_2(
            2,
            Ptr::to(&mut ScriptIdAndContext { id: expected_id, context: context.local() }),
        ))
        .0,
    ));
    Ptr::to(&mut script.run(context.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_SKIPS_BUILTINS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_skips_builtins() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_SKIPS_BUILTINS.p().construct(
        Some(test_current_script_ids_and_contexts_skips_builtins),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_SkipsBuiltins".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_SKIPS_BUILTINS.p());
}

pub unsafe fn test_current_script_ids_and_contexts_bound_function() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_stack_ids_and_contexts_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function target() { CaptureStack(); }\n    const bound = target.bind(null);\n    function caller() { bound(); }\n    caller();\n  ".p();
    let script = compile_with_origin_str_str(source, c"bound_test".p(), false);
    // Should see: target, caller, global script.
    let expected_id = script.get_unbound_script().script_id();
    EXPECTED_FRAMES.p().assign_move(Ptr::to(
        &mut rt::scoped(vector::with_n_and_value_2(
            3,
            Ptr::to(&mut ScriptIdAndContext { id: expected_id, context: context.local() }),
        ))
        .0,
    ));
    Ptr::to(&mut script.run(context.local())).to_local_checked();
}

pub static REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_BOUND_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_ids_and_contexts_bound_function() {
    REGISTER_TEST_CURRENT_SCRIPT_IDS_AND_CONTEXTS_BOUND_FUNCTION.p().construct(
        Some(test_current_script_ids_and_contexts_bound_function),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptIdsAndContexts_BoundFunction".p(),
        true,
        true,
        Ptr::null(),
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
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().id = other.id;
        self.function.construct_move(other.function.p());
        self.context.construct_move(other.context.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.context.destroy();
        self.function.destroy();
    }
}

impl rt::Destroy for PersistentScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentScriptData) { PersistentScriptData::destroy(&*this) }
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
    pub unsafe fn destroy(&self) { CAPTURED_FRAMES_SCRIPT_DATA.p().clear_2(); }
}

impl rt::Destroy for CapturedFramesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CapturedFramesScope) { CapturedFramesScope::destroy(&*this) }
}

pub unsafe fn capture_script_data(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let mut frame_limit: i32 = 10;
    // Was a frame limit specified in script?
    if info.length() == 1 {
        frame_limit = Ptr::to(&mut info.index(0).int32_value(context)).from_just_move();
    }
    check_le!(frame_limit, 10, c"frame_limit <= 10");
    rt::scoped!(vector<StackTraceScriptData, allocator<StackTraceScriptData>>, results = vector::<StackTraceScriptData, allocator<StackTraceScriptData>>::with_n(10));
    let result_span =
        StackTrace::current_script_data(isolate, span::with_first(results.data_mut(), frame_limit as usize));
    CAPTURED_FRAMES_SCRIPT_DATA.p().clear_2();
    for i in 0..result_span.size() {
        CAPTURED_FRAMES_SCRIPT_DATA.p().push_back_move_2(Ptr::to(
            &mut rt::scoped(PersistentScriptData {
                id: result_span.index(i).id,
                function: Global::with_isolate(isolate, result_span.index(i).function),
                context: Global::with_isolate(isolate, result_span.index(i).context),
            })
            .0,
        ));
    }
}

pub unsafe fn capture_script_data_plain(p0: *const FunctionCallbackInfo<Value>) { capture_script_data(Ptr::new(p0)) }

/// Verify that `current_script_data` will follow an `eval`to the script
/// id that initiated the `eval`.
pub unsafe fn test_current_script_data_follows_eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function test() { eval('CaptureStack()'); } function main() { test(); } main();".p();
    let script = compile_with_origin_str_str(source, c"origin_script".p(), false);
    // 0: The eval function which calls CaptureStack
    // 1: The test() function
    // 2: The main() function
    // 3: The top-level function
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let test_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"test".p()))))
        .to_local_checked()
        .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 4, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), test_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == test_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_follows_eval() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_EVAL.p().construct(
        Some(test_current_script_data_follows_eval),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_FollowsEval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_EVAL.p());
}

/// Verify that `current_script_data` will follow the `new Function`
/// constructor back to the script id that initiated the creation.
pub unsafe fn test_current_script_data_follows_new_function() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function test() {  var dynamicFn = new Function('CaptureStack()');  dynamicFn();} function main() { test(); } main();".p();
    let script = compile_with_origin_str_str(source, c"origin_script_new_fn".p(), false);
    // 0: The dynamic function which calls CaptureStack
    // 1: The test() function
    // 2: The main() function
    // 3: The top-level function
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let test_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"test".p()))))
        .to_local_checked()
        .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 4, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), test_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == test_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NEW_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_follows_new_function() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NEW_FUNCTION.p().construct(
        Some(test_current_script_data_follows_new_function),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_FollowsNewFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NEW_FUNCTION.p());
}

/// Verify that `current_script_data` will follow an `eval`to the script
/// id that initiated the `eval`, even through nested evals.
pub unsafe fn test_current_script_data_follows_nested_eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function test() {\n      eval(\"eval(\\\"CaptureStack();\\\")\");\n    }\n    function main() { test(); }\n    main();\n  ".p();
    let script = compile_with_origin_str_str(source, c"origin_script".p(), false);
    // The stack should have 2 eval frames and a test() frame.
    // All should point back to the original script ID.
    // 0: Outer eval
    // 1: Inner eval
    // 2: Test function
    // 3: Main function
    // 4: Top-level function
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let test_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"test".p()))))
        .to_local_checked()
        .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 5, c"capturedFramesScriptData.size() == 5");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).function.p(), test_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == test_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(3).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[3].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NESTED_EVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_follows_nested_eval() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NESTED_EVAL.p().construct(
        Some(test_current_script_data_follows_nested_eval),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_FollowsNestedEval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FOLLOWS_NESTED_EVAL.p());
}

/// Verify that stacks with multiple contexts show up appropriately.
pub unsafe fn test_current_script_data_cross_context_scripting() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context_a = LocalContext::construct(Ptr::null(), templ, Local::new()));
    rt::object!(context_b = LocalContext::construct(Ptr::null(), templ, Local::new()));
    // Give the contexts a shared security token.
    let shared_token = v8_str(c"https://example.com".p());
    context_a.arrow().set_security_token(Local::from_local(shared_token));
    context_b.arrow().set_security_token(Local::from_local(shared_token));
    // Define a method in the first context, that will later be called from the
    // second.
    let actor_function: Local<Function>;
    let script_a_id: i32;
    {
        rt::object!(context_scope = ContextScope::construct(context_a.local()));
        let source_a = c"function publicMethod() { CaptureStack(); }".p();
        let script_a = compile_with_origin_str_str(source_a, c"script_a".p(), false);
        Ptr::to(&mut script_a.run(context_a.local())).to_local_checked();
        script_a_id = script_a.get_unbound_script().script_id();
        actor_function = Ptr::to(
            &mut context_a.arrow().global().get(context_a.local(), Local::from_local(v8_str(c"publicMethod".p()))),
        )
        .to_local_checked()
        .as_function();
    }
    // The second context's script, which calls into the first.
    let script_b_id: i32;
    rt::object!(context_scope = ContextScope::construct(context_b.local()));
    // Inject actor into B
    Ptr::to(&mut context_b.arrow().global().set(
        context_b.local(),
        Local::from_local(v8_str(c"publicMethod".p())),
        Local::from_local_function(actor_function),
    ))
    .from_just_move();
    // Wrap the call in a function to ensure a visible stack frame in Context B
    let source_b = c"function foo() { publicMethod.call(globalThis); } foo();".p();
    let script_b = compile_with_origin_str_str(source_b, c"script_b".p(), false);
    // frame 0: context a: publicMethod()
    // frame 1: context b: foo()
    // frame 2: context b: top-level
    script_b_id = script_b.get_unbound_script().script_id();
    Ptr::to(&mut script_b.run(context_b.local())).to_local_checked();
    let foo_func =
        Ptr::to(&mut context_b.arrow().global().get(context_b.local(), Local::from_local(v8_str(c"foo".p()))))
            .to_local_checked()
            .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 3, c"capturedFramesScriptData.size() == 3");
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).id,
        script_a_id,
        c"capturedFramesScriptData[0].id == script_a_id"
    );
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), actor_function.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == actor_function");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).context.p(), Ptr::to(&mut context_a.local()));
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].context == context_a.local()");
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).id,
        script_b_id,
        c"capturedFramesScriptData[1].id == script_b_id"
    );
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), foo_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == foo_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).context.p(), Ptr::to(&mut context_b.local()));
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].context == context_b.local()");
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).id,
        script_b_id,
        c"capturedFramesScriptData[2].id == script_b_id"
    );
    check!(
        !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).function.is_empty(),
        c"!capturedFramesScriptData[2].function.IsEmpty()"
    );
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).context.p(), Ptr::to(&mut context_b.local()));
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].context == context_b.local()");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_CROSS_CONTEXT_SCRIPTING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_cross_context_scripting() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_CROSS_CONTEXT_SCRIPTING.p().construct(
        Some(test_current_script_data_cross_context_scripting),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_CrossContextScripting".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_CROSS_CONTEXT_SCRIPTING.p());
}

/// Ensure that the stack walk honors the provided frame limit.
pub unsafe fn test_current_script_data_frame_limit() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function a() { b(); }\n    function b() { c(); }\n    function c() { d(); }\n    function d() { CaptureStack(3); }  // frame limit 3 set here.\n    a();\n  ".p();
    let script = compile_with_origin_str_str(source, c"limit_test".p(), false);
    // Even though the stack is ~5 frames deep (d, c, b, a, global),
    // we specifically requested a limit of 3.
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let b_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"b".p()))))
        .to_local_checked()
        .as_function();
    let c_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"c".p()))))
        .to_local_checked()
        .as_function();
    let d_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"d".p()))))
        .to_local_checked()
        .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 3, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), d_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == d_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), c_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == c_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).function.p(), b_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == b_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_FRAME_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_frame_limit() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_FRAME_LIMIT.p().construct(
        Some(test_current_script_data_frame_limit),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_FrameLimit".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_FRAME_LIMIT.p());
}

pub unsafe fn test_current_script_data_zero_limit() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    // This should not crash and should return a span of size 0
    compile_run_str(c"CaptureStack(0);".p());
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 0, c"capturedFramesScriptData.size() == 0");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_ZERO_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_zero_limit() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_ZERO_LIMIT.p().construct(
        Some(test_current_script_data_zero_limit),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_ZeroLimit".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_ZERO_LIMIT.p());
}

pub unsafe fn test_current_script_data_skips_builtins() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function userFunc() { CaptureStack(); } function main() { [1].forEach(userFunc); } main();".p();
    let script = compile_with_origin_str_str(source, c"builtin_test".p(), false);
    // The full stack should look like:
    // [userFunc (JS), forEach (Builtin), main (JS), top-level (JS)]
    // However, we should skip over the forEach builtin.
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let user_func =
        Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"userFunc".p()))))
            .to_local_checked()
            .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 3, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), user_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == user_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_SKIPS_BUILTINS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_skips_builtins() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_SKIPS_BUILTINS.p().construct(
        Some(test_current_script_data_skips_builtins),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_SkipsBuiltins".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_SKIPS_BUILTINS.p());
}

pub unsafe fn test_current_script_data_bound_function() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function target() { CaptureStack(); }\n    const bound = target.bind(null);\n    function caller() { bound(); }\n    function main() { caller(); }\n    main();\n  ".p();
    let script = compile_with_origin_str_str(source, c"bound_test".p(), false);
    // Should see: target, caller, main, global script.
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let target_func =
        Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"target".p()))))
            .to_local_checked()
            .as_function();
    let caller_func =
        Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"caller".p()))))
            .to_local_checked()
            .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 4, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), target_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == target_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), caller_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == caller_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(2).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_BOUND_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_bound_function() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_BOUND_FUNCTION.p().construct(
        Some(test_current_script_data_bound_function),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_BoundFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_BOUND_FUNCTION.p());
}

pub unsafe fn test_current_script_data_regexp() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function replacer() { CaptureStack(); return 'A'; } function main() { 'abc'.replace(/a/, replacer); } main();".p();
    let script = compile_with_origin_str_str(source, c"regexp_test".p(), false);
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let replacer_func =
        Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"replacer".p()))))
            .to_local_checked()
            .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    // Expected stack: replacer, [RegExp Builtin], main, top-level
    // RegExp builtin should be skipped.
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 3, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), replacer_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == replacer_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_REGEXP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_regexp() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_REGEXP.p().construct(
        Some(test_current_script_data_regexp),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_RegExp".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_REGEXP.p());
}

pub unsafe fn test_current_script_data_wasm() {
    // Exit early if we don't have executable memory.
    if V8_FLAGS.jitless.to_value() {
        return;
    }
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(scope.p());
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    // Wasm module that calls back to JS.
    // (module (import "m" "f" (func $f)) (func (export "g") (call $f)))
    let source = c"\n    function userFunc() { CaptureStack(); }\n    const bytes = new Uint8Array([\n      0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,\n      0x01, 0x04, 0x01, 0x60, 0x00, 0x00,\n      0x02, 0x07, 0x01, 0x01, 0x6d, 0x01, 0x66, 0x00, 0x00,\n      0x03, 0x02, 0x01, 0x00,\n      0x07, 0x05, 0x01, 0x01, 0x67, 0x00, 0x01,\n      0x0a, 0x06, 0x01, 0x04, 0x00, 0x10, 0x00, 0x0b\n    ]);\n    const module = new WebAssembly.Module(bytes);\n    const instance = new WebAssembly.Instance(module, {m: {f: userFunc}});\n    function main() { instance.exports.g(); }\n    main();\n  ".p();
    let script = compile_with_origin_str_str(source, c"wasm_test".p(), false);
    let expected_id = script.get_unbound_script().script_id();
    Ptr::to(&mut script.run(context.local())).to_local_checked();
    let user_func =
        Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"userFunc".p()))))
            .to_local_checked()
            .as_function();
    let main_func = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"main".p()))))
        .to_local_checked()
        .as_function();
    // Expected stack: userFunc, [Wasm Frame], main, top-level
    // Wasm frame should be skipped because it's not JavaScript.
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 3, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < CAPTURED_FRAMES_SCRIPT_DATA.p().size() {
        check_eq!(
            CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).id,
            expected_id,
            c"capturedFramesScriptData[i].id == expected_id"
        );
        let _cmp =
            cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).context.p(), Ptr::to(&mut context.local()));
        rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[i].context == context.local()");
        check!(
            !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(i).function.is_empty(),
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i += 1;
    }
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), user_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == user_func");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(1).function.p(), main_func.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_WASM: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_wasm() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_WASM.p().construct(
        Some(test_current_script_data_wasm),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_Wasm".p(),
        true,
        true,
        Ptr::null(),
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
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.context.construct_move(other.context.p());
        self.m().script_id = other.script_id;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.context.destroy(); }
}

impl rt::Destroy for DynamicScriptCompiledEvent {
    #[inline(always)]
    unsafe fn destroy(this: *mut DynamicScriptCompiledEvent) { DynamicScriptCompiledEvent::destroy(&*this) }
}

pub static DYNAMIC_SCRIPT_COMPILED_EVENTS: rt::Global<
    vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>,
> = rt::Global::zeroed();

pub unsafe fn start_dynamic_script_compiled_events() {
    rt::at_exit!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p());
}

pub unsafe fn record_dynamic_script_compiled(context: Local<Context>, script_id: i32) {
    DYNAMIC_SCRIPT_COMPILED_EVENTS.p().push_back_move_2(Ptr::to(
        &mut rt::scoped(DynamicScriptCompiledEvent {
            context: Global::with_isolate(CcTest::isolate(), context),
            script_id,
        })
        .0,
    ));
}

pub unsafe fn record_dynamic_script_compiled_plain(p0: usize, p1: i32) {
    record_dynamic_script_compiled(rt::same_bytes(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicScriptCallbackScope {
    pub isolate: Ptr<Isolate>,
}

impl DynamicScriptCallbackScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate };
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p().clear_2();
        this.isolate.set_dynamic_script_compiled_from_embedder_callback(Some(record_dynamic_script_compiled_plain));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.set_dynamic_script_compiled_from_embedder_callback(None);
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p().clear_2();
    }
}

impl rt::Destroy for DynamicScriptCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DynamicScriptCallbackScope) { DynamicScriptCallbackScope::destroy(&*this) }
}

pub unsafe fn test_current_script_data_dynamic_script_compiled_from_embedder_eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut captured_frames_scope = rt::room!(CapturedFramesScope);
    let _captured_frames_scope = rt::guard(captured_frames_scope.p());
    let _callback_scope = rt::scoped(DynamicScriptCallbackScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let eval_fn = Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"eval".p()))))
        .to_local_checked()
        .as_function();
    let mut arg = Local::<Value>::from_local(v8_str(c"CaptureStack()".p()));
    Ptr::to(&mut eval_fn.call(context.local(), Local::from_local_object(context.arrow().global()), 1, arg.p()))
        .to_local_checked();
    check_eq_3!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().size(), 1, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp =
        cmp_eq_impl_8(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).context.p(), Ptr::to(&mut context.local()));
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents[0].context == context.local()");
    let script_id = DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).script_id;
    let _cmp = script_id != UnboundScript::NO_SCRIPT_ID;
    rt::check!(_cmp, v8_fatal, c"script_id != v8::UnboundScript::kNoScriptId");
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 1, c"capturedFramesScriptData.size() == 1");
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).id,
        script_id,
        c"capturedFramesScriptData[0].id == script_id"
    );
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).context.p(), Ptr::to(&mut context.local()));
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].context == context.local()");
    check!(
        !CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.is_empty(),
        c"!capturedFramesScriptData[0].function.IsEmpty()"
    );
    // When eval is called from a normal JS script with a JS caller on the stack,
    // DynamicScriptCompiledFromEmbedderCallback should not be called.
    DYNAMIC_SCRIPT_COMPILED_EVENTS.p().clear_2();
    compile_run_str(c"(0, eval)('CaptureStack()');".p());
    check!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().empty(), c"dynamicScriptCompiledEvents.empty()");
    // A subsequent embedder call with the same source string must not hit the
    // compilation cache and must trigger the callback with a fresh script ID.
    Ptr::to(&mut eval_fn.call(context.local(), Local::from_local_object(context.arrow().global()), 1, arg.p()))
        .to_local_checked();
    check_eq_3!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().size(), 1, c"dynamicScriptCompiledEvents.size() == 1");
    check_ne!(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).script_id,
        script_id,
        c"dynamicScriptCompiledEvents[0].script_id != script_id"
    );
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).id,
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).script_id,
        c"capturedFramesScriptData[0].id == dynamicScriptCompiledEvents[0].script_id"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_EVAL: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_dynamic_script_compiled_from_embedder_eval() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_EVAL.p().construct(
        Some(test_current_script_data_dynamic_script_compiled_from_embedder_eval),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_EVAL.p());
}

pub unsafe fn test_current_script_data_dynamic_script_compiled_from_embedder_function_constructor() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut captured_frames_scope = rt::room!(CapturedFramesScope);
    let _captured_frames_scope = rt::guard(captured_frames_scope.p());
    let _callback_scope = rt::scoped(DynamicScriptCallbackScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"CaptureStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(capture_script_data_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let func_ctor =
        Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"Function".p()))))
            .to_local_checked()
            .as_function();
    let mut arg = Local::<Value>::from_local(v8_str(c"CaptureStack()".p()));
    let created_fn =
        Ptr::to(&mut func_ctor.call_as_constructor(context.local(), 1, arg.p())).to_local_checked().as_function();
    check_eq_3!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().size(), 1, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp =
        cmp_eq_impl_8(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).context.p(), Ptr::to(&mut context.local()));
    rt::check!(_cmp, v8_fatal, c"dynamicScriptCompiledEvents[0].context == context.local()");
    let script_id = DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).script_id;
    let _cmp = script_id != UnboundScript::NO_SCRIPT_ID;
    rt::check!(_cmp, v8_fatal, c"script_id != v8::UnboundScript::kNoScriptId");
    Ptr::to(&mut created_fn.call(context.local(), Local::from_local_object(context.arrow().global()), 0, Ptr::null()))
        .to_local_checked();
    check_eq_3!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().size(), 1, c"dynamicScriptCompiledEvents.size() == 1");
    check_eq_3!(CAPTURED_FRAMES_SCRIPT_DATA.p().size(), 1, c"capturedFramesScriptData.size() == 1");
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).id,
        script_id,
        c"capturedFramesScriptData[0].id == script_id"
    );
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).function.p(), created_fn.p());
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].function == created_fn");
    let _cmp = cmp_eq_impl_8(CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).context.p(), Ptr::to(&mut context.local()));
    rt::check!(_cmp, v8_fatal, c"capturedFramesScriptData[0].context == context.local()");
    // When Function constructor is called from a normal JS script with a JS
    // caller on the stack, DynamicScriptCompiledFromEmbedderCallback should not
    // be called.
    DYNAMIC_SCRIPT_COMPILED_EVENTS.p().clear_2();
    compile_run_str(c"new Function('CaptureStack()')();".p());
    check!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().empty(), c"dynamicScriptCompiledEvents.empty()");
    // A subsequent embedder call with the same source string must not hit the
    // compilation cache and must trigger the callback with a fresh script ID.
    let created_fn2 =
        Ptr::to(&mut func_ctor.call_as_constructor(context.local(), 1, arg.p())).to_local_checked().as_function();
    check_eq_3!(DYNAMIC_SCRIPT_COMPILED_EVENTS.p().size(), 1, c"dynamicScriptCompiledEvents.size() == 1");
    check_ne!(
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).script_id,
        script_id,
        c"dynamicScriptCompiledEvents[0].script_id != script_id"
    );
    Ptr::to(&mut created_fn2.call(context.local(), Local::from_local_object(context.arrow().global()), 0, Ptr::null()))
        .to_local_checked();
    check_eq!(
        CAPTURED_FRAMES_SCRIPT_DATA.p().index_mut(0).id,
        DYNAMIC_SCRIPT_COMPILED_EVENTS.p().index_mut(0).script_id,
        c"capturedFramesScriptData[0].id == dynamicScriptCompiledEvents[0].script_id"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_FUNCTION_CONSTRUCTOR: rt::Global<
    CcTest,
> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_data_dynamic_script_compiled_from_embedder_function_constructor() {
    REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_FUNCTION_CONSTRUCTOR.p().construct(
        Some(test_current_script_data_dynamic_script_compiled_from_embedder_function_constructor),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_DATA_DYNAMIC_SCRIPT_COMPILED_FROM_EMBEDDER_FUNCTION_CONSTRUCTOR.p());
}

pub unsafe fn analyze_stack_of_inline_script_with_source_url(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 10, StackTrace::DETAILED);
    check_eq!(4, stack_trace.get_frame_count(), c"4 == stackTrace->GetFrameCount()");
    let url = v8_str(c"source_url".p());
    for i in 0..3i32 {
        let name = stack_trace.get_frame(info.get_isolate(), i as u32).get_script_name_or_source_url();
        check!(!name.base.is_empty(), c"!name.IsEmpty()");
        check!(
            Ptr::to(&mut url.equals(info.get_isolate().get_current_context(), Local::from_local(name)))
                .from_just_move(),
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn analyze_stack_of_inline_script_with_source_url_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_stack_of_inline_script_with_source_url(Ptr::new(p0))
}

pub unsafe fn test_inline_script_with_source_url_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeStackOfInlineScriptWithSourceURL".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_stack_of_inline_script_with_source_url_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfInlineScriptWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\nouter()\n%s".p();
    rt::local!(code, array<i8, 1024>);
    snprintf(span::from_array_mut(code), source, rt::va!(c"//# sourceURL=source_url".p()));
    check!(
        compile_run_with_origin_str_with_line_number(code.data_mut(), c"url".p(), 0, 1).is_undefined(),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 1)->IsUndefined()"
    );
    snprintf(span::from_array_mut(code), source, rt::va!(c"//@ sourceURL=source_url".p()));
    check!(
        compile_run_with_origin_str_with_line_number(code.data_mut(), c"url".p(), 0, 1).is_undefined(),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 1)->IsUndefined()"
    );
}

pub static REGISTER_TEST_INLINE_SCRIPT_WITH_SOURCE_URL_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inline_script_with_source_url_in_stack_trace() {
    REGISTER_TEST_INLINE_SCRIPT_WITH_SOURCE_URL_IN_STACK_TRACE.p().construct(
        Some(test_inline_script_with_source_url_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"InlineScriptWithSourceURLInStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINE_SCRIPT_WITH_SOURCE_URL_IN_STACK_TRACE.p());
}

pub unsafe fn analyze_stack_of_dynamic_script_with_source_url(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let stack_trace = StackTrace::current_stack_trace(info.get_isolate(), 10, StackTrace::DETAILED);
    check_eq!(4, stack_trace.get_frame_count(), c"4 == stackTrace->GetFrameCount()");
    let url = v8_str(c"source_url".p());
    for i in 0..3i32 {
        let name = stack_trace.get_frame(info.get_isolate(), i as u32).get_script_name_or_source_url();
        check!(!name.base.is_empty(), c"!name.IsEmpty()");
        check!(
            Ptr::to(&mut url.equals(info.get_isolate().get_current_context(), Local::from_local(name)))
                .from_just_move(),
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn analyze_stack_of_dynamic_script_with_source_url_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_stack_of_dynamic_script_with_source_url(Ptr::new(p0))
}

pub unsafe fn test_dynamic_with_source_url_in_stack_trace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeStackOfDynamicScriptWithSourceURL".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_stack_of_dynamic_script_with_source_url_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfDynamicScriptWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\nouter()\n%s".p();
    rt::local!(code, array<i8, 1024>);
    snprintf(span::from_array_mut(code), source, rt::va!(c"//# sourceURL=source_url".p()));
    check!(
        compile_run_with_origin_str_with_line_number(code.data_mut(), c"url".p(), 0, 0).is_undefined(),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 0)->IsUndefined()"
    );
    snprintf(span::from_array_mut(code), source, rt::va!(c"//@ sourceURL=source_url".p()));
    check!(
        compile_run_with_origin_str_with_line_number(code.data_mut(), c"url".p(), 0, 0).is_undefined(),
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 0)->IsUndefined()"
    );
}

pub static REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_with_source_url_in_stack_trace() {
    REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE.p().construct(
        Some(test_dynamic_with_source_url_in_stack_trace),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"DynamicWithSourceURLInStackTrace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE.p());
}

pub unsafe fn test_dynamic_with_source_url_in_stack_trace_string() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(context.isolate()));
    let source = c"function outer() {\n  function foo() {\n    FAIL.FAIL;\n  }\n  foo();\n}\nouter()\n%s".p();
    rt::local!(code, array<i8, 1024>);
    snprintf(span::from_array_mut(code), source, rt::va!(c"//# sourceURL=source_url".p()));
    rt::object!(try_catch = TryCatch::construct(context.isolate()));
    compile_run_with_origin_str_with_line_number(code.data_mut(), Ptr::new(rt::EMPTY.as_ptr()), 0, 0);
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    rt::object!(
        stack = Utf8Value::construct(
            context.isolate(),
            Ptr::to(&mut try_catch.stack_trace(context.local())).to_local_checked()
        )
    );
    check_not_null!(
        strstr((*stack).deref_mut(), c"at foo (source_url:3:5)".p()),
        c"(strstr(*stack, \"at foo (source_url:3:5)\")) != nullptr"
    );
}

pub static REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_with_source_url_in_stack_trace_string() {
    REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE_STRING.p().construct(
        Some(test_dynamic_with_source_url_in_stack_trace_string),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"DynamicWithSourceURLInStackTraceString".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_WITH_SOURCE_URL_IN_STACK_TRACE_STRING.p());
}

pub unsafe fn test_capture_stack_trace_for_stack_overflow() {
    // We must set v8_flags.stack_size before initializing the isolate.
    V8_FLAGS.stack_size.set(150);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    isolate.enter();
    {
        rt::object!(current = LocalContext::construct_with_isolate(isolate, Ptr::null(), Local::new(), Local::new()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::DETAILED);
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"(function f(x) { f(x+1); })(0)".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
    isolate.exit();
    isolate.dispose();
}

pub static REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_STACK_OVERFLOW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_capture_stack_trace_for_stack_overflow() {
    REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_STACK_OVERFLOW.p().construct(
        Some(test_capture_stack_trace_for_stack_overflow),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CaptureStackTraceForStackOverflow".p(),
        true,
        false,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAPTURE_STACK_TRACE_FOR_STACK_OVERFLOW.p());
}

pub unsafe fn analyze_script_name_in_stack(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let name = StackTrace::current_script_name_or_source_url(info.get_isolate());
    check!(!name.base.is_empty(), c"!name.IsEmpty()");
    check!(name.string_equals(v8_str(c"test.js".p())), c"name->StringEquals(v8_str(\"test.js\"))");
}

pub unsafe fn analyze_script_name_in_stack_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_script_name_in_stack(Ptr::new(p0))
}

pub unsafe fn test_current_script_name_or_source_url_name() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeScriptNameInStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_script_name_in_stack_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source = c"\n    function foo() {\n      AnalyzeScriptNameInStack();\n    }\n    foo();\n  ".p();
    check!(
        compile_run_with_origin_str(source, c"test.js".p()).is_undefined(),
        c"CompileRunWithOrigin(source, \"test.js\")->IsUndefined()"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_name_or_source_url_name() {
    REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_NAME.p().construct(
        Some(test_current_script_name_or_source_url_name),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptNameOrSourceURL_Name".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_NAME.p());
}

pub unsafe fn analyze_script_url_in_stack(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
    let name = StackTrace::current_script_name_or_source_url(info.get_isolate());
    check!(!name.base.is_empty(), c"!name.IsEmpty()");
    check!(name.string_equals(v8_str(c"foo.js".p())), c"name->StringEquals(v8_str(\"foo.js\"))");
}

pub unsafe fn analyze_script_url_in_stack_plain(p0: *const FunctionCallbackInfo<Value>) {
    analyze_script_url_in_stack(Ptr::new(p0))
}

pub unsafe fn test_current_script_name_or_source_url_source_url() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_isolate(
        isolate,
        c"AnalyzeScriptURLInStack".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            CcTest::isolate(),
            Some(analyze_script_url_in_stack_plain),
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
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let source =
        c"\n    function foo() {\n      AnalyzeScriptURLInStack();\n    }\n    foo();\n    //# sourceURL=foo.js\n  "
            .p();
    check!(
        compile_run_with_origin_str(source, Ptr::new(rt::EMPTY.as_ptr())).is_undefined(),
        c"CompileRunWithOrigin(source, \"\")->IsUndefined()"
    );
}

pub static REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_SOURCE_URL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_current_script_name_or_source_url_source_url() {
    REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_SOURCE_URL.p().construct(
        Some(test_current_script_name_or_source_url_source_url),
        c"../../test/cctest/test-api-stack-traces.cc".p(),
        c"CurrentScriptNameOrSourceURL_SourceURL".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CURRENT_SCRIPT_NAME_OR_SOURCE_URL_SOURCE_URL.p());
}
