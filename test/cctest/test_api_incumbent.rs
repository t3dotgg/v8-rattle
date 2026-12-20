// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-incumbent.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Context, Local_Context, Local_Data, Local_External, Local_Function, Local_Integer,
    Local_Object, Local_Value, MaybeLocal_Function, MaybeLocal_Object, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::{Integer, Undefined};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::constructor_behavior;
use crate::lib::span::span_i8;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::strings::SNPrintF;
use crate::src::copies::base::logging::CmpEQImpl_i32_isize;
use crate::src::copies::lib::array::array_i8_30;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::test_::cctest::cctest::{ApiTestFuzzer, CcTest, CompileRun, RegisterThreadedTest, v8_str};
use crate::test_::cctest::copies::lib::__optional::optional::optional_BackupIncumbentScope;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_12b8;

pub unsafe fn EmptyHandler(info: *const FunctionCallbackInfo_Value) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::Fuzz();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentTestExpectations {
    pub incumbent_context: Local_Context,
    pub function_context: Local_Context,
    pub call_count: i32,
}

impl IncumbentTestExpectations {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { incumbent_context: Local_Context::new(), function_context: Local_Context::new(), call_count: 0 }
    }
}

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kIncumbentTestExpectationsTag: u16 = 13;

// This callback checks that the incumbent context equals to the expected one
// and returns the function's context ID (i.e. "globalThis.id").
pub unsafe fn FunctionWithIncumbentCheck(info: *const FunctionCallbackInfo_Value) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::Fuzz();
    let expected = External::Value(
        Local_External::op_arrow(&FunctionCallbackInfo_Value::DataV2(info).As_External()),
        kIncumbentTestExpectationsTag,
    ) as *mut IncumbentTestExpectations;
    (*expected).call_count = (*expected).call_count.wrapping_add(1);
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let _cmp = CmpEQImpl_12b8(&raw const (*expected).function_context, &raw const context);
    rt::check!(_cmp, V8_Fatal, c"expected->function_context == context");
    let _cmp = CmpEQImpl_12b8(&raw const (*expected).incumbent_context, &Isolate::GetIncumbentContext(isolate));
    rt::check!(_cmp, V8_Fatal, c"expected->incumbent_context == isolate->GetIncumbentContext()");
    if FunctionCallbackInfo_Value::IsConstructCall(info) {
        let mut instance = Function::NewInstance_i32(
            Local_Function::op_arrow(&MaybeLocal_Function::ToLocalChecked(&mut Function::New(
                context,
                Some(EmptyHandler),
                Local_Data::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ))),
            context,
            0,
            std::ptr::null_mut::<Local_Value>(),
        );
        ReturnValue_Value::Set_Object(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_Object::ToLocalChecked(&raw mut instance),
        );
    } else {
        let value = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(v8_str(c"id".as_ptr())),
        ));
        ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), value);
    }
}

