// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-stack-traces.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_debug::{StackFrame, StackTrace, StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Integer, Number, String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
    UnboundScript,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{
    vector_DynamicScriptCompiledEvent, vector_PersistentScriptData, vector_ScriptData, vector_ScriptIdAndContext,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, strstr_i8_ptr_i8_ptr_f5909,
};
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_83201, base_CmpEQImpl_T_T_424_8b9dd,
};
use crate::src::base::strings::SNPrintF;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpNEImpl_i32_i32};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, CompileRun, CompileRunWithOrigin, CompileRunWithOrigin_i32, CompileWithOrigin,
    CompileWithOrigin_Local_String__i8_ptr_bool, LocalContext, RegisterThreadedTest, v8_str,
};

pub unsafe fn PrepareStackTrace42(
    context: Local<Context>,
    error: Local<Value>,
    trace: Local<Array>,
) -> MaybeLocal<Value> {
    MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Number>(Number::New_i32(CcTest::isolate(), 42))
}

pub unsafe fn PrepareStackTrace42_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Value> {
    PrepareStackTrace42(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn PrepareStackTraceThrow(
    context: Local<Context>,
    error: Local<Value>,
    trace: Local<Array>,
) -> MaybeLocal<Value> {
    let isolate = CcTest::isolate();
    let message = v8_str(c"42".as_ptr());
    Isolate::ThrowException(isolate, Exception::Error(message, Local::<Value>::new()));
    MaybeLocal::<Value>::new()
}

pub unsafe fn PrepareStackTraceThrow_plain(p0: usize, p1: usize, p2: usize) -> MaybeLocal<Value> {
    PrepareStackTraceThrow(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn TestIsolatePrepareStackTrace() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::SetPrepareStackTraceCallback(isolate, Some(PrepareStackTrace42_plain));
    let v = CompileRun(c"new Error().stack".as_ptr());
    rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Number>::op_arrow(&v.v8_As_const_432_fa655::<Number>()) as *const Value,
            LocalContext::local(context),
        )),
        42,
    );
    rt::check!(_cmp, V8_Fatal, c"v.As<v8::Number>()->Int32Value(context.local()).FromJust() == 42");
}

pub static register_IsolatePrepareStackTrace: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsolatePrepareStackTrace() {
    RegisterThreadedTest::ctor(
        register_IsolatePrepareStackTrace.p(),
        Some(TestIsolatePrepareStackTrace),
        c"IsolatePrepareStackTrace".as_ptr(),
    );
}

pub static register_test_IsolatePrepareStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsolatePrepareStackTrace() {
    CcTest::ctor(
        register_test_IsolatePrepareStackTrace.p(),
        Some(TestIsolatePrepareStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"IsolatePrepareStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsolatePrepareStackTrace.p());
}

pub unsafe fn TestIsolatePrepareStackTraceThrow() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::SetPrepareStackTraceCallback(isolate, Some(PrepareStackTraceThrow_plain));
    let v = CompileRun(c"try { new Error().stack } catch (e) { e }".as_ptr());
    rt::check!(Value::IsNativeError(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNativeError()");
    let message = Message::Get(Local::<Message>::op_arrow(&Exception::CreateMessage(isolate, v)));
    rt::check!(
        Value::StrictEquals(
            Local::<String_>::op_arrow(&raw const message) as *const Value,
            Local::<Value>::new_T_373::<String_>(v8_str(c"Uncaught Error: 42".as_ptr()))
        ),
        V8_Fatal,
        c"message->StrictEquals(v8_str(\"Uncaught Error: 42\"))"
    );
}

pub static register_IsolatePrepareStackTraceThrow: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsolatePrepareStackTraceThrow() {
    RegisterThreadedTest::ctor(
        register_IsolatePrepareStackTraceThrow.p(),
        Some(TestIsolatePrepareStackTraceThrow),
        c"IsolatePrepareStackTraceThrow".as_ptr(),
    );
}

pub static register_test_IsolatePrepareStackTraceThrow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsolatePrepareStackTraceThrow() {
    CcTest::ctor(
        register_test_IsolatePrepareStackTraceThrow.p(),
        Some(TestIsolatePrepareStackTraceThrow),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"IsolatePrepareStackTraceThrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsolatePrepareStackTraceThrow.p());
}

pub unsafe fn ThrowV8Exception(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::Fuzz();
    let foo = v8_str(c"foo".as_ptr());
    let message = v8_str(c"message".as_ptr());
    let error = Exception::Error(foo, Local::<Value>::new());
    rt::check!(Value::IsObject(Local::<Value>::op_arrow(&raw const error)), V8_Fatal, c"error->IsObject()");
    let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&error.v8_As_const_432_fa655::<Object>()),
                context,
                Local::<Value>::new_T_373::<String_>(message)
            ))),
            context,
            Local::<Value>::new_T_373::<String_>(foo)
        )),
        V8_Fatal,
        c"error.As<v8::Object>() ->Get(context, message) .ToLocalChecked() ->Equals(context, foo) .FromJust()"
    );
    Isolate::ThrowException(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        error,
    );
    ReturnValue::<Value>::SetUndefined(&mut FunctionCallbackInfo::<Value>::GetReturnValue::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
    >(info));
}

pub unsafe fn TestExceptionCreateMessage() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let foo_str = v8_str(c"foo".as_ptr());
    let message_str = v8_str(c"message".as_ptr());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(LocalContext::isolate(context), true, 10, StackTrace::kOverview);
    let fun = FunctionTemplate::New(
        LocalContext::isolate(context),
        Some(ThrowV8Exception),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let global = Context::Global(LocalContext::op_arrow(context));
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&raw const global), LocalContext::local(context), Local::<Value>::new_T_373::<String_>(v8_str(c"throwV8Exception".as_ptr())), Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const fun), LocalContext::local(context)))))), V8_Fatal, c"global ->Set(context.local(), v8_str(\"throwV8Exception\"), fun->GetFunction(context.local()).ToLocalChecked()) .FromJust()");
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, LocalContext::isolate(context));
    let _try_catch = rt::guard(try_catch);
    CompileRun(c"function f1() {\n  throwV8Exception();\n};\nf1();".as_ptr());
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    let mut error = TryCatch::Exception(try_catch);
    rt::check!(Value::IsObject(Local::<Value>::op_arrow(&raw const error)), V8_Fatal, c"error->IsObject()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&error.v8_As_const_432_fa655::<Object>()), LocalContext::local(context), Local::<Value>::new_T_373::<String_>(message_str)))), LocalContext::local(context), Local::<Value>::new_T_373::<String_>(foo_str))), V8_Fatal, c"error.As<v8::Object>() ->Get(context.local(), message_str) .ToLocalChecked() ->Equals(context.local(), foo_str) .FromJust()");
    let mut message = Exception::CreateMessage(LocalContext::isolate(context), error);
    rt::check!(!message.base.base.IsEmpty(), V8_Fatal, c"!message.IsEmpty()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetLineNumber(
            Local::<Message>::op_arrow(&raw const message),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == message->GetLineNumber(context.local()).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetStartColumn_Local_Context(
            Local::<Message>::op_arrow(&raw const message),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == message->GetStartColumn(context.local()).FromJust()");
    let mut stackTrace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    rt::check!(!stackTrace.base.base.IsEmpty(), V8_Fatal, c"!stackTrace.IsEmpty()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == stackTrace->GetFrameCount()");
    stackTrace = Exception::GetStackTrace(error);
    rt::check!(!stackTrace.base.base.IsEmpty(), V8_Fatal, c"!stackTrace.IsEmpty()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == stackTrace->GetFrameCount()");
    Isolate::SetCaptureStackTraceForUncaughtExceptions(
        LocalContext::isolate(context),
        false,
        10,
        StackTrace::kOverview,
    );
    // Now check message location when SetCaptureStackTraceForUncaughtExceptions
    // is false.
    TryCatch::Reset(try_catch);
    CompileRun(c"function f2() {\n  return throwV8Exception();\n};\nf2();".as_ptr());
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    error = TryCatch::Exception(try_catch);
    rt::check!(Value::IsObject(Local::<Value>::op_arrow(&raw const error)), V8_Fatal, c"error->IsObject()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&error.v8_As_const_432_fa655::<Object>()), LocalContext::local(context), Local::<Value>::new_T_373::<String_>(message_str)))), LocalContext::local(context), Local::<Value>::new_T_373::<String_>(foo_str))), V8_Fatal, c"error.As<v8::Object>() ->Get(context.local(), message_str) .ToLocalChecked() ->Equals(context.local(), foo_str) .FromJust()");
    message = Exception::CreateMessage(LocalContext::isolate(context), error);
    rt::check!(!message.base.base.IsEmpty(), V8_Fatal, c"!message.IsEmpty()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetLineNumber(
            Local::<Message>::op_arrow(&raw const message),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == message->GetLineNumber(context.local()).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        9,
        Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetStartColumn_Local_Context(
            Local::<Message>::op_arrow(&raw const message),
            LocalContext::local(context),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"9 == message->GetStartColumn(context.local()).FromJust()");
    // Should be empty stack trace.
    stackTrace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    rt::check!(stackTrace.base.base.IsEmpty(), V8_Fatal, c"stackTrace.IsEmpty()");
    rt::check!(
        Exception::GetStackTrace(error).base.base.IsEmpty(),
        V8_Fatal,
        c"v8::Exception::GetStackTrace(error).IsEmpty()"
    );
}

pub static register_ExceptionCreateMessage: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ExceptionCreateMessage() {
    RegisterThreadedTest::ctor(
        register_ExceptionCreateMessage.p(),
        Some(TestExceptionCreateMessage),
        c"ExceptionCreateMessage".as_ptr(),
    );
}

pub static register_test_ExceptionCreateMessage: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExceptionCreateMessage() {
    CcTest::ctor(
        register_test_ExceptionCreateMessage.p(),
        Some(TestExceptionCreateMessage),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"ExceptionCreateMessage".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ExceptionCreateMessage.p());
}

/// TODO(szuend): Re-enable as a threaded test once investigated and fixed.
/// THREADED_TEST(StackTrace) {
pub unsafe fn TestStackTrace() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let source: *const i8 = c"function foo() { FAIL.FAIL; }; foo();".as_ptr();
    let src = v8_str(source);
    let origin = v8_str(c"stack-trace-test".as_ptr());
    let mut script_source: ScriptCompiler_Source = {
        let mut t_1 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut t_1,
            Local::<Value>::new_T_373::<String_>(origin),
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
        ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            src,
            &raw mut t_1,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        )
    };
    let _script_source = rt::guard(&raw mut script_source);
    rt::check!(Script::Run(Local::<Script>::op_arrow(&UnboundScript::BindToCurrentContext(Local::<UnboundScript>::op_arrow(&MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(LocalContext::isolate(context), &raw mut script_source, ScriptCompiler::kNoCompileOptions, ScriptCompiler::kNoCacheNoReason))))), LocalContext::local(context)).IsEmpty(), V8_Fatal, c"v8::ScriptCompiler::CompileUnboundScript(context.isolate(), &script_source) .ToLocalChecked() ->BindToCurrentContext() ->Run(context.local()) .IsEmpty()");
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::local!(stack, String__Utf8Value);
    String__Utf8Value::ctor(
        stack,
        LocalContext::isolate(context),
        MaybeLocal::<Value>::ToLocalChecked(&mut TryCatch::StackTrace(try_catch, LocalContext::local(context))),
    );
    let _stack = rt::guard(stack);
    rt::check!(
        !strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(stack), c"at foo (stack-trace-test".as_ptr()).is_null(),
        V8_Fatal,
        c"(strstr(*stack, \"at foo (stack-trace-test\")) != nullptr"
    );
}