// Creates test contexts in the folloing way:
// 1) Each context can access other contexts,
// 2) Each context is equipped with various user-level function that call
//    other functions provided as an argument,
// 3) The helper functions in i-th context are optimized to i-th level:
//    Ignition, Sparkplug, Maglev, TurboFan.
// 4) Each callee function is supposed to be monomorphic in each testing
//    scenario so that the optimizing compiler could inling the callee.
// 5) Each context gets an Api function "f" which checks current context
//    and incumbent context against expected ones. The function can be called
//    as a constructor.
// 6) The tests should setup a call chain in such a way that function "f" is
//    called from each context, thus we can test that GetIncumbentContext
//    works correctly for each compiler.
pub unsafe fn SetupCrossContextTest(
    ret: *mut LocalVector_Context,
    isolate: *mut Isolate,
    expected: *mut IncumbentTestExpectations,
) {
    let n: i32 = 4;
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).baseline_batch_compilation, false);
    *ret = LocalVector_Context::new(isolate);
    let _contexts = rt::guard(ret);
    let token = v8_str(c"<security token>".as_ptr());
    for i in 0..n {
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
        LocalVector_Context::push_back(ret, context);
        // Allow cross-domain access.
        Context::SetSecurityToken(Local_Context::op_arrow(&raw const context), Local_Value::new_String_(token));
        // Set 'id' property on the Object.prototype in each realm.
        {
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, context);
            let _context_scope = rt::guard(&raw mut context_scope);
            rt::large!(src, array_i8_30);
            SNPrintF(span_i8::new_i8_30(src), c"Object.prototype.id = %d".as_ptr(), rt::va!(i));
            CompileRun(array_i8_30::data(src));
        }
    }
    let expected_incumbent_context_ptr =
        External::New(isolate, expected as *mut rt::c_void, kIncumbentTestExpectationsTag);
    // Create cross-realm references in every realm's global object and
    // a constructor function that also checks the incumbent context.
    for i in 0..n {
        let context = *LocalVector_Context::op_index(ret, i as usize);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope_2 = rt::guard(&raw mut context_scope);
        // Add "realmX" properties referencing contextX->global.
        for j in 0..n {
            let another_context = *LocalVector_Context::op_index(ret, j as usize);
            rt::large!(name, array_i8_30);
            SNPrintF(span_i8::new_i8_30(name), c"realm%d".as_ptr(), rt::va!(j));
            rt::check!(
                Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                    context,
                    Local_Value::new_String_(v8_str(array_i8_30::data(name))),
                    Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const another_context)))
                )),
                V8_Fatal,
                c"context->Global() ->Set(context, v8_str(name.data()), another_context->Global()) .FromJust()"
            );
            // Check that 'id' property matches the realm index.
            rt::large!(src, array_i8_30);
            SNPrintF(span_i8::new_i8_30(src), c"realm%d.id".as_ptr(), rt::va!(j));
            let value = CompileRun(array_i8_30::data(src));
            let _cmp = CmpEQImpl_i32_isize(j, Integer::Value(Local_Integer::op_arrow(&value.As_Integer())));
            rt::check!(_cmp, V8_Fatal, c"j == value.As<Integer>()->Value()");
        }
        // Create some helper functions so we can chain calls:
        //   call2(call1, call0, f)
        //   call2(call1, construct0, f)
        //   ...
        // and tier them up to the i-th level.
        CompileRun(c"\n        // This funcs set is used for collecting the names of the helper\n        // functions defined below. We have to query the property names\n        // in a separate script because otherwise the function definitions\n        // would be hoisted above and it wouldn't be possible to compute the\n        // diff of properties set before and after the functions are defined.\n        var funcs = Object.getOwnPropertyNames(globalThis);\n    ".as_ptr());
        CompileRun(c"\n        function call_spread(g, ...args) { return g(...args); }\n        function call_via_apply(g, args_array) {\n          return g.apply(undefined, args_array);\n        }\n        function call_via_reflect(g, args_array) {\n          return Reflect.apply(g, undefined, args_array);\n        }\n        function construct_spread(g, ...args) { return new g(...args); }\n        function construct_via_reflect(g, args_array) {\n          return Reflect.construct(g, args_array);\n        }\n\n        function call0(g) { return g(); }\n        function call0_via_call(g, self) { return g.call(self); }\n\n        function construct0(g) { return new g(); }\n\n        function call1(f, arg) { return f(arg); }\n        function call1_via_call(g, self, arg) { return g.call(self, arg); }\n\n        function call2(f, arg1, arg2) { return f(arg1, arg2); }\n        function call2_via_call(g, self, arg1, arg2) {\n          return g.call(self, arg1, arg2);\n        }\n\n        // Get only names of the functions added above.\n        funcs = (Object.getOwnPropertyNames(globalThis).filter(\n          (name) => { return !funcs.includes(name); }\n        ));\n        if (funcs.length == 0) {\n          // Sanity check that the script is not broken.\n          %SystemBreak();\n        }\n        // Convert names to functions.\n        funcs = funcs.map((name) => globalThis[name]);\n\n        // Compile them according to current context's level ('id' value).\n        if (id > 0) {\n          console.log(\"=== #\"+id);\n          if (id == 1 && %IsSparkplugEnabled()) {\n            funcs.forEach((f) => {\n              %CompileBaseline(f);\n            });\n          } else if (id == 2 && %IsMaglevEnabled()) {\n            funcs.forEach((f) => {\n              %PrepareFunctionForOptimization(f);\n              %OptimizeMaglevOnNextCall(f);\n            });\n          } else if (id == 3 && %IsTurbofanEnabled()) {\n            funcs.forEach((f) => {\n              %PrepareFunctionForOptimization(f);\n              %OptimizeFunctionOnNextCall(f);\n            });\n          }\n        }\n    ".as_ptr());
        let func = MaybeLocal_Function::ToLocalChecked(&mut Function::New(
            context,
            Some(FunctionWithIncumbentCheck),
            Local_Data::new_External(expected_incumbent_context_ptr),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ));
        rt::large!(name, array_i8_30);
        SNPrintF(span_i8::new_i8_30(name), c"realm%d.f".as_ptr(), rt::va!(i));
        Function::SetName(Local_Function::op_arrow(&raw const func), v8_str(array_i8_30::data(name)));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(v8_str(c"f".as_ptr())),
                Local_Value::new_Function(func)
            )),
            V8_Fatal,
            c"context->Global()->Set(context, v8_str(\"f\"), func).FromJust()"
        );
    }
    _contexts.forget();
}