pub static register_test_StackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StackTrace() {
    CcTest::ctor(
        register_test_StackTrace.p(),
        Some(TestStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"StackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StackTrace.p());
}

/// Checks that a StackFrame has certain expected values.
pub unsafe fn checkStackFrame(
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
    rt::local!(func_name, String__Utf8Value);
    String__Utf8Value::ctor(
        func_name,
        CcTest::isolate(),
        Local::<Value>::new_T_373::<String_>(StackFrame::GetFunctionName(Local::<StackFrame>::op_arrow(
            &raw const frame,
        ))),
    );
    let _func_name = rt::guard(func_name);
    rt::local!(script_name, String__Utf8Value);
    String__Utf8Value::ctor(
        script_name,
        CcTest::isolate(),
        Local::<Value>::new_T_373::<String_>(StackFrame::GetScriptName(Local::<StackFrame>::op_arrow(
            &raw const frame,
        ))),
    );
    let _script_name = rt::guard(script_name);
    rt::local!(script_source, String__Utf8Value);
    String__Utf8Value::ctor(
        script_source,
        CcTest::isolate(),
        Local::<Value>::new_T_373::<String_>(StackFrame::GetScriptSource(Local::<StackFrame>::op_arrow(
            &raw const frame,
        ))),
    );
    let _script_source = rt::guard(script_source);
    rt::local!(script_source_mapping_url, String__Utf8Value);
    String__Utf8Value::ctor(
        script_source_mapping_url,
        CcTest::isolate(),
        Local::<Value>::new_T_373::<String_>(StackFrame::GetScriptSourceMappingURL(Local::<StackFrame>::op_arrow(
            &raw const frame,
        ))),
    );
    let _script_source_mapping_url = rt::guard(script_source_mapping_url);
    if String__Utf8Value::op_deref(script_name).is_null() {
        // The situation where there is no associated script, like for evals.
        rt::check!(expected_script_name.is_null(), V8_Fatal, c"(expected_script_name) == nullptr");
    } else {
        rt::check!(
            !strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(script_name), expected_script_name).is_null(),
            V8_Fatal,
            c"(strstr(*script_name, expected_script_name)) != nullptr"
        );
    }
    rt::check!(
        !strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(script_source), expected_script_source).is_null(),
        V8_Fatal,
        c"(strstr(*script_source, expected_script_source)) != nullptr"
    );
    if String__Utf8Value::op_deref(script_source_mapping_url).is_null() {
        rt::check!(
            expected_script_source_mapping_url.is_null(),
            V8_Fatal,
            c"(expected_script_source_mapping_url) == nullptr"
        );
    } else {
        rt::check!(
            !expected_script_source_mapping_url.is_null(),
            V8_Fatal,
            c"(expected_script_source_mapping_url) != nullptr"
        );
        rt::check!(
            !strstr_i8_ptr_i8_ptr_f5909(
                String__Utf8Value::op_deref(script_source_mapping_url),
                expected_script_source_mapping_url
            )
            .is_null(),
            V8_Fatal,
            c"(strstr(*script_source_mapping_url, expected_script_source_mapping_url)) != nullptr"
        );
    }
    if !StackFrame::GetFunctionName(Local::<StackFrame>::op_arrow(&raw const frame)).base.base.IsEmpty() {
        rt::check!(
            !strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(func_name), expected_func_name).is_null(),
            V8_Fatal,
            c"(strstr(*func_name, expected_func_name)) != nullptr"
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        expected_line_number,
        StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&raw const frame)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_line_number == frame->GetLineNumber()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        expected_column,
        StackFrame::GetColumn(Local::<StackFrame>::op_arrow(&raw const frame)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_column == frame->GetColumn()");
    let _cmp = CmpEQImpl_bool_bool(is_eval, StackFrame::IsEval(Local::<StackFrame>::op_arrow(&raw const frame)));
    rt::check!(_cmp, V8_Fatal, c"is_eval == frame->IsEval()");
    let _cmp =
        CmpEQImpl_bool_bool(is_constructor, StackFrame::IsConstructor(Local::<StackFrame>::op_arrow(&raw const frame)));
    rt::check!(_cmp, V8_Fatal, c"is_constructor == frame->IsConstructor()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        expected_source_position,
        StackFrame::GetSourcePosition(Local::<StackFrame>::op_arrow(&raw const frame)),
    );
    rt::check!(_cmp, V8_Fatal, c"expected_source_position == frame->GetSourcePosition()");
    rt::check!(
        StackFrame::IsUserJavaScript(Local::<StackFrame>::op_arrow(&raw const frame)),
        V8_Fatal,
        c"frame->IsUserJavaScript()"
    );
}

// Tests the C++ StackTrace API.

/// Test getting OVERVIEW information. Should ignore information that is not
/// script name, function name, line number, and column offset.
pub static overview_source_eval: rt::Global<*const i8> = rt::Global::new(c"new foo();".as_ptr());

pub static overview_source: rt::Global<*const i8> = rt::Global::new(c"function bar() {\n  var y; AnalyzeStackInNativeCode(1);\n}\nfunction foo() {\n\n  bar();\n}\n//# sourceMappingURL=http://foobar.com/overview.ts\nvar x;eval('new foo();');".as_ptr());

/// Test getting DETAILED information.
pub static detailed_source: rt::Global<*const i8> = rt::Global::new(
    c"function bat() {AnalyzeStackInNativeCode(2);\n}\n\nfunction baz() {\n  bat();\n}\neval('new baz();');".as_ptr(),
);

/// Test using function.name and function.displayName in stack trace
pub static function_name_source: rt::Const<[i8; 390]> = rt::Const::new(rt::chars(b"function bar(function_name, display_name, testGroup) {\n  var f = new Function(`AnalyzeStackInNativeCode(${testGroup});`);\n  if (function_name) {\n    Object.defineProperty(f, 'name', { value: function_name });\n  }\n  if (display_name) {\n    f.displayName = display_name;  }\n  f()\n}\nbar('function.name', undefined, 3);\nbar('function.name', 'function.displayName', 4);\nbar(239, undefined, 5);\n"));

/// Maybe it's a bit pathological to depend on the exact format of the wrapper
/// the Function constructor puts around it's input string. If this becomes a
/// hassle, maybe come up with some regex matching approach?
pub static function_name_source_anon3: rt::Const<[i8; 57]> =
    rt::Const::new(rt::chars(b"(function anonymous(\n) {\nAnalyzeStackInNativeCode(3);\n})"));

pub static function_name_source_anon4: rt::Const<[i8; 57]> =
    rt::Const::new(rt::chars(b"(function anonymous(\n) {\nAnalyzeStackInNativeCode(4);\n})"));

pub static function_name_source_anon5: rt::Const<[i8; 57]> =
    rt::Const::new(rt::chars(b"(function anonymous(\n) {\nAnalyzeStackInNativeCode(5);\n})"));

pub unsafe fn AnalyzeStackInNativeCode(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let origin: *const i8 = c"capture-stack-trace-test".as_ptr();
    let kOverviewTest: i32 = 1;
    let kDetailedTest: i32 = 2;
    let kFunctionName: i32 = 3;
    let kFunctionNameAndDisplayName: i32 = 4;
    let kFunctionNameIsNotString: i32 = 5;
    let _cmp = base_CmpEQImpl_T_T_424_52daf(FunctionCallbackInfo::<Value>::Length(info), 1);
    rt::check!(_cmp, V8_Fatal, c"info.Length() == 1");
    let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let testGroup = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
        Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)),
        context,
    ));
    if testGroup == kOverviewTest {
        let stackTrace = StackTrace::CurrentStackTrace(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            10,
            StackTrace::kOverview,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == stackTrace->GetFrameCount()");
        checkStackFrame(
            origin,
            *overview_source.p(),
            c"//foobar.com/overview.ts".as_ptr(),
            c"bar".as_ptr(),
            2,
            10,
            26,
            false,
            false,
            StackTrace::GetFrame(
                Local::<StackTrace>::op_arrow(&raw const stackTrace),
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                0,
            ),
        );
        checkStackFrame(
            origin,
            *overview_source.p(),
            c"//foobar.com/overview.ts".as_ptr(),
            c"foo".as_ptr(),
            6,
            3,
            77,
            false,
            true,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 1),
        );
        // This is the source string inside the eval which has the call to foo.
        checkStackFrame(
            std::ptr::null::<i8>(),
            c"new foo();".as_ptr(),
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            1,
            1,
            0,
            true,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 2),
        );
        // The last frame is an anonymous function which has the initial eval call.
        checkStackFrame(
            origin,
            *overview_source.p(),
            c"//foobar.com/overview.ts".as_ptr(),
            rt::EMPTY.as_ptr(),
            9,
            7,
            143,
            false,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 3),
        );
    } else if testGroup == kDetailedTest {
        let stackTrace = StackTrace::CurrentStackTrace(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            10,
            StackTrace::kDetailed,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == stackTrace->GetFrameCount()");
        checkStackFrame(
            origin,
            *detailed_source.p(),
            std::ptr::null::<i8>(),
            c"bat".as_ptr(),
            4,
            22,
            16,
            false,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 0),
        );
        checkStackFrame(
            origin,
            *detailed_source.p(),
            std::ptr::null::<i8>(),
            c"baz".as_ptr(),
            8,
            3,
            67,
            false,
            true,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 1),
        );
        let is_eval = true;
        // This is the source string inside the eval which has the call to baz.
        checkStackFrame(
            std::ptr::null::<i8>(),
            c"new baz();".as_ptr(),
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            1,
            1,
            0,
            is_eval,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 2),
        );
        // The last frame is an anonymous function which has the initial eval call.
        checkStackFrame(
            origin,
            *detailed_source.p(),
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            10,
            1,
            76,
            false,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 3),
        );
    } else if testGroup == kFunctionName {
        let stackTrace = StackTrace::CurrentStackTrace(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            5,
            StackTrace::kOverview,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == stackTrace->GetFrameCount()");
        checkStackFrame(
            std::ptr::null::<i8>(),
            function_name_source_anon3.p() as *const i8,
            std::ptr::null::<i8>(),
            c"function.name".as_ptr(),
            3,
            1,
            25,
            true,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 0),
        );
    } else if testGroup == kFunctionNameAndDisplayName {
        let stackTrace = StackTrace::CurrentStackTrace(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            5,
            StackTrace::kOverview,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == stackTrace->GetFrameCount()");
        checkStackFrame(
            std::ptr::null::<i8>(),
            function_name_source_anon4.p() as *const i8,
            std::ptr::null::<i8>(),
            c"function.name".as_ptr(),
            3,
            1,
            25,
            true,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 0),
        );
    } else if testGroup == kFunctionNameIsNotString {
        let stackTrace = StackTrace::CurrentStackTrace(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            5,
            StackTrace::kOverview,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == stackTrace->GetFrameCount()");
        checkStackFrame(
            std::ptr::null::<i8>(),
            function_name_source_anon5.p() as *const i8,
            std::ptr::null::<i8>(),
            rt::EMPTY.as_ptr(),
            3,
            1,
            25,
            true,
            false,
            StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stackTrace), isolate, 0),
        );
    }
}

pub unsafe fn TestCaptureStackTrace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let origin = v8_str(c"capture-stack-trace-test".as_ptr());
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackInNativeCode".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(AnalyzeStackInNativeCode),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let overview_src = v8_str(*overview_source.p());
    let mut script_source: ScriptCompiler_Source = {
        let mut t_1 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut t_1,
            Local::<Value>::new_T_373::<String_>(origin),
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
        ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            overview_src,
            &raw mut t_1,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        )
    };
    let _script_source = rt::guard(&raw mut script_source);
    let overview_result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&UnboundScript::BindToCurrentContext(Local::<UnboundScript>::op_arrow(
            &MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
                isolate,
                &raw mut script_source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            )),
        ))),
        LocalContext::local(context),
    ));
    rt::check!(!overview_result.base.base.IsEmpty(), V8_Fatal, c"!overview_result.IsEmpty()");
    rt::check!(
        Value::IsObject(Local::<Value>::op_arrow(&raw const overview_result)),
        V8_Fatal,
        c"overview_result->IsObject()"
    );
    let detailed_src = v8_str(*detailed_source.p());
    // Make the script using a non-zero line and column offset.
    rt::local!(detailed_origin, ScriptOrigin);
    ScriptOrigin::ctor(
        detailed_origin,
        Local::<Value>::new_T_373::<String_>(origin),
        3,
        5,
        false,
        -1,
        Local::<Value>::new(),
        false,
        false,
        false,
        Local::<Data>::new(),
    );
    let mut script_source2 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        detailed_src,
        detailed_origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _script_source2 = rt::guard(&raw mut script_source2);
    let detailed_script = MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
        isolate,
        &raw mut script_source2,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    ));
    let detailed_result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&UnboundScript::BindToCurrentContext(Local::<UnboundScript>::op_arrow(
            &raw const detailed_script,
        ))),
        LocalContext::local(context),
    ));
    rt::check!(!detailed_result.base.base.IsEmpty(), V8_Fatal, c"!detailed_result.IsEmpty()");
    rt::check!(
        Value::IsObject(Local::<Value>::op_arrow(&raw const detailed_result)),
        V8_Fatal,
        c"detailed_result->IsObject()"
    );
    let function_name_src = String_::NewFromUtf8Literal_i8_array_ref::<390, 390>(
        isolate,
        function_name_source.p(),
        new_string_type::kNormal,
    );
    let mut script_source3: ScriptCompiler_Source = {
        let mut t_2 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut t_2,
            Local::<Value>::new_T_373::<String_>(origin),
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
        ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            function_name_src,
            &raw mut t_2,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        )
    };
    let _script_source3 = rt::guard(&raw mut script_source3);
    let function_name_result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&UnboundScript::BindToCurrentContext(Local::<UnboundScript>::op_arrow(
            &MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
                isolate,
                &raw mut script_source3,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            )),
        ))),
        LocalContext::local(context),
    ));
    rt::check!(!function_name_result.base.base.IsEmpty(), V8_Fatal, c"!function_name_result.IsEmpty()");
}

pub static register_CaptureStackTrace: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_CaptureStackTrace() {
    RegisterThreadedTest::ctor(
        register_CaptureStackTrace.p(),
        Some(TestCaptureStackTrace),
        c"CaptureStackTrace".as_ptr(),
    );
}

pub static register_test_CaptureStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CaptureStackTrace() {
    CcTest::ctor(
        register_test_CaptureStackTrace.p(),
        Some(TestCaptureStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CaptureStackTrace.p());
}

pub static report_count: rt::Global<i32> = rt::Global::new(0);

/// Test uncaught exception
pub static uncaught_exception_source: rt::Const<[i8; 60]> =
    rt::Const::new(rt::chars(b"function foo() {\n  throw 1;\n};\nfunction bar() {\n  foo();\n};"));

pub unsafe fn StackTraceForUncaughtExceptionListener(message: Local<Message>, p2: Local<Value>) {
    *report_count.p() = (*report_count.p()).wrapping_add(1);
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == stack_trace->GetFrameCount()");
    checkStackFrame(
        c"origin".as_ptr(),
        uncaught_exception_source.p() as *const i8,
        std::ptr::null::<i8>(),
        c"foo".as_ptr(),
        2,
        3,
        19,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), CcTest::isolate(), 0),
    );
    checkStackFrame(
        c"origin".as_ptr(),
        uncaught_exception_source.p() as *const i8,
        std::ptr::null::<i8>(),
        c"bar".as_ptr(),
        5,
        3,
        50,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), CcTest::isolate(), 1),
    );
}

pub unsafe fn StackTraceForUncaughtExceptionListener_plain(p0: usize, p1: usize) {
    StackTraceForUncaughtExceptionListener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn TestCaptureStackTraceForUncaughtException() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::AddMessageListener(isolate, Some(StackTraceForUncaughtExceptionListener_plain), Local::<Value>::new());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRunWithOrigin(uncaught_exception_source.p() as *const i8, c"origin".as_ptr());
    let global = Context::Global(LocalContext::op_arrow(env));
    let trouble = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&raw const global),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
    ));
    rt::check!(Value::IsFunction(Local::<Value>::op_arrow(&raw const trouble)), V8_Fatal, c"trouble->IsFunction()");
    rt::check!(
        Function::Call(
            Function::Cast(Local::<Value>::op_deref(&raw const trouble)),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Object>(global),
            0,
            std::ptr::null_mut::<Local<Value>>()
        )
        .IsEmpty(),
        V8_Fatal,
        c"v8::Function::Cast(*trouble) ->Call(env.local(), global, 0, nullptr) .IsEmpty()"
    );
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(StackTraceForUncaughtExceptionListener_plain));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *report_count.p());
    rt::check!(_cmp, V8_Fatal, c"1 == report_count");
}

pub static register_test_CaptureStackTraceForUncaughtException: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CaptureStackTraceForUncaughtException() {
    CcTest::ctor(
        register_test_CaptureStackTraceForUncaughtException.p(),
        Some(TestCaptureStackTraceForUncaughtException),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForUncaughtException".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CaptureStackTraceForUncaughtException.p());
}

pub unsafe fn TestCaptureStackTraceForUncaughtExceptionHugeStackTraceLimit() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRun(c"function foo() { return new Error().stack; }\nfunction bar() { return foo(); }\nfunction stackWithLimit(limit) {\n  Error.stackTraceLimit = limit;\n  return bar();\n}\n".as_ptr());
    let expected = CompileRun(c"stackWithLimit(10)".as_ptr());
    rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const expected)), V8_Fatal, c"expected->IsString()");
    // For these limits, limit * CallSiteInfo::Fields::kCount overflows.
    {
        let mut t_1 = rt::room!([*const i8; 3]);
        *(&raw mut t_1 as *mut *const i8) = c"858993460".as_ptr();
        *(&raw mut t_1 as *mut *const i8).add(1) = c"858993461".as_ptr();
        *(&raw mut t_1 as *mut *const i8).add(2) = c"Infinity".as_ptr();
        let range_1 = initializer_list::<*const i8> { __begin_: &raw mut t_1 as *const *const i8, __size_: 3 };
        for limit in rt::values(range_1.begin(), range_1.end()) {
            let mut source = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(t_3.p(), c"stackWithLimit(".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    limit,
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut source,
                    t_2.live(),
                    c")".as_ptr(),
                );
            }
            let _source = rt::guard(&raw mut source);
            rt::check!(
                Value::StrictEquals(
                    Local::<Value>::op_arrow(&CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(
                        &raw const source
                    ))),
                    expected
                ),
                V8_Fatal,
                c"CompileRun(source.c_str())->StrictEquals(expected)"
            );
        }
    }
    // Small limits must still trim the stack trace.
    rt::check!(
        Value::IsTrue(Local::<Value>::op_arrow(&CompileRun(c"stackWithLimit(1).split('\\n').length === 2".as_ptr()))),
        V8_Fatal,
        c"CompileRun(\"stackWithLimit(1).split('\\\\n').length === 2\")->IsTrue()"
    );
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
}

pub static register_test_CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit() {
    CcTest::ctor(
        register_test_CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit.p(),
        Some(TestCaptureStackTraceForUncaughtExceptionHugeStackTraceLimit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CaptureStackTraceForUncaughtExceptionHugeStackTraceLimit.p());
}

/// Test uncaught exception in a setter
pub static uncaught_setter_exception_source: rt::Const<[i8; 272]> = rt::Const::new(rt::chars(b"var setters = ['column', 'lineNumber', 'scriptName',\n    'scriptNameOrSourceURL', 'functionName', 'isEval',\n    'isConstructor'];\nfor (let i = 0; i < setters.length; i++) {\n  let prop = setters[i];\n  Object.prototype.__defineSetter__(prop, function() { throw prop; });\n}\n"));

pub unsafe fn StackTraceForUncaughtExceptionAndSettersListener(message: Local<Message>, value: Local<Value>) {
    rt::check!(Value::IsObject(Local::<Value>::op_arrow(&raw const value)), V8_Fatal, c"value->IsObject()");
    let isolate = CcTest::isolate();
    let context = Isolate::GetCurrentContext(isolate);
    *report_count.p() = (*report_count.p()).wrapping_add(1);
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == stack_trace->GetFrameCount()");
    checkStackFrame(
        std::ptr::null::<i8>(),
        c"throw 'exception';".as_ptr(),
        std::ptr::null::<i8>(),
        std::ptr::null::<i8>(),
        1,
        1,
        0,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 0),
    );
    let stack_frame = StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 0);
    let object = Local::<Object>::v8_Cast_T_416_d5435::<Value>(value);
    rt::check!(Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&raw const object), context, Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<11, 11>(isolate, c"lineNumber".as_ptr() as *const [i8; 11], new_string_type::kNormal)), Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&raw const stack_frame))))).v8_IsNothing_const_179c1(), V8_Fatal, c"object ->Set(context, v8::String::NewFromUtf8Literal(isolate, \"lineNumber\"), v8::Integer::New(isolate, stack_frame->GetLineNumber())) .IsNothing()");
}

pub unsafe fn StackTraceForUncaughtExceptionAndSettersListener_plain(p0: usize, p1: usize) {
    StackTraceForUncaughtExceptionAndSettersListener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn TestCaptureStackTraceForUncaughtExceptionAndSetters() {
    *report_count.p() = 0;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Object::New(isolate);
    Isolate::AddMessageListener(
        isolate,
        Some(StackTraceForUncaughtExceptionAndSettersListener_plain),
        Local::<Value>::new_T_373::<Object>(object),
    );
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 1024, StackTrace::kDetailed);
    CompileRun(uncaught_setter_exception_source.p() as *const i8);
    CompileRun(c"throw 'exception';".as_ptr());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(StackTraceForUncaughtExceptionAndSettersListener_plain));
    rt::check!(Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&raw const object), Isolate::GetCurrentContext(isolate), Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<11, 11>(isolate, c"lineNumber".as_ptr() as *const [i8; 11], new_string_type::kNormal)))))), V8_Fatal, c"object ->Get(isolate->GetCurrentContext(), v8::String::NewFromUtf8Literal(isolate, \"lineNumber\")) .ToLocalChecked() ->IsUndefined()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(*report_count.p(), 1);
    rt::check!(_cmp, V8_Fatal, c"report_count == 1");
}

pub static register_test_CaptureStackTraceForUncaughtExceptionAndSetters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CaptureStackTraceForUncaughtExceptionAndSetters() {
    CcTest::ctor(
        register_test_CaptureStackTraceForUncaughtExceptionAndSetters.p(),
        Some(TestCaptureStackTraceForUncaughtExceptionAndSetters),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForUncaughtExceptionAndSetters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CaptureStackTraceForUncaughtExceptionAndSetters.p());
}

pub static functions_with_function_name: rt::Const<[i8; 435]> = rt::Const::new(rt::chars(b"function gen(name, counter) {\n  var f = function foo() {\n    if (counter === 0)\n      throw 1;\n    gen(name, counter - 1)();\n  };\n  if (counter == 3) {\n    Object.defineProperty(f, 'name', {get: function(){ throw 239; }});\n  } else {\n    Object.defineProperty(f, 'name', {writable:true});\n    if (counter == 2)\n      f.name = 42;\n    else\n      f.name = name + ':' + counter;\n  }\n  return f;\n};//# sourceMappingURL=local/functional.sc"));

pub static functions_with_function_name_caller: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"gen('foo', 3)();"));

pub unsafe fn StackTraceFunctionNameListener(message: Local<Message>, p2: Local<Value>) {
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    let isolate = CcTest::isolate();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        5,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace)),
    );
    rt::check!(_cmp, V8_Fatal, c"5 == stack_trace->GetFrameCount()");
    checkStackFrame(
        c"origin".as_ptr(),
        functions_with_function_name.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo:0".as_ptr(),
        4,
        7,
        86,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 0),
    );
    checkStackFrame(
        c"origin".as_ptr(),
        functions_with_function_name.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo:1".as_ptr(),
        5,
        27,
        121,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 1),
    );
    checkStackFrame(
        c"origin".as_ptr(),
        functions_with_function_name.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo".as_ptr(),
        5,
        27,
        121,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 2),
    );
    checkStackFrame(
        c"origin".as_ptr(),
        functions_with_function_name.p() as *const i8,
        c"local/functional.sc".as_ptr(),
        c"foo".as_ptr(),
        5,
        27,
        121,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 3),
    );
    checkStackFrame(
        c"origin".as_ptr(),
        functions_with_function_name_caller.p() as *const i8,
        std::ptr::null::<i8>(),
        rt::EMPTY.as_ptr(),
        1,
        14,
        13,
        false,
        false,
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack_trace), isolate, 4),
    );
}