pub unsafe fn Run(source: *const i8) {
    rt::check!(!CompileRun(source).base.base.IsEmpty(), V8_Fatal, c"!CompileRun(source).IsEmpty()");
}

pub unsafe fn IncumbentContextTest_Api(with_api_incumbent: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    let mut contexts = rt::room!(LocalVector_Context);
    SetupCrossContextTest(&raw mut contexts, isolate, &raw mut expected);
    let _contexts = rt::guard(&raw mut contexts);
    let n = LocalVector_Context::size(&raw const contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector_Context::op_index(&raw mut contexts, i as usize);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let context0 = *LocalVector_Context::op_index(&raw mut contexts, 0);
        let mut context2 = *LocalVector_Context::op_index(&raw mut contexts, 2);
        let mut incumbent_scope = optional_BackupIncumbentScope::new();
        let _incumbent_scope = rt::guard(&raw mut incumbent_scope);
        if with_api_incumbent {
            // context -> set incumbent (context2) -> context0.
            optional_BackupIncumbentScope::emplace_Local_Context_ref_0(&raw mut incumbent_scope, &raw mut context2);
            expected.incumbent_context = context2;
            expected.function_context = context0;
        } else {
            // context -> context0.
            expected.incumbent_context = context;
            expected.function_context = context0;
        }
        // realm0.f()
        let realm0_f: Local_Function = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context0))),
            context,
            Local_Value::new_String_(v8_str(c"f".as_ptr())),
        ))
        .As_Function();
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&raw const realm0_f),
            context,
            Local_Value::new_Primitive(Undefined(isolate)),
            0,
            std::ptr::null_mut::<Local_Value>(),
        ));
        // new realm0.f()
        MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const realm0_f),
            context,
        ));
    }
    let _cmp = CmpLTImpl_i32_i32(0, expected.call_count);
    rt::check!(_cmp, V8_Fatal, c"0 < expected.call_count");
}

pub unsafe fn TestIncumbentContextTest_Api() { IncumbentContextTest_Api(false); }

pub static register_IncumbentContextTest_Api: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IncumbentContextTest_Api() {
    RegisterThreadedTest::ctor(
        register_IncumbentContextTest_Api.p(),
        Some(TestIncumbentContextTest_Api),
        c"IncumbentContextTest_Api".as_ptr(),
    );
}