pub unsafe fn StackTraceFunctionNameListener_plain(p0: usize, p1: usize) {
    StackTraceFunctionNameListener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn TestGetStackTraceContainsFunctionsWithFunctionName() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    CompileRunWithOrigin(functions_with_function_name.p() as *const i8, c"origin".as_ptr());
    Isolate::AddMessageListener(isolate, Some(StackTraceFunctionNameListener_plain), Local::<Value>::new());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRunWithOrigin(functions_with_function_name_caller.p() as *const i8, c"origin".as_ptr());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(StackTraceFunctionNameListener_plain));
}

pub static register_test_GetStackTraceContainsFunctionsWithFunctionName: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_GetStackTraceContainsFunctionsWithFunctionName() {
    CcTest::ctor(
        register_test_GetStackTraceContainsFunctionsWithFunctionName.p(),
        Some(TestGetStackTraceContainsFunctionsWithFunctionName),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"GetStackTraceContainsFunctionsWithFunctionName".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_GetStackTraceContainsFunctionsWithFunctionName.p());
}

pub unsafe fn RethrowStackTraceHandler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    rt::check!(!stack_trace.base.base.IsEmpty(), V8_Fatal, c"!stack_trace.IsEmpty()");
    let frame_count = StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, frame_count);
    rt::check!(_cmp, V8_Fatal, c"3 == frame_count");
    let mut line_number: [i32; 3] = [1, 2, 5];
    for i in 0..frame_count {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *(&raw mut line_number as *mut i32).offset(i as isize),
            StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
                Local::<StackTrace>::op_arrow(&raw const stack_trace),
                CcTest::isolate(),
                i as u32,
            ))),
        );
        rt::check!(_cmp, V8_Fatal, c"line_number[i] == stack_trace->GetFrame(CcTest::isolate(), i)->GetLineNumber()");
    }
}

pub unsafe fn RethrowStackTraceHandler_plain(p0: usize, p1: usize) {
    RethrowStackTraceHandler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that we only return the stack trace at the site where the exception
/// is first thrown (not where it is rethrown).
pub unsafe fn TestRethrowStackTrace() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // We make sure that
    // - the stack trace of the ReferenceError in g() is reported.
    // - the stack trace is not overwritten when e1 is rethrown by t().
    // - the stack trace of e2 does not overwrite that of e1.
    let source: *const i8 = c"function g() { error; }          \nfunction f() { g(); }            \nfunction t(e) { throw e; }       \ntry {                            \n  f();                           \n} catch (e1) {                   \n  try {                          \n    error;                       \n  } catch (e2) {                 \n    t(e1);                       \n  }                              \n}                                \n".as_ptr();
    Isolate::AddMessageListener(isolate, Some(RethrowStackTraceHandler_plain), Local::<Value>::new());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRun(source);
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(RethrowStackTraceHandler_plain));
}

pub static register_test_RethrowStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RethrowStackTrace() {
    CcTest::ctor(
        register_test_RethrowStackTrace.p(),
        Some(TestRethrowStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RethrowStackTrace.p());
}

pub unsafe fn RethrowPrimitiveStackTraceHandler(message: Local<Message>, data: Local<Value>) {
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    rt::check!(!stack_trace.base.base.IsEmpty(), V8_Fatal, c"!stack_trace.IsEmpty()");
    let frame_count = StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, frame_count);
    rt::check!(_cmp, V8_Fatal, c"2 == frame_count");
    let mut line_number: [i32; 2] = [3, 7];
    for i in 0..frame_count {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *(&raw mut line_number as *mut i32).offset(i as isize),
            StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
                Local::<StackTrace>::op_arrow(&raw const stack_trace),
                CcTest::isolate(),
                i as u32,
            ))),
        );
        rt::check!(_cmp, V8_Fatal, c"line_number[i] == stack_trace->GetFrame(CcTest::isolate(), i)->GetLineNumber()");
    }
}

pub unsafe fn RethrowPrimitiveStackTraceHandler_plain(p0: usize, p1: usize) {
    RethrowPrimitiveStackTraceHandler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that we do not recognize identity for primitive exceptions.
pub unsafe fn TestRethrowPrimitiveStackTrace() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // We do not capture stack trace for non Error objects on creation time.
    // Instead, we capture the stack trace on last throw.
    let source: *const i8 = c"function g() { throw 404; }      \nfunction f() { g(); }            \nfunction t(e) { throw e; }       \ntry {                            \n  f();                           \n} catch (e1) {                   \n  t(e1)                          \n}                                \n".as_ptr();
    Isolate::AddMessageListener(isolate, Some(RethrowPrimitiveStackTraceHandler_plain), Local::<Value>::new());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRun(source);
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(RethrowPrimitiveStackTraceHandler_plain));
}

pub static register_test_RethrowPrimitiveStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RethrowPrimitiveStackTrace() {
    CcTest::ctor(
        register_test_RethrowPrimitiveStackTrace.p(),
        Some(TestRethrowPrimitiveStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowPrimitiveStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RethrowPrimitiveStackTrace.p());
}

pub unsafe fn RethrowExistingStackTraceHandler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    rt::check!(!stack_trace.base.base.IsEmpty(), V8_Fatal, c"!stack_trace.IsEmpty()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == stack_trace->GetFrameCount()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
            Local::<StackTrace>::op_arrow(&raw const stack_trace),
            CcTest::isolate(),
            0,
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == stack_trace->GetFrame(CcTest::isolate(), 0)->GetLineNumber()");
}

pub unsafe fn RethrowExistingStackTraceHandler_plain(p0: usize, p1: usize) {
    RethrowExistingStackTraceHandler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that the stack trace is captured when the error object is created and
/// not where it is thrown.
pub unsafe fn TestRethrowExistingStackTrace() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source: *const i8 = c"var e = new Error();           \nthrow e;                       \n".as_ptr();
    Isolate::AddMessageListener(isolate, Some(RethrowExistingStackTraceHandler_plain), Local::<Value>::new());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRun(source);
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(RethrowExistingStackTraceHandler_plain));
}

pub static register_test_RethrowExistingStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RethrowExistingStackTrace() {
    CcTest::ctor(
        register_test_RethrowExistingStackTrace.p(),
        Some(TestRethrowExistingStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowExistingStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RethrowExistingStackTrace.p());
}

pub unsafe fn RethrowBogusErrorStackTraceHandler(message: Local<Message>, data: Local<Value>) {
    // Use the frame where JavaScript is called from.
    let stack_trace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
    rt::check!(!stack_trace.base.base.IsEmpty(), V8_Fatal, c"!stack_trace.IsEmpty()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack_trace)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == stack_trace->GetFrameCount()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
            Local::<StackTrace>::op_arrow(&raw const stack_trace),
            CcTest::isolate(),
            0,
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == stack_trace->GetFrame(CcTest::isolate(), 0)->GetLineNumber()");
}

pub unsafe fn RethrowBogusErrorStackTraceHandler_plain(p0: usize, p1: usize) {
    RethrowBogusErrorStackTraceHandler(rt::same_bytes(p0), rt::same_bytes(p1))
}

/// Test that the stack trace is captured where the bogus Error object is created
/// and not where it is thrown.
pub unsafe fn TestRethrowBogusErrorStackTrace() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source: *const i8 = c"var e = {__proto__: new Error()} \nthrow e.__proto__;               \n".as_ptr();
    Isolate::AddMessageListener(isolate, Some(RethrowBogusErrorStackTraceHandler_plain), Local::<Value>::new());
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    CompileRun(source);
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, false, 10, StackTrace::kOverview);
    Isolate::RemoveMessageListeners(isolate, Some(RethrowBogusErrorStackTraceHandler_plain));
}

pub static register_test_RethrowBogusErrorStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RethrowBogusErrorStackTrace() {
    CcTest::ctor(
        register_test_RethrowBogusErrorStackTrace.p(),
        Some(TestRethrowBogusErrorStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"RethrowBogusErrorStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RethrowBogusErrorStackTrace.p());
}

pub unsafe fn AnalyzeStackOfEvalWithSourceURL(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let stackTrace = StackTrace::CurrentStackTrace(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        10,
        StackTrace::kDetailed,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        5,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
    );
    rt::check!(_cmp, V8_Fatal, c"5 == stackTrace->GetFrameCount()");
    let url = v8_str(c"eval_url".as_ptr());
    for i in 0..3i32 {
        let name = StackFrame::GetScriptNameOrSourceURL(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
            Local::<StackTrace>::op_arrow(&raw const stackTrace),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            i as u32,
        )));
        rt::check!(!name.base.base.IsEmpty(), V8_Fatal, c"!name.IsEmpty()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<String_>::op_arrow(&raw const url) as *const Value,
                Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
                Local::<Value>::new_T_373::<String_>(name)
            )),
            V8_Fatal,
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn TestSourceURLInStackTrace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackOfEvalWithSourceURL".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(AnalyzeStackOfEvalWithSourceURL),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfEvalWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\neval('(' + outer +')()%s');".as_ptr();
    rt::local!(code, __Cr_array_b7f31<i8, 1024>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//# sourceURL=eval_url".as_ptr()),
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRun(__Cr_array_b7f31::<i8, 1024>::data(code)))),
        V8_Fatal,
        c"CompileRun(code.data())->IsUndefined()"
    );
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//@ sourceURL=eval_url".as_ptr()),
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRun(__Cr_array_b7f31::<i8, 1024>::data(code)))),
        V8_Fatal,
        c"CompileRun(code.data())->IsUndefined()"
    );
}

pub static register_test_SourceURLInStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SourceURLInStackTrace() {
    CcTest::ctor(
        register_test_SourceURLInStackTrace.p(),
        Some(TestSourceURLInStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"SourceURLInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SourceURLInStackTrace.p());
}

pub static scriptIdInStack: rt::Global<[i32; 2]> = rt::Global::zeroed();

pub unsafe fn AnalyzeScriptIdInStack(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let stackTrace = StackTrace::CurrentStackTrace(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        10,
        StackTrace::kScriptId,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == stackTrace->GetFrameCount()");
    for i in 0..2i32 {
        *(scriptIdInStack.p() as *mut i32).offset(i as isize) =
            StackFrame::GetScriptId(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
                Local::<StackTrace>::op_arrow(&raw const stackTrace),
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                i as u32,
            )));
    }
}

pub unsafe fn TestScriptIdInStackTrace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeScriptIdInStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(AnalyzeScriptIdInStack),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let scriptSource = v8_str(c"function foo() {\n  AnalyzeScriptIdInStack();}\nfoo();\n".as_ptr());
    let script = CompileWithOrigin_Local_String__i8_ptr_bool(scriptSource, c"test".as_ptr(), false);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    for i in 0..2i32 {
        let _cmp = CmpNEImpl_i32_i32(*(scriptIdInStack.p() as *mut i32).offset(i as isize), Message::kNoScriptIdInfo);
        rt::check!(_cmp, V8_Fatal, c"scriptIdInStack[i] != v8::Message::kNoScriptIdInfo");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *(scriptIdInStack.p() as *mut i32).offset(i as isize),
            Script::ScriptId(Local::<Script>::op_arrow(&raw const script)),
        );
        rt::check!(_cmp, V8_Fatal, c"scriptIdInStack[i] == script->ScriptId()");
    }
}