pub static register_test_IncumbentContextTest_Api: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IncumbentContextTest_Api() {
    CcTest::ctor(
        register_test_IncumbentContextTest_Api.p(),
        Some(TestIncumbentContextTest_Api),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_Api".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IncumbentContextTest_Api.p());
}

pub unsafe fn TestIncumbentContextTest_ApiWithIncumbent() { IncumbentContextTest_Api(true); }

pub static register_IncumbentContextTest_ApiWithIncumbent: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IncumbentContextTest_ApiWithIncumbent() {
    RegisterThreadedTest::ctor(
        register_IncumbentContextTest_ApiWithIncumbent.p(),
        Some(TestIncumbentContextTest_ApiWithIncumbent),
        c"IncumbentContextTest_ApiWithIncumbent".as_ptr(),
    );
}

pub static register_test_IncumbentContextTest_ApiWithIncumbent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IncumbentContextTest_ApiWithIncumbent() {
    CcTest::ctor(
        register_test_IncumbentContextTest_ApiWithIncumbent.p(),
        Some(TestIncumbentContextTest_ApiWithIncumbent),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_ApiWithIncumbent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IncumbentContextTest_ApiWithIncumbent.p());
}

pub unsafe fn TestIncumbentContextTest_Basic1() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    let mut contexts = rt::room!(LocalVector_Context);
    SetupCrossContextTest(&raw mut contexts, isolate, &raw mut expected);
    let _contexts = rt::guard(&raw mut contexts);
    let n = LocalVector_Context::size(&raw const contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector_Context::op_index(&raw mut contexts, i as usize);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // context -> context0.
        expected.incumbent_context = context;
        expected.function_context = *LocalVector_Context::op_index(&raw mut contexts, 0);
        Run(c"realm0.f()".as_ptr());
        Run(c"realm0.f.call(realm0)".as_ptr());
        Run(c"realm0.f.apply(realm0)".as_ptr());
        Run(c"Reflect.apply(realm0.f, undefined, [])".as_ptr());
        Run(c"call_spread(realm0.f)".as_ptr());
        Run(c"new realm0.f()".as_ptr());
    }
    let _cmp = CmpLTImpl_i32_i32(0, expected.call_count);
    rt::check!(_cmp, V8_Fatal, c"0 < expected.call_count");
}

pub static register_IncumbentContextTest_Basic1: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IncumbentContextTest_Basic1() {
    RegisterThreadedTest::ctor(
        register_IncumbentContextTest_Basic1.p(),
        Some(TestIncumbentContextTest_Basic1),
        c"IncumbentContextTest_Basic1".as_ptr(),
    );
}

pub static register_test_IncumbentContextTest_Basic1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IncumbentContextTest_Basic1() {
    CcTest::ctor(
        register_test_IncumbentContextTest_Basic1.p(),
        Some(TestIncumbentContextTest_Basic1),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_Basic1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IncumbentContextTest_Basic1.p());
}

pub unsafe fn TestIncumbentContextTest_Basic2() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    let mut contexts = rt::room!(LocalVector_Context);
    SetupCrossContextTest(&raw mut contexts, isolate, &raw mut expected);
    let _contexts = rt::guard(&raw mut contexts);
    let n = LocalVector_Context::size(&raw const contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector_Context::op_index(&raw mut contexts, i as usize);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // context -> context -> context0.
        expected.incumbent_context = context;
        expected.function_context = *LocalVector_Context::op_index(&raw mut contexts, 0);
        Run(c"call0(realm0.f)".as_ptr());
        Run(c"call0_via_call(realm0.f, realm0)".as_ptr());
        Run(c"call_via_apply(realm0.f, [realm0])".as_ptr());
        Run(c"call_via_reflect(realm0.f, [realm0])".as_ptr());
        Run(c"call_spread(realm0.f, /* args */ 1, 2, 3)".as_ptr());
        Run(c"construct0(realm0.f)".as_ptr());
        Run(c"Reflect.construct(realm0.f, [])".as_ptr());
        Run(c"construct_spread(realm0.f, /* args */ 1, 2, 3)".as_ptr());
    }
    let _cmp = CmpLTImpl_i32_i32(0, expected.call_count);
    rt::check!(_cmp, V8_Fatal, c"0 < expected.call_count");
}

pub static register_IncumbentContextTest_Basic2: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IncumbentContextTest_Basic2() {
    RegisterThreadedTest::ctor(
        register_IncumbentContextTest_Basic2.p(),
        Some(TestIncumbentContextTest_Basic2),
        c"IncumbentContextTest_Basic2".as_ptr(),
    );
}

pub static register_test_IncumbentContextTest_Basic2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IncumbentContextTest_Basic2() {
    CcTest::ctor(
        register_test_IncumbentContextTest_Basic2.p(),
        Some(TestIncumbentContextTest_Basic2),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_Basic2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IncumbentContextTest_Basic2.p());
}