pub static register_test_ScriptIdInStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ScriptIdInStackTrace() {
    CcTest::ctor(
        register_test_ScriptIdInStackTrace.p(),
        Some(TestScriptIdInStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"ScriptIdInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ScriptIdInStackTrace.p());
}

pub static currentScriptId: rt::Global<i32> = rt::Global::new(-1);

pub unsafe fn AnalyzeCurrentScriptIdInStack(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    *currentScriptId.p() = StackTrace::CurrentScriptId(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
}

pub unsafe fn TestCurrentScriptId_Id() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeCurrentScriptIdInStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            CcTest::isolate(),
            Some(AnalyzeCurrentScriptIdInStack),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 =
        c"\n    function foo() {\n      AnalyzeCurrentScriptIdInStack();\n    }\n    foo();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"test".as_ptr(), false);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        *currentScriptId.p(),
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script)),
    );
    rt::check!(_cmp, V8_Fatal, c"currentScriptId == script->ScriptId()");
    // When nothing is on the stack, we should get the default response.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Message::kNoScriptIdInfo, StackTrace::CurrentScriptId(CcTest::isolate()));
    rt::check!(_cmp, V8_Fatal, c"v8::Message::kNoScriptIdInfo == v8::StackTrace::CurrentScriptId(CcTest::isolate())");
}

pub static register_test_CurrentScriptId_Id: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptId_Id() {
    CcTest::ctor(
        register_test_CurrentScriptId_Id.p(),
        Some(TestCurrentScriptId_Id),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptId_Id".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptId_Id.p());
}

pub static expectedFrames: rt::Global<vector_ScriptIdAndContext> = rt::Global::zeroed();

pub unsafe fn start_expectedFrames() {
    rt::at_exit!(expectedFrames.p());
}

pub unsafe fn CaptureStackIdsAndContexts(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut frame_limit: i32 = 10;
    // Was a frame limit specified in script?
    if FunctionCallbackInfo::<Value>::Length(info) == 1 {
        frame_limit = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            context,
        ));
    }
    let _cmp = CmpLEImpl_i32_i32(frame_limit, 10);
    rt::check!(_cmp, V8_Fatal, c"frame_limit <= 10");
    rt::local!(results, vector_ScriptIdAndContext);
    vector_ScriptIdAndContext::__Cr_ctor_usize_f7b32(results, 10);
    let _results = rt::guard(results);
    let result_span = StackTrace::CurrentScriptIdsAndContexts(
        isolate,
        <__Cr_span_af3c9<StackTrace_ScriptIdAndContext>>::__Cr_new_T_usize_439_06eeb(
            vector_ScriptIdAndContext::data(results),
            frame_limit as usize,
        ),
    );
    let _cmp = CmpEQImpl_usize_usize(result_span.size(), vector_ScriptIdAndContext::size(expectedFrames.p()));
    rt::check!(_cmp, V8_Fatal, c"result_span.size() == expectedFrames.size()");
    for i in 0..result_span.size() {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*result_span.__Cr_op_index_usize_const_83f89(i)).id,
            (*vector_ScriptIdAndContext::op_index(expectedFrames.p(), i)).id,
        );
        rt::check!(_cmp, V8_Fatal, c"result_span[i].id == expectedFrames[i].id");
        let _cmp = base_CmpEQImpl_T_T_424_8b9dd::<Context, Context>(
            &raw const (*result_span.__Cr_op_index_usize_const_83f89(i)).context,
            &raw const (*vector_ScriptIdAndContext::op_index(expectedFrames.p(), i)).context,
        );
        rt::check!(_cmp, V8_Fatal, c"result_span[i].context == expectedFrames[i].context");
    }
}

/// Verify that `CurrentScriptIdsAndContexts` will follow an `eval`to the script
/// id that initiated the `eval`.
pub unsafe fn TestCurrentScriptIdsAndContexts_FollowsEval() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function test() { eval('CaptureStack()'); } test();".as_ptr();
    let script = CompileWithOrigin(source, c"origin_script".as_ptr(), false);
    // 0: The eval function which calls CaptureStack
    // 1: The test() function
    // 2: The top-level function
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    {
        let mut t_2 = rt::room!(StackTrace_ScriptIdAndContext);
        rt::temp!(t_1, vector_ScriptIdAndContext);
        vector_ScriptIdAndContext::__Cr_ctor_usize_T_653eb(t_1.p(), 3, {
            t_2 = StackTrace_ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) };
            &raw const t_2
        });
        vector_ScriptIdAndContext::__Cr_op_assign_T_3184f(expectedFrames.p(), t_1.live());
    }
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static register_test_CurrentScriptIdsAndContexts_FollowsEval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_FollowsEval() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_FollowsEval.p(),
        Some(TestCurrentScriptIdsAndContexts_FollowsEval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FollowsEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_FollowsEval.p());
}

/// Verify that `CurrentScriptIdsAndContexts` will follow the `new Function`
/// constructor back to the script id that initiated the creation.
pub unsafe fn TestCurrentScriptIdsAndContexts_FollowsNewFunction() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 =
        c"function test() {  var dynamicFn = new Function('CaptureStack()');  dynamicFn();} test();".as_ptr();
    let script = CompileWithOrigin(source, c"origin_script_new_fn".as_ptr(), false);
    // 0: The dynamic function which calls CaptureStack
    // 1: The test() function
    // 2: The top-level function
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    {
        let mut t_2 = rt::room!(StackTrace_ScriptIdAndContext);
        rt::temp!(t_1, vector_ScriptIdAndContext);
        vector_ScriptIdAndContext::__Cr_ctor_usize_T_653eb(t_1.p(), 3, {
            t_2 = StackTrace_ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) };
            &raw const t_2
        });
        vector_ScriptIdAndContext::__Cr_op_assign_T_3184f(expectedFrames.p(), t_1.live());
    }
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static register_test_CurrentScriptIdsAndContexts_FollowsNewFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_FollowsNewFunction() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_FollowsNewFunction.p(),
        Some(TestCurrentScriptIdsAndContexts_FollowsNewFunction),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FollowsNewFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_FollowsNewFunction.p());
}

/// Verify that `CurrentScriptIdsAndContexts` will follow an `eval`to the script
/// id that initiated the `eval`, even through nested evals.
pub unsafe fn TestCurrentScriptIdsAndContexts_FollowsNestedEval() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 =
        c"\n    function test() {\n      eval(\"eval(\\\"CaptureStack();\\\")\");\n    }\n    test();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"origin_script".as_ptr(), false);
    // The stack should have 2 eval frames and a test() frame.
    // All should point back to the original script ID.
    // 0: Outer eval
    // 1: Inner eval
    // 2: Test function
    // 3: Top-level function
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    {
        let mut t_2 = rt::room!(StackTrace_ScriptIdAndContext);
        rt::temp!(t_1, vector_ScriptIdAndContext);
        vector_ScriptIdAndContext::__Cr_ctor_usize_T_653eb(t_1.p(), 4, {
            t_2 = StackTrace_ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) };
            &raw const t_2
        });
        vector_ScriptIdAndContext::__Cr_op_assign_T_3184f(expectedFrames.p(), t_1.live());
    }
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static register_test_CurrentScriptIdsAndContexts_FollowsNestedEval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_FollowsNestedEval() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_FollowsNestedEval.p(),
        Some(TestCurrentScriptIdsAndContexts_FollowsNestedEval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FollowsNestedEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_FollowsNestedEval.p());
}

/// Verify that stacks with multiple contexts show up appropriately.
pub unsafe fn TestCurrentScriptIdsAndContexts_CrossContextScripting() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context_a, LocalContext);
    LocalContext::ctor(context_a, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context_a = rt::guard(context_a);
    rt::local!(context_b, LocalContext);
    LocalContext::ctor(context_b, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context_b = rt::guard(context_b);
    // Give the contexts a shared security token.
    let shared_token = v8_str(c"https://example.com".as_ptr());
    Context::SetSecurityToken(LocalContext::op_arrow(context_a), Local::<Value>::new_T_373::<String_>(shared_token));
    Context::SetSecurityToken(LocalContext::op_arrow(context_b), Local::<Value>::new_T_373::<String_>(shared_token));
    // Define a method in the first context, that will later be called from the
    // second.
    let actor_function: Local<Function>;
    let script_a_id: i32;
    {
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, LocalContext::local(context_a));
        let _context_scope = rt::guard(context_scope);
        let source_a: *const i8 = c"function publicMethod() { CaptureStack(); }".as_ptr();
        let script_a = CompileWithOrigin(source_a, c"script_a".as_ptr(), false);
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script_a),
            LocalContext::local(context_a),
        ));
        script_a_id =
            UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
                Local::<Script>::op_arrow(&raw const script_a),
            )));
        actor_function = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context_a))),
            LocalContext::local(context_a),
            Local::<Value>::new_T_373::<String_>(v8_str(c"publicMethod".as_ptr())),
        ))
        .v8_As_const_432_fa655::<Function>();
    }
    // The second context's script, which calls into the first.
    let script_b_id: i32;
    {
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, LocalContext::local(context_b));
        let _context_scope_2 = rt::guard(context_scope);
        // Inject actor into B
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context_b))),
            LocalContext::local(context_b),
            Local::<Value>::new_T_373::<String_>(v8_str(c"publicMethod".as_ptr())),
            Local::<Value>::new_T_373::<Function>(actor_function),
        ));
        // Wrap the call in a function to ensure a visible stack frame in Context B
        let source_b: *const i8 = c"function foo() { publicMethod.call(globalThis); } foo();".as_ptr();
        let script_b = CompileWithOrigin(source_b, c"script_b".as_ptr(), false);
        // frame 0: context a: publicMethod()
        // frame 1: context b: foo()
        // frame 2: context b: top-level
        script_b_id =
            UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
                Local::<Script>::op_arrow(&raw const script_b),
            )));
        vector_ScriptIdAndContext::__Cr_op_assign_T_fb119(
            expectedFrames.p(),
            initializer_list::<StackTrace_ScriptIdAndContext> {
                __begin_: &[
                    StackTrace_ScriptIdAndContext { id: script_a_id, context: LocalContext::local(context_a) },
                    StackTrace_ScriptIdAndContext { id: script_b_id, context: LocalContext::local(context_b) },
                    StackTrace_ScriptIdAndContext { id: script_b_id, context: LocalContext::local(context_b) },
                ] as *const [StackTrace_ScriptIdAndContext; 3]
                    as *const StackTrace_ScriptIdAndContext,
                __size_: 3,
            },
        );
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script_b),
            LocalContext::local(context_b),
        ));
    }
}

pub static register_test_CurrentScriptIdsAndContexts_CrossContextScripting: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_CrossContextScripting() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_CrossContextScripting.p(),
        Some(TestCurrentScriptIdsAndContexts_CrossContextScripting),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_CrossContextScripting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_CrossContextScripting.p());
}

/// Ensure that the stack walk honors the provided frame limit.
pub unsafe fn TestCurrentScriptIdsAndContexts_FrameLimit() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"\n    function a() { b(); }\n    function b() { c(); }\n    function c() { d(); }\n    function d() { CaptureStack(3); }  // frame limit 3 set here.\n    a();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"limit_test".as_ptr(), false);
    // Even though the stack is ~5 frames deep (d, c, b, a, global),
    // we specifically requested a limit of 3.
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    {
        let mut t_2 = rt::room!(StackTrace_ScriptIdAndContext);
        rt::temp!(t_1, vector_ScriptIdAndContext);
        vector_ScriptIdAndContext::__Cr_ctor_usize_T_653eb(t_1.p(), 3, {
            t_2 = StackTrace_ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) };
            &raw const t_2
        });
        vector_ScriptIdAndContext::__Cr_op_assign_T_3184f(expectedFrames.p(), t_1.live());
    }
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static register_test_CurrentScriptIdsAndContexts_FrameLimit: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_FrameLimit() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_FrameLimit.p(),
        Some(TestCurrentScriptIdsAndContexts_FrameLimit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_FrameLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_FrameLimit.p());
}

pub unsafe fn TestCurrentScriptIdsAndContexts_ZeroLimit() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    vector_ScriptIdAndContext::__Cr_op_assign_T_fb119(
        expectedFrames.p(),
        initializer_list::<StackTrace_ScriptIdAndContext>::new(),
    );
    // This should not crash and should return a span of size 0
    CompileRun(c"CaptureStack(0);".as_ptr());
}

pub static register_test_CurrentScriptIdsAndContexts_ZeroLimit: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_ZeroLimit() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_ZeroLimit.p(),
        Some(TestCurrentScriptIdsAndContexts_ZeroLimit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_ZeroLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_ZeroLimit.p());
}

pub unsafe fn TestCurrentScriptIdsAndContexts_SkipsBuiltins() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function userFunc() { CaptureStack(); } [1].forEach(userFunc);".as_ptr();
    let script = CompileWithOrigin(source, c"builtin_test".as_ptr(), false);
    // The full stack should look like:
    // [userFunc (JS), forEach (Builtin), top-level (JS)]
    // However, we should skip over the forEach builtin.
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    {
        let mut t_2 = rt::room!(StackTrace_ScriptIdAndContext);
        rt::temp!(t_1, vector_ScriptIdAndContext);
        vector_ScriptIdAndContext::__Cr_ctor_usize_T_653eb(t_1.p(), 2, {
            t_2 = StackTrace_ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) };
            &raw const t_2
        });
        vector_ScriptIdAndContext::__Cr_op_assign_T_3184f(expectedFrames.p(), t_1.live());
    }
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static register_test_CurrentScriptIdsAndContexts_SkipsBuiltins: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_SkipsBuiltins() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_SkipsBuiltins.p(),
        Some(TestCurrentScriptIdsAndContexts_SkipsBuiltins),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_SkipsBuiltins".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_SkipsBuiltins.p());
}

pub unsafe fn TestCurrentScriptIdsAndContexts_BoundFunction() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureStackIdsAndContexts),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"\n    function target() { CaptureStack(); }\n    const bound = target.bind(null);\n    function caller() { bound(); }\n    caller();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"bound_test".as_ptr(), false);
    // Should see: target, caller, global script.
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    {
        let mut t_2 = rt::room!(StackTrace_ScriptIdAndContext);
        rt::temp!(t_1, vector_ScriptIdAndContext);
        vector_ScriptIdAndContext::__Cr_ctor_usize_T_653eb(t_1.p(), 3, {
            t_2 = StackTrace_ScriptIdAndContext { id: expected_id, context: LocalContext::local(context) };
            &raw const t_2
        });
        vector_ScriptIdAndContext::__Cr_op_assign_T_3184f(expectedFrames.p(), t_1.live());
    }
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
}

pub static register_test_CurrentScriptIdsAndContexts_BoundFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptIdsAndContexts_BoundFunction() {
    CcTest::ctor(
        register_test_CurrentScriptIdsAndContexts_BoundFunction.p(),
        Some(TestCurrentScriptIdsAndContexts_BoundFunction),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptIdsAndContexts_BoundFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptIdsAndContexts_BoundFunction.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentScriptData {
    pub id: i32,
    pub function: Global<Function>,
    pub context: Global<Context>,
}

impl rt::Destroy for PersistentScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentScriptData) { PersistentScriptData::dtor(this) }
}

impl PersistentScriptData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).id = (*p1).id;
        Global::<Function>::ctor(&raw mut (*this).function, &raw mut (*p1).function);
        Global::<Context>::ctor(&raw mut (*this).context, &raw mut (*p1).context);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global::<Context>::dtor(&raw mut (*this).context);
        Global::<Function>::dtor(&raw mut (*this).function);
    }
}

pub static capturedFramesScriptData: rt::Global<vector_PersistentScriptData> = rt::Global::zeroed();

pub unsafe fn start_capturedFramesScriptData() {
    rt::at_exit!(capturedFramesScriptData.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedFramesScope {
    pub _empty: u8,
}

impl rt::Destroy for CapturedFramesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CapturedFramesScope) { CapturedFramesScope::dtor(this) }
}

impl CapturedFramesScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_PersistentScriptData::__Cr_clear_49324(capturedFramesScriptData.p()); }
}

pub unsafe fn CaptureScriptData(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut frame_limit: i32 = 10;
    // Was a frame limit specified in script?
    if FunctionCallbackInfo::<Value>::Length(info) == 1 {
        frame_limit = Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            context,
        ));
    }
    let _cmp = CmpLEImpl_i32_i32(frame_limit, 10);
    rt::check!(_cmp, V8_Fatal, c"frame_limit <= 10");
    rt::local!(results, vector_ScriptData);
    vector_ScriptData::__Cr_ctor_usize_e1788(results, 10);
    let _results = rt::guard(results);
    let result_span = StackTrace::CurrentScriptData(
        isolate,
        <__Cr_span_af3c9<StackTrace_ScriptData>>::__Cr_new_T_usize_439_06eeb(
            vector_ScriptData::data(results),
            frame_limit as usize,
        ),
    );
    vector_PersistentScriptData::__Cr_clear_49324(capturedFramesScriptData.p());
    for i in 0..result_span.size() {
        vector_PersistentScriptData::push_back_PersistentScriptData_ref(
            capturedFramesScriptData.p(),
            &mut rt::scoped(PersistentScriptData {
                id: (*result_span.__Cr_op_index_usize_const_83f89(i)).id,
                function: Global::<Function>::new_Isolate_ptr_T_367(
                    isolate,
                    (*result_span.__Cr_op_index_usize_const_83f89(i)).function,
                ),
                context: Global::<Context>::new_Isolate_ptr_T_367(
                    isolate,
                    (*result_span.__Cr_op_index_usize_const_83f89(i)).context,
                ),
            })
            .0,
        );
    }
}

/// Verify that `CurrentScriptData` will follow an `eval`to the script
/// id that initiated the `eval`.
pub unsafe fn TestCurrentScriptData_FollowsEval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function test() { eval('CaptureStack()'); } function main() { test(); } main();".as_ptr();
    let script = CompileWithOrigin(source, c"origin_script".as_ptr(), false);
    // 0: The eval function which calls CaptureStack
    // 1: The test() function
    // 2: The main() function
    // 3: The top-level function
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let test_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"test".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 4);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const test_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == test_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static register_test_CurrentScriptData_FollowsEval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_FollowsEval() {
    CcTest::ctor(
        register_test_CurrentScriptData_FollowsEval.p(),
        Some(TestCurrentScriptData_FollowsEval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FollowsEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_FollowsEval.p());
}

/// Verify that `CurrentScriptData` will follow the `new Function`
/// constructor back to the script id that initiated the creation.
pub unsafe fn TestCurrentScriptData_FollowsNewFunction() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function test() {  var dynamicFn = new Function('CaptureStack()');  dynamicFn();} function main() { test(); } main();".as_ptr();
    let script = CompileWithOrigin(source, c"origin_script_new_fn".as_ptr(), false);
    // 0: The dynamic function which calls CaptureStack
    // 1: The test() function
    // 2: The main() function
    // 3: The top-level function
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let test_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"test".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 4);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const test_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == test_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static register_test_CurrentScriptData_FollowsNewFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_FollowsNewFunction() {
    CcTest::ctor(
        register_test_CurrentScriptData_FollowsNewFunction.p(),
        Some(TestCurrentScriptData_FollowsNewFunction),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FollowsNewFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_FollowsNewFunction.p());
}

/// Verify that `CurrentScriptData` will follow an `eval`to the script
/// id that initiated the `eval`, even through nested evals.
pub unsafe fn TestCurrentScriptData_FollowsNestedEval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"\n    function test() {\n      eval(\"eval(\\\"CaptureStack();\\\")\");\n    }\n    function main() { test(); }\n    main();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"origin_script".as_ptr(), false);
    // The stack should have 2 eval frames and a test() frame.
    // All should point back to the original script ID.
    // 0: Outer eval
    // 1: Inner eval
    // 2: Test function
    // 3: Main function
    // 4: Top-level function
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let test_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"test".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 5);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 5");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).function,
        &raw const test_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].function == test_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 3)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[3].function == main_func");
}

pub static register_test_CurrentScriptData_FollowsNestedEval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_FollowsNestedEval() {
    CcTest::ctor(
        register_test_CurrentScriptData_FollowsNestedEval.p(),
        Some(TestCurrentScriptData_FollowsNestedEval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FollowsNestedEval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_FollowsNestedEval.p());
}

/// Verify that stacks with multiple contexts show up appropriately.
pub unsafe fn TestCurrentScriptData_CrossContextScripting() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context_a, LocalContext);
    LocalContext::ctor(context_a, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context_a = rt::guard(context_a);
    rt::local!(context_b, LocalContext);
    LocalContext::ctor(context_b, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context_b = rt::guard(context_b);
    // Give the contexts a shared security token.
    let shared_token = v8_str(c"https://example.com".as_ptr());
    Context::SetSecurityToken(LocalContext::op_arrow(context_a), Local::<Value>::new_T_373::<String_>(shared_token));
    Context::SetSecurityToken(LocalContext::op_arrow(context_b), Local::<Value>::new_T_373::<String_>(shared_token));
    // Define a method in the first context, that will later be called from the
    // second.
    let actor_function: Local<Function>;
    let script_a_id: i32;
    {
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, LocalContext::local(context_a));
        let _context_scope = rt::guard(context_scope);
        let source_a: *const i8 = c"function publicMethod() { CaptureStack(); }".as_ptr();
        let script_a = CompileWithOrigin(source_a, c"script_a".as_ptr(), false);
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script_a),
            LocalContext::local(context_a),
        ));
        script_a_id =
            UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
                Local::<Script>::op_arrow(&raw const script_a),
            )));
        actor_function = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context_a))),
            LocalContext::local(context_a),
            Local::<Value>::new_T_373::<String_>(v8_str(c"publicMethod".as_ptr())),
        ))
        .v8_As_const_432_fa655::<Function>();
    }
    // The second context's script, which calls into the first.
    let script_b_id: i32;
    {
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, LocalContext::local(context_b));
        let _context_scope_2 = rt::guard(context_scope);
        // Inject actor into B
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context_b))),
            LocalContext::local(context_b),
            Local::<Value>::new_T_373::<String_>(v8_str(c"publicMethod".as_ptr())),
            Local::<Value>::new_T_373::<Function>(actor_function),
        ));
        // Wrap the call in a function to ensure a visible stack frame in Context B
        let source_b: *const i8 = c"function foo() { publicMethod.call(globalThis); } foo();".as_ptr();
        let script_b = CompileWithOrigin(source_b, c"script_b".as_ptr(), false);
        // frame 0: context a: publicMethod()
        // frame 1: context b: foo()
        // frame 2: context b: top-level
        script_b_id =
            UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
                Local::<Script>::op_arrow(&raw const script_b),
            )));
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script_b),
            LocalContext::local(context_b),
        ));
        let foo_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context_b))),
            LocalContext::local(context_b),
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        ))
        .v8_As_const_432_fa655::<Function>();
        let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 3);
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).id,
            script_a_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].id == script_a_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
            &raw const actor_function,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == actor_function");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).context,
            &LocalContext::local(context_a),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].context == context_a.local()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).id,
            script_b_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].id == script_b_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
            &raw const foo_func,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == foo_func");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).context,
            &LocalContext::local(context_b),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].context == context_b.local()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).id,
            script_b_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].id == script_b_id");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[2].function.IsEmpty()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).context,
            &LocalContext::local(context_b),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].context == context_b.local()");
    }
}

pub static register_test_CurrentScriptData_CrossContextScripting: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_CrossContextScripting() {
    CcTest::ctor(
        register_test_CurrentScriptData_CrossContextScripting.p(),
        Some(TestCurrentScriptData_CrossContextScripting),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_CrossContextScripting".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_CrossContextScripting.p());
}

/// Ensure that the stack walk honors the provided frame limit.
pub unsafe fn TestCurrentScriptData_FrameLimit() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"\n    function a() { b(); }\n    function b() { c(); }\n    function c() { d(); }\n    function d() { CaptureStack(3); }  // frame limit 3 set here.\n    a();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"limit_test".as_ptr(), false);
    // Even though the stack is ~5 frames deep (d, c, b, a, global),
    // we specifically requested a limit of 3.
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let b_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"b".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let c_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"c".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let d_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"d".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 3);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
        &raw const d_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == d_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const c_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == c_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).function,
        &raw const b_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].function == b_func");
}