pub unsafe fn TestIncumbentContextTest_WithBuiltins3() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    let mut contexts = rt::room!(LocalVector_Context);
    SetupCrossContextTest(&raw mut contexts, isolate, &raw mut expected);
    let _contexts = rt::guard(&raw mut contexts);
    let n = LocalVector_Context::size(&raw const contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector_Context::op_index(&raw mut contexts, i as usize);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // context -> context2 -> context1 -> context.
        expected.incumbent_context = *LocalVector_Context::op_index(&raw mut contexts, 1);
        expected.function_context = context;
        Run(c"realm2.call1(realm1.call0, f)".as_ptr());
        Run(c"realm2.call1_via_call(realm1.call0, realm1, f)".as_ptr());
        Run(c"realm2.call_via_apply(realm1.call0, [f])".as_ptr());
        Run(c"realm2.call_via_reflect(realm1.call0, [f])".as_ptr());
        Run(c"realm2.call_spread(realm1.call_spread, f, 1, 2, 3)".as_ptr());
        Run(c"realm2.call1(realm1.construct0, f)".as_ptr());
        Run(c"realm2.call_spread(realm1.construct_via_reflect, f, [1, 2, 3])".as_ptr());
        Run(c"realm2.call_spread(realm1.construct_spread, f, 1, 2, 3)".as_ptr());
    }
    let _cmp = CmpLTImpl_i32_i32(0, expected.call_count);
    rt::check!(_cmp, V8_Fatal, c"0 < expected.call_count");
}

pub static register_IncumbentContextTest_WithBuiltins3: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IncumbentContextTest_WithBuiltins3() {
    RegisterThreadedTest::ctor(
        register_IncumbentContextTest_WithBuiltins3.p(),
        Some(TestIncumbentContextTest_WithBuiltins3),
        c"IncumbentContextTest_WithBuiltins3".as_ptr(),
    );
}

pub static register_test_IncumbentContextTest_WithBuiltins3: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IncumbentContextTest_WithBuiltins3() {
    CcTest::ctor(
        register_test_IncumbentContextTest_WithBuiltins3.p(),
        Some(TestIncumbentContextTest_WithBuiltins3),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_WithBuiltins3".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IncumbentContextTest_WithBuiltins3.p());
}

pub unsafe fn TestIncumbentContextTest_WithBuiltins4() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    let mut contexts = rt::room!(LocalVector_Context);
    SetupCrossContextTest(&raw mut contexts, isolate, &raw mut expected);
    let _contexts = rt::guard(&raw mut contexts);
    let n = LocalVector_Context::size(&raw const contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector_Context::op_index(&raw mut contexts, i as usize);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // context -> context0 -> context -> context1.
        expected.incumbent_context = context;
        expected.function_context = *LocalVector_Context::op_index(&raw mut contexts, 1);
        Run(c"realm0.call1(call0, realm1.f)".as_ptr());
        Run(c"realm0.call1_via_call(call0, undefined, realm1.f)".as_ptr());
        Run(c"realm0.call_via_apply(call0, [realm1.f])".as_ptr());
        Run(c"realm0.call_via_reflect(call0, [realm1.f])".as_ptr());
        Run(c"realm0.call_spread(call_spread, realm1.f, 1, 2, 3)".as_ptr());
        Run(c"realm0.call1(construct0, realm1.f)".as_ptr());
        Run(c"realm0.call_spread(construct_via_reflect, realm1.f, [1, 2])".as_ptr());
        Run(c"realm0.call_spread(construct_spread, realm1.f, 1, 2)".as_ptr());
    }
    let _cmp = CmpLTImpl_i32_i32(0, expected.call_count);
    rt::check!(_cmp, V8_Fatal, c"0 < expected.call_count");
}

pub static register_IncumbentContextTest_WithBuiltins4: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IncumbentContextTest_WithBuiltins4() {
    RegisterThreadedTest::ctor(
        register_IncumbentContextTest_WithBuiltins4.p(),
        Some(TestIncumbentContextTest_WithBuiltins4),
        c"IncumbentContextTest_WithBuiltins4".as_ptr(),
    );
}

pub static register_test_IncumbentContextTest_WithBuiltins4: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IncumbentContextTest_WithBuiltins4() {
    CcTest::ctor(
        register_test_IncumbentContextTest_WithBuiltins4.p(),
        Some(TestIncumbentContextTest_WithBuiltins4),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_WithBuiltins4".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_IncumbentContextTest_WithBuiltins4.p());
}