pub static register_test_CurrentScriptData_FrameLimit: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_FrameLimit() {
    CcTest::ctor(
        register_test_CurrentScriptData_FrameLimit.p(),
        Some(TestCurrentScriptData_FrameLimit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_FrameLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_FrameLimit.p());
}

pub unsafe fn TestCurrentScriptData_ZeroLimit() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    // This should not crash and should return a span of size 0
    CompileRun(c"CaptureStack(0);".as_ptr());
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 0);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 0");
}

pub static register_test_CurrentScriptData_ZeroLimit: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_ZeroLimit() {
    CcTest::ctor(
        register_test_CurrentScriptData_ZeroLimit.p(),
        Some(TestCurrentScriptData_ZeroLimit),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_ZeroLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_ZeroLimit.p());
}

pub unsafe fn TestCurrentScriptData_SkipsBuiltins() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 =
        c"function userFunc() { CaptureStack(); } function main() { [1].forEach(userFunc); } main();".as_ptr();
    let script = CompileWithOrigin(source, c"builtin_test".as_ptr(), false);
    // The full stack should look like:
    // [userFunc (JS), forEach (Builtin), main (JS), top-level (JS)]
    // However, we should skip over the forEach builtin.
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let user_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"userFunc".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 3);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
        &raw const user_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == user_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static register_test_CurrentScriptData_SkipsBuiltins: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_SkipsBuiltins() {
    CcTest::ctor(
        register_test_CurrentScriptData_SkipsBuiltins.p(),
        Some(TestCurrentScriptData_SkipsBuiltins),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_SkipsBuiltins".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_SkipsBuiltins.p());
}

pub unsafe fn TestCurrentScriptData_BoundFunction() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"\n    function target() { CaptureStack(); }\n    const bound = target.bind(null);\n    function caller() { bound(); }\n    function main() { caller(); }\n    main();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"bound_test".as_ptr(), false);
    // Should see: target, caller, main, global script.
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let target_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"target".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let caller_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"caller".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 4);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 4");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
        &raw const target_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == target_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const caller_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == caller_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 2)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[2].function == main_func");
}

pub static register_test_CurrentScriptData_BoundFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_BoundFunction() {
    CcTest::ctor(
        register_test_CurrentScriptData_BoundFunction.p(),
        Some(TestCurrentScriptData_BoundFunction),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_BoundFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_BoundFunction.p());
}

pub unsafe fn TestCurrentScriptData_RegExp() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function replacer() { CaptureStack(); return 'A'; } function main() { 'abc'.replace(/a/, replacer); } main();".as_ptr();
    let script = CompileWithOrigin(source, c"regexp_test".as_ptr(), false);
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let replacer_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"replacer".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    // Expected stack: replacer, [RegExp Builtin], main, top-level
    // RegExp builtin should be skipped.
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 3);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
        &raw const replacer_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == replacer_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static register_test_CurrentScriptData_RegExp: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_RegExp() {
    CcTest::ctor(
        register_test_CurrentScriptData_RegExp.p(),
        Some(TestCurrentScriptData_RegExp),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_RegExp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_RegExp.p());
}

pub unsafe fn TestCurrentScriptData_Wasm() {
    // Exit early if we don't have executable memory.
    if (*v8_flags.p()).jitless.to_bool() {
        return;
    }
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut scope = rt::room!(CapturedFramesScope);
    let _scope = rt::guard(&raw mut scope);
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    // Wasm module that calls back to JS.
    // (module (import "m" "f" (func $f)) (func (export "g") (call $f)))
    let source: *const i8 = c"\n    function userFunc() { CaptureStack(); }\n    const bytes = new Uint8Array([\n      0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,\n      0x01, 0x04, 0x01, 0x60, 0x00, 0x00,\n      0x02, 0x07, 0x01, 0x01, 0x6d, 0x01, 0x66, 0x00, 0x00,\n      0x03, 0x02, 0x01, 0x00,\n      0x07, 0x05, 0x01, 0x01, 0x67, 0x00, 0x01,\n      0x0a, 0x06, 0x01, 0x04, 0x00, 0x10, 0x00, 0x0b\n    ]);\n    const module = new WebAssembly.Module(bytes);\n    const instance = new WebAssembly.Instance(module, {m: {f: userFunc}});\n    function main() { instance.exports.g(); }\n    main();\n  ".as_ptr();
    let script = CompileWithOrigin(source, c"wasm_test".as_ptr(), false);
    let expected_id =
        UnboundScript::ScriptId(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
            Local::<Script>::op_arrow(&raw const script),
        )));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(context),
    ));
    let user_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"userFunc".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let main_func = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"main".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    // Expected stack: userFunc, [Wasm Frame], main, top-level
    // Wasm frame should be skipped because it's not JavaScript.
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 3);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 3");
    let mut i: usize = 0;
    while i < vector_PersistentScriptData::size(capturedFramesScriptData.p()) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).id,
            expected_id,
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].id == expected_id");
        let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
            &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).context,
            &LocalContext::local(context),
        );
        rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[i].context == context.local()");
        rt::check!(
            !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), i)).function.base.base.IsEmpty(),
            V8_Fatal,
            c"!capturedFramesScriptData[i].function.IsEmpty()"
        );
        i = i.wrapping_add(1);
    }
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
        &raw const user_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == user_func");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 1)).function,
        &raw const main_func,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[1].function == main_func");
}

pub static register_test_CurrentScriptData_Wasm: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_Wasm() {
    CcTest::ctor(
        register_test_CurrentScriptData_Wasm.p(),
        Some(TestCurrentScriptData_Wasm),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_Wasm".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_Wasm.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicScriptCompiledEvent {
    pub context: Global<Context>,
    pub script_id: i32,
}

impl rt::Destroy for DynamicScriptCompiledEvent {
    #[inline(always)]
    unsafe fn destroy(this: *mut DynamicScriptCompiledEvent) { DynamicScriptCompiledEvent::dtor(this) }
}

impl DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Global::<Context>::ctor(&raw mut (*this).context, &raw mut (*p1).context);
        (*this).script_id = (*p1).script_id;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global::<Context>::dtor(&raw mut (*this).context); }
}

pub static dynamicScriptCompiledEvents: rt::Global<vector_DynamicScriptCompiledEvent> = rt::Global::zeroed();

pub unsafe fn start_dynamicScriptCompiledEvents() {
    rt::at_exit!(dynamicScriptCompiledEvents.p());
}

pub unsafe fn RecordDynamicScriptCompiled(context: Local<Context>, script_id: i32) {
    vector_DynamicScriptCompiledEvent::push_back_DynamicScriptCompiledEvent_ref(
        dynamicScriptCompiledEvents.p(),
        &mut rt::scoped(DynamicScriptCompiledEvent {
            context: Global::<Context>::new_Isolate_ptr_T_367(CcTest::isolate(), context),
            script_id,
        })
        .0,
    );
}

pub unsafe fn RecordDynamicScriptCompiled_plain(p0: usize, p1: i32) {
    RecordDynamicScriptCompiled(rt::same_bytes(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicScriptCallbackScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for DynamicScriptCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DynamicScriptCallbackScope) { DynamicScriptCallbackScope::dtor(this) }
}

impl DynamicScriptCallbackScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        vector_DynamicScriptCompiledEvent::__Cr_clear_69f29(dynamicScriptCompiledEvents.p());
        Isolate::SetDynamicScriptCompiledFromEmbedderCallback(this.isolate_, Some(RecordDynamicScriptCompiled_plain));
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Isolate::SetDynamicScriptCompiledFromEmbedderCallback((*this).isolate_, None);
        vector_DynamicScriptCompiledEvent::__Cr_clear_69f29(dynamicScriptCompiledEvents.p());
    }
}

pub unsafe fn TestCurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut captured_frames_scope = rt::room!(CapturedFramesScope);
    let _captured_frames_scope = rt::guard(&raw mut captured_frames_scope);
    let _callback_scope = rt::scoped(DynamicScriptCallbackScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let eval_fn = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"eval".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let mut arg = Local::<Value>::new_T_373::<String_>(v8_str(c"CaptureStack()".as_ptr()));
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const eval_fn),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(context))),
        1,
        &raw mut arg,
    ));
    let _cmp = CmpEQImpl_usize_i32(vector_DynamicScriptCompiledEvent::size(dynamicScriptCompiledEvents.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
        &raw const (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents[0].context == context.local()");
    let script_id = (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).script_id;
    let _cmp = CmpNEImpl_i32_i32(script_id, UnboundScript::kNoScriptId);
    rt::check!(_cmp, V8_Fatal, c"script_id != v8::UnboundScript::kNoScriptId");
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).id,
        script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].id == script_id");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].context == context.local()");
    rt::check!(
        !(*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function.base.base.IsEmpty(),
        V8_Fatal,
        c"!capturedFramesScriptData[0].function.IsEmpty()"
    );
    // When eval is called from a normal JS script with a JS caller on the stack,
    // DynamicScriptCompiledFromEmbedderCallback should not be called.
    vector_DynamicScriptCompiledEvent::__Cr_clear_69f29(dynamicScriptCompiledEvents.p());
    CompileRun(c"(0, eval)('CaptureStack()');".as_ptr());
    rt::check!(
        vector_DynamicScriptCompiledEvent::empty(dynamicScriptCompiledEvents.p()),
        V8_Fatal,
        c"dynamicScriptCompiledEvents.empty()"
    );
    // A subsequent embedder call with the same source string must not hit the
    // compilation cache and must trigger the callback with a fresh script ID.
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const eval_fn),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(context))),
        1,
        &raw mut arg,
    ));
    let _cmp = CmpEQImpl_usize_i32(vector_DynamicScriptCompiledEvent::size(dynamicScriptCompiledEvents.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = CmpNEImpl_i32_i32(
        (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).script_id,
        script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents[0].script_id != script_id");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).id,
        (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].id == dynamicScriptCompiledEvents[0].script_id");
}

pub static register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval() {
    CcTest::ctor(
        register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval.p(),
        Some(TestCurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_Eval.p());
}

pub unsafe fn TestCurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut captured_frames_scope = rt::room!(CapturedFramesScope);
    let _captured_frames_scope = rt::guard(&raw mut captured_frames_scope);
    let _callback_scope = rt::scoped(DynamicScriptCallbackScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"CaptureStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(CaptureScriptData),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let func_ctor = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(context))),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<String_>(v8_str(c"Function".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let mut arg = Local::<Value>::new_T_373::<String_>(v8_str(c"CaptureStack()".as_ptr()));
    let created_fn = MaybeLocal::<Value>::ToLocalChecked(&mut Object::CallAsConstructor(
        Local::<Function>::op_arrow(&raw const func_ctor) as *mut Object,
        LocalContext::local(context),
        1,
        &raw mut arg,
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_DynamicScriptCompiledEvent::size(dynamicScriptCompiledEvents.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
        &raw const (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents[0].context == context.local()");
    let script_id = (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).script_id;
    let _cmp = CmpNEImpl_i32_i32(script_id, UnboundScript::kNoScriptId);
    rt::check!(_cmp, V8_Fatal, c"script_id != v8::UnboundScript::kNoScriptId");
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const created_fn),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(context))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let _cmp = CmpEQImpl_usize_i32(vector_DynamicScriptCompiledEvent::size(dynamicScriptCompiledEvents.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = CmpEQImpl_usize_i32(vector_PersistentScriptData::size(capturedFramesScriptData.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData.size() == 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).id,
        script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].id == script_id");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Function>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).function,
        &raw const created_fn,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].function == created_fn");
    let _cmp = base_CmpEQImpl_T_T_424_83201::<Context>(
        &raw const (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).context,
        &LocalContext::local(context),
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].context == context.local()");
    // When Function constructor is called from a normal JS script with a JS
    // caller on the stack, DynamicScriptCompiledFromEmbedderCallback should not
    // be called.
    vector_DynamicScriptCompiledEvent::__Cr_clear_69f29(dynamicScriptCompiledEvents.p());
    CompileRun(c"new Function('CaptureStack()')();".as_ptr());
    rt::check!(
        vector_DynamicScriptCompiledEvent::empty(dynamicScriptCompiledEvents.p()),
        V8_Fatal,
        c"dynamicScriptCompiledEvents.empty()"
    );
    // A subsequent embedder call with the same source string must not hit the
    // compilation cache and must trigger the callback with a fresh script ID.
    let created_fn2 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::CallAsConstructor(
        Local::<Function>::op_arrow(&raw const func_ctor) as *mut Object,
        LocalContext::local(context),
        1,
        &raw mut arg,
    ))
    .v8_As_const_432_fa655::<Function>();
    let _cmp = CmpEQImpl_usize_i32(vector_DynamicScriptCompiledEvent::size(dynamicScriptCompiledEvents.p()), 1);
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents.size() == 1");
    let _cmp = CmpNEImpl_i32_i32(
        (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).script_id,
        script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"dynamicScriptCompiledEvents[0].script_id != script_id");
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const created_fn2),
        LocalContext::local(context),
        Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(context))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        (*vector_PersistentScriptData::op_index(capturedFramesScriptData.p(), 0)).id,
        (*vector_DynamicScriptCompiledEvent::op_index(dynamicScriptCompiledEvents.p(), 0)).script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"capturedFramesScriptData[0].id == dynamicScriptCompiledEvents[0].script_id");
}

pub static register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor() {
    CcTest::ctor(
        register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor.p(),
        Some(TestCurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptData_DynamicScriptCompiledFromEmbedder_FunctionConstructor.p());
}

pub unsafe fn AnalyzeStackOfInlineScriptWithSourceURL(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let stackTrace = StackTrace::CurrentStackTrace(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        10,
        StackTrace::kDetailed,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == stackTrace->GetFrameCount()");
    let url = v8_str(c"source_url".as_ptr());
    for i in 0..3i32 {
        let name = StackFrame::GetScriptNameOrSourceURL(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
            Local::<StackTrace>::op_arrow(&raw const stackTrace),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            i as u32,
        )));
        rt::check!(!name.base.base.IsEmpty(), V8_Fatal, c"!name.IsEmpty()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<String_>::op_arrow(&raw const url) as *const Value,
                Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
                Local::<Value>::new_T_373::<String_>(name)
            )),
            V8_Fatal,
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn TestInlineScriptWithSourceURLInStackTrace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackOfInlineScriptWithSourceURL".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            CcTest::isolate(),
            Some(AnalyzeStackOfInlineScriptWithSourceURL),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfInlineScriptWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\nouter()\n%s".as_ptr();
    rt::local!(code, __Cr_array_b7f31<i8, 1024>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//# sourceURL=source_url".as_ptr()),
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRunWithOrigin_i32(
            __Cr_array_b7f31::<i8, 1024>::data(code),
            c"url".as_ptr(),
            0,
            1
        ))),
        V8_Fatal,
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 1)->IsUndefined()"
    );
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//@ sourceURL=source_url".as_ptr()),
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRunWithOrigin_i32(
            __Cr_array_b7f31::<i8, 1024>::data(code),
            c"url".as_ptr(),
            0,
            1
        ))),
        V8_Fatal,
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 1)->IsUndefined()"
    );
}

pub static register_test_InlineScriptWithSourceURLInStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InlineScriptWithSourceURLInStackTrace() {
    CcTest::ctor(
        register_test_InlineScriptWithSourceURLInStackTrace.p(),
        Some(TestInlineScriptWithSourceURLInStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"InlineScriptWithSourceURLInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InlineScriptWithSourceURLInStackTrace.p());
}

pub unsafe fn AnalyzeStackOfDynamicScriptWithSourceURL(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let stackTrace = StackTrace::CurrentStackTrace(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        10,
        StackTrace::kDetailed,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4,
        StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == stackTrace->GetFrameCount()");
    let url = v8_str(c"source_url".as_ptr());
    for i in 0..3i32 {
        let name = StackFrame::GetScriptNameOrSourceURL(Local::<StackFrame>::op_arrow(&StackTrace::GetFrame(
            Local::<StackTrace>::op_arrow(&raw const stackTrace),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            i as u32,
        )));
        rt::check!(!name.base.base.IsEmpty(), V8_Fatal, c"!name.IsEmpty()");
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<String_>::op_arrow(&raw const url) as *const Value,
                Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)),
                Local::<Value>::new_T_373::<String_>(name)
            )),
            V8_Fatal,
            c"url->Equals(info.GetIsolate()->GetCurrentContext(), name).FromJust()"
        );
    }
}

pub unsafe fn TestDynamicWithSourceURLInStackTrace() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeStackOfDynamicScriptWithSourceURL".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            CcTest::isolate(),
            Some(AnalyzeStackOfDynamicScriptWithSourceURL),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 = c"function outer() {\nfunction bar() {\n  AnalyzeStackOfDynamicScriptWithSourceURL();\n}\nfunction foo() {\n\n  bar();\n}\nfoo();\n}\nouter()\n%s".as_ptr();
    rt::local!(code, __Cr_array_b7f31<i8, 1024>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//# sourceURL=source_url".as_ptr()),
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRunWithOrigin_i32(
            __Cr_array_b7f31::<i8, 1024>::data(code),
            c"url".as_ptr(),
            0,
            0
        ))),
        V8_Fatal,
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 0)->IsUndefined()"
    );
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//@ sourceURL=source_url".as_ptr()),
    );
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRunWithOrigin_i32(
            __Cr_array_b7f31::<i8, 1024>::data(code),
            c"url".as_ptr(),
            0,
            0
        ))),
        V8_Fatal,
        c"CompileRunWithOrigin(code.data(), \"url\", 0, 0)->IsUndefined()"
    );
}

pub static register_test_DynamicWithSourceURLInStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DynamicWithSourceURLInStackTrace() {
    CcTest::ctor(
        register_test_DynamicWithSourceURLInStackTrace.p(),
        Some(TestDynamicWithSourceURLInStackTrace),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"DynamicWithSourceURLInStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DynamicWithSourceURLInStackTrace.p());
}

pub unsafe fn TestDynamicWithSourceURLInStackTraceString() {
    rt::local!(context, LocalContext);
    LocalContext::ctor(
        context,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let source: *const i8 =
        c"function outer() {\n  function foo() {\n    FAIL.FAIL;\n  }\n  foo();\n}\nouter()\n%s".as_ptr();
    rt::local!(code, __Cr_array_b7f31<i8, 1024>);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<1024>(code),
        source,
        rt::va!(c"//# sourceURL=source_url".as_ptr()),
    );
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, LocalContext::isolate(context));
    let _try_catch = rt::guard(try_catch);
    CompileRunWithOrigin_i32(__Cr_array_b7f31::<i8, 1024>::data(code), rt::EMPTY.as_ptr(), 0, 0);
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::local!(stack, String__Utf8Value);
    String__Utf8Value::ctor(
        stack,
        LocalContext::isolate(context),
        MaybeLocal::<Value>::ToLocalChecked(&mut TryCatch::StackTrace(try_catch, LocalContext::local(context))),
    );
    let _stack = rt::guard(stack);
    rt::check!(
        !strstr_i8_ptr_i8_ptr_f5909(String__Utf8Value::op_deref(stack), c"at foo (source_url:3:5)".as_ptr()).is_null(),
        V8_Fatal,
        c"(strstr(*stack, \"at foo (source_url:3:5)\")) != nullptr"
    );
}

pub static register_test_DynamicWithSourceURLInStackTraceString: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DynamicWithSourceURLInStackTraceString() {
    CcTest::ctor(
        register_test_DynamicWithSourceURLInStackTraceString.p(),
        Some(TestDynamicWithSourceURLInStackTraceString),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"DynamicWithSourceURLInStackTraceString".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DynamicWithSourceURLInStackTraceString.p());
}

pub unsafe fn TestCaptureStackTraceForStackOverflow() {
    // We must set v8_flags.stack_size before initializing the isolate.
    FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).stack_size, 150);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    Isolate::Enter(isolate);
    {
        rt::local!(current, LocalContext);
        LocalContext::ctor_Isolate_ptr(
            current,
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _current = rt::guard(current);
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kDetailed);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        CompileRun(c"(function f(x) { f(x+1); })(0)".as_ptr());
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    Isolate::Exit(isolate);
    Isolate::Dispose(isolate);
}

pub static register_test_CaptureStackTraceForStackOverflow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CaptureStackTraceForStackOverflow() {
    CcTest::ctor(
        register_test_CaptureStackTraceForStackOverflow.p(),
        Some(TestCaptureStackTraceForStackOverflow),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CaptureStackTraceForStackOverflow".as_ptr(),
        true,
        false,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CaptureStackTraceForStackOverflow.p());
}

pub unsafe fn AnalyzeScriptNameInStack(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let name = StackTrace::CurrentScriptNameOrSourceURL(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    rt::check!(!name.base.base.IsEmpty(), V8_Fatal, c"!name.IsEmpty()");
    rt::check!(
        String_::StringEquals(Local::<String_>::op_arrow(&raw const name), v8_str(c"test.js".as_ptr())),
        V8_Fatal,
        c"name->StringEquals(v8_str(\"test.js\"))"
    );
}

pub unsafe fn TestCurrentScriptNameOrSourceURL_Name() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeScriptNameInStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            CcTest::isolate(),
            Some(AnalyzeScriptNameInStack),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 =
        c"\n    function foo() {\n      AnalyzeScriptNameInStack();\n    }\n    foo();\n  ".as_ptr();
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRunWithOrigin(source, c"test.js".as_ptr()))),
        V8_Fatal,
        c"CompileRunWithOrigin(source, \"test.js\")->IsUndefined()"
    );
}

pub static register_test_CurrentScriptNameOrSourceURL_Name: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptNameOrSourceURL_Name() {
    CcTest::ctor(
        register_test_CurrentScriptNameOrSourceURL_Name.p(),
        Some(TestCurrentScriptNameOrSourceURL_Name),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptNameOrSourceURL_Name".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptNameOrSourceURL_Name.p());
}

pub unsafe fn AnalyzeScriptURLInStack(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)));
    let name = StackTrace::CurrentScriptNameOrSourceURL(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    rt::check!(!name.base.base.IsEmpty(), V8_Fatal, c"!name.IsEmpty()");
    rt::check!(
        String_::StringEquals(Local::<String_>::op_arrow(&raw const name), v8_str(c"foo.js".as_ptr())),
        V8_Fatal,
        c"name->StringEquals(v8_str(\"foo.js\"))"
    );
}

pub unsafe fn TestCurrentScriptNameOrSourceURL_SourceURL() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const templ) as *mut Template,
        isolate,
        c"AnalyzeScriptURLInStack".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            CcTest::isolate(),
            Some(AnalyzeScriptURLInStack),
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
    rt::local!(context, LocalContext);
    LocalContext::ctor(context, std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new());
    let _context = rt::guard(context);
    let source: *const i8 =
        c"\n    function foo() {\n      AnalyzeScriptURLInStack();\n    }\n    foo();\n    //# sourceURL=foo.js\n  "
            .as_ptr();
    rt::check!(
        Value::IsUndefined(Local::<Value>::op_arrow(&CompileRunWithOrigin(source, rt::EMPTY.as_ptr()))),
        V8_Fatal,
        c"CompileRunWithOrigin(source, \"\")->IsUndefined()"
    );
}

pub static register_test_CurrentScriptNameOrSourceURL_SourceURL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CurrentScriptNameOrSourceURL_SourceURL() {
    CcTest::ctor(
        register_test_CurrentScriptNameOrSourceURL_SourceURL.p(),
        Some(TestCurrentScriptNameOrSourceURL_SourceURL),
        c"../../test/cctest/test-api-stack-traces.cc".as_ptr(),
        c"CurrentScriptNameOrSourceURL_SourceURL".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CurrentScriptNameOrSourceURL_SourceURL.p());
}
