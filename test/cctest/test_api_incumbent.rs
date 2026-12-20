// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-incumbent.cc

use crate::include::v8_context::{BackupIncumbentScope, Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{Integer, undefined};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::optional::{OptionalMoveBaseBackupIncumbentScope, optional_2};
use crate::lib::span::span;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_lt, cmp_eq_impl_local, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::copies::base::logging::cmp_eq_impl_isize_i32;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::cctest::cctest::{ApiTestFuzzer, CcTest, RegisterThreadedTest, compile_run_str, v8_str};

pub unsafe fn empty_handler(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::fuzz();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentTestExpectations {
    pub incumbent_context: Local<Context>,
    pub function_context: Local<Context>,
    pub call_count: i32,
}

impl IncumbentTestExpectations {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { incumbent_context: Local::<Context>::new(), function_context: Local::<Context>::new(), call_count: 0 }
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const INCUMBENT_TEST_EXPECTATIONS_TAG: u16 = 13;

/// This callback checks that the incumbent context equals to the expected one
/// and returns the function's context ID (i.e. "globalThis.id").
pub unsafe fn function_with_incumbent_check(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ApiTestFuzzer::fuzz();
    let expected = External::value(
        Local::<External>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_external()),
        INCUMBENT_TEST_EXPECTATIONS_TAG,
    ) as *mut IncumbentTestExpectations;
    (*expected).call_count = (*expected).call_count.wrapping_add(1);
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let _cmp = cmp_eq_impl_local::<Context, Context>(&raw const (*expected).function_context, &raw const context);
    rt::check!(_cmp, v8_fatal, c"expected->function_context == context");
    let _cmp = cmp_eq_impl_local::<Context, Context>(
        &raw const (*expected).incumbent_context,
        &Isolate::get_incumbent_context(isolate),
    );
    rt::check!(_cmp, v8_fatal, c"expected->incumbent_context == isolate->GetIncumbentContext()");
    if FunctionCallbackInfo::<Value>::is_construct_call(info) {
        let mut instance = Function::new_instance_with_argc(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                Some(empty_handler),
                Local::<Data>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ))),
            context,
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
        ReturnValue::<Value>::set_local::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<Object>::to_local_checked(&raw mut instance),
        );
    } else {
        let value = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"id".as_ptr())),
        ));
        ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), value);
    }
}

/// Creates test contexts in the folloing way:
/// 1) Each context can access other contexts,
/// 2) Each context is equipped with various user-level function that call
///    other functions provided as an argument,
/// 3) The helper functions in i-th context are optimized to i-th level:
///    Ignition, Sparkplug, Maglev, TurboFan.
/// 4) Each callee function is supposed to be monomorphic in each testing
///    scenario so that the optimizing compiler could inling the callee.
/// 5) Each context gets an Api function "f" which checks current context
///    and incumbent context against expected ones. The function can be called
///    as a constructor.
/// 6) The tests should setup a call chain in such a way that function "f" is
///    called from each context, thus we can test that get_incumbent_context
///    works correctly for each compiler.
pub unsafe fn setup_cross_context_test(
    ret: *mut LocalVector<Context>,
    isolate: *mut Isolate,
    expected: *mut IncumbentTestExpectations,
) {
    let n: i32 = 4; // Ignition, Sparkplug, Maglev, TurboFan.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).baseline_batch_compilation, false);
    *ret = LocalVector::<Context>::new(isolate);
    let _contexts = rt::guard(ret);
    let token = v8_str(c"<security token>".as_ptr());
    for i in 0..n {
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
        LocalVector::<Context>::push_back(ret, context);
        // Allow cross-domain access.
        Context::set_security_token(Local::<Context>::arrow(&raw const context), Local::<Value>::from_local(token));
        // Set 'id' property on the Object.prototype in each realm.
        {
            rt::object!(context_scope = ContextScope::construct(context));
            rt::local!(src, array<i8, 30>);
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 30>, 30>(src),
                c"Object.prototype.id = %d".as_ptr(),
                rt::va!(i),
            );
            compile_run_str(array::<i8, 30>::data(src));
        }
    }
    let expected_incumbent_context_ptr =
        External::make(isolate, expected as *mut rt::c_void, INCUMBENT_TEST_EXPECTATIONS_TAG);
    // Create cross-realm references in every realm's global object and
    // a constructor function that also checks the incumbent context.
    for i in 0..n {
        let context = *LocalVector::<Context>::index(ret, i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // Add "realmX" properties referencing contextX->global.
        for j in 0..n {
            let another_context = *LocalVector::<Context>::index(ret, j as usize);
            rt::local!(name, array<i8, 30>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 30>, 30>(name), c"realm%d".as_ptr(), rt::va!(j));
            check!(
                Maybe::<bool>::from_just_mut(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(v8_str(array::<i8, 30>::data(name))),
                    Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(
                        &raw const another_context
                    )))
                )),
                c"context->Global() ->Set(context, v8_str(name.data()), another_context->Global()) .FromJust()"
            );
            // Check that 'id' property matches the realm index.
            rt::local!(src, array<i8, 30>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 30>, 30>(src), c"realm%d.id".as_ptr(), rt::va!(j));
            let value = compile_run_str(array::<i8, 30>::data(src));
            let _cmp = cmp_eq_impl_isize_i32(j, Integer::value(Local::<Integer>::arrow(&value.as_integer())));
            rt::check!(_cmp, v8_fatal, c"j == value.As<Integer>()->Value()");
        }
        // Create some helper functions so we can chain calls:
        //   call2(call1, call0, f)
        //   call2(call1, construct0, f)
        //   ...
        // and tier them up to the i-th level.
        compile_run_str(c"\n        // This funcs set is used for collecting the names of the helper\n        // functions defined below. We have to query the property names\n        // in a separate script because otherwise the function definitions\n        // would be hoisted above and it wouldn't be possible to compute the\n        // diff of properties set before and after the functions are defined.\n        var funcs = Object.getOwnPropertyNames(globalThis);\n    ".as_ptr());
        compile_run_str(c"\n        function call_spread(g, ...args) { return g(...args); }\n        function call_via_apply(g, args_array) {\n          return g.apply(undefined, args_array);\n        }\n        function call_via_reflect(g, args_array) {\n          return Reflect.apply(g, undefined, args_array);\n        }\n        function construct_spread(g, ...args) { return new g(...args); }\n        function construct_via_reflect(g, args_array) {\n          return Reflect.construct(g, args_array);\n        }\n\n        function call0(g) { return g(); }\n        function call0_via_call(g, self) { return g.call(self); }\n\n        function construct0(g) { return new g(); }\n\n        function call1(f, arg) { return f(arg); }\n        function call1_via_call(g, self, arg) { return g.call(self, arg); }\n\n        function call2(f, arg1, arg2) { return f(arg1, arg2); }\n        function call2_via_call(g, self, arg1, arg2) {\n          return g.call(self, arg1, arg2);\n        }\n\n        // Get only names of the functions added above.\n        funcs = (Object.getOwnPropertyNames(globalThis).filter(\n          (name) => { return !funcs.includes(name); }\n        ));\n        if (funcs.length == 0) {\n          // Sanity check that the script is not broken.\n          %SystemBreak();\n        }\n        // Convert names to functions.\n        funcs = funcs.map((name) => globalThis[name]);\n\n        // Compile them according to current context's level ('id' value).\n        if (id > 0) {\n          console.log(\"=== #\"+id);\n          if (id == 1 && %IsSparkplugEnabled()) {\n            funcs.forEach((f) => {\n              %CompileBaseline(f);\n            });\n          } else if (id == 2 && %IsMaglevEnabled()) {\n            funcs.forEach((f) => {\n              %PrepareFunctionForOptimization(f);\n              %OptimizeMaglevOnNextCall(f);\n            });\n          } else if (id == 3 && %IsTurbofanEnabled()) {\n            funcs.forEach((f) => {\n              %PrepareFunctionForOptimization(f);\n              %OptimizeFunctionOnNextCall(f);\n            });\n          }\n        }\n    ".as_ptr());
        let func = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            context,
            Some(function_with_incumbent_check),
            Local::<Data>::from_local_external(expected_incumbent_context_ptr),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ));
        rt::local!(name, array<i8, 30>);
        sn_print_f(<span<i8>>::from_array::<array<i8, 30>, 30>(name), c"realm%d.f".as_ptr(), rt::va!(i));
        Function::set_name(Local::<Function>::arrow(&raw const func), v8_str(array::<i8, 30>::data(name)));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(v8_str(c"f".as_ptr())),
                Local::<Value>::from_local_function(func)
            )),
            c"context->Global()->Set(context, v8_str(\"f\"), func).FromJust()"
        );
    }
    core::mem::forget(_contexts);
}

pub unsafe fn run(source: *const i8) {
    check!(!compile_run_str(source).base.base.is_empty(), c"!CompileRun(source).IsEmpty()");
}

pub unsafe fn incumbent_context_test_api(with_api_incumbent: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, &raw mut expected));
    let n = LocalVector::<Context>::size(contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector::<Context>::index(contexts, i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        let context0 = *LocalVector::<Context>::index(contexts, 0);
        let mut context2 = *LocalVector::<Context>::index(contexts, 2);
        rt::scoped!(optional_2<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope>, incumbent_scope = optional_2::<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope>::new());
        if with_api_incumbent {
            // context -> set incumbent (context2) -> context0.
            optional_2::<BackupIncumbentScope, OptionalMoveBaseBackupIncumbentScope>::emplace_context(
                &raw mut incumbent_scope,
                &raw mut context2,
            );
            expected.incumbent_context = context2;
            expected.function_context = context0;
        } else {
            // context -> context0.
            expected.incumbent_context = context;
            expected.function_context = context0;
        }
        // realm0.f()
        let realm0_f = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context0))),
            context,
            Local::<Value>::from_local(v8_str(c"f".as_ptr())),
        ))
        .as_function();
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const realm0_f),
            context,
            Local::<Value>::from_local_primitive(undefined(isolate)),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        // new realm0.f()
        MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const realm0_f),
            context,
        ));
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub unsafe fn test_incumbent_context_test_api() { incumbent_context_test_api(false); }

pub static REGISTER_INCUMBENT_CONTEXT_TEST_API: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_api() {
    RegisterThreadedTest::construct(
        REGISTER_INCUMBENT_CONTEXT_TEST_API.p(),
        Some(test_incumbent_context_test_api),
        c"IncumbentContextTest_Api".as_ptr(),
    );
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_api() {
    CcTest::construct(
        REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API.p(),
        Some(test_incumbent_context_test_api),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_Api".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API.p());
}

pub unsafe fn test_incumbent_context_test_api_with_incumbent() { incumbent_context_test_api(true); }

pub static REGISTER_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_api_with_incumbent() {
    RegisterThreadedTest::construct(
        REGISTER_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT.p(),
        Some(test_incumbent_context_test_api_with_incumbent),
        c"IncumbentContextTest_ApiWithIncumbent".as_ptr(),
    );
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_api_with_incumbent() {
    CcTest::construct(
        REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT.p(),
        Some(test_incumbent_context_test_api_with_incumbent),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_ApiWithIncumbent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_API_WITH_INCUMBENT.p());
}

pub unsafe fn test_incumbent_context_test_basic1() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, &raw mut expected));
    let n = LocalVector::<Context>::size(contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector::<Context>::index(contexts, i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context0.
        expected.incumbent_context = context;
        expected.function_context = *LocalVector::<Context>::index(contexts, 0);
        run(c"realm0.f()".as_ptr());
        run(c"realm0.f.call(realm0)".as_ptr());
        run(c"realm0.f.apply(realm0)".as_ptr());
        run(c"Reflect.apply(realm0.f, undefined, [])".as_ptr());
        run(c"call_spread(realm0.f)".as_ptr());
        run(c"new realm0.f()".as_ptr());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_BASIC1: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_basic1() {
    RegisterThreadedTest::construct(
        REGISTER_INCUMBENT_CONTEXT_TEST_BASIC1.p(),
        Some(test_incumbent_context_test_basic1),
        c"IncumbentContextTest_Basic1".as_ptr(),
    );
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_basic1() {
    CcTest::construct(
        REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC1.p(),
        Some(test_incumbent_context_test_basic1),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_Basic1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC1.p());
}

pub unsafe fn test_incumbent_context_test_basic2() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, &raw mut expected));
    let n = LocalVector::<Context>::size(contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector::<Context>::index(contexts, i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context -> context0.
        expected.incumbent_context = context;
        expected.function_context = *LocalVector::<Context>::index(contexts, 0);
        run(c"call0(realm0.f)".as_ptr());
        run(c"call0_via_call(realm0.f, realm0)".as_ptr());
        run(c"call_via_apply(realm0.f, [realm0])".as_ptr());
        run(c"call_via_reflect(realm0.f, [realm0])".as_ptr());
        run(c"call_spread(realm0.f, /* args */ 1, 2, 3)".as_ptr());
        run(c"construct0(realm0.f)".as_ptr());
        run(c"Reflect.construct(realm0.f, [])".as_ptr());
        run(c"construct_spread(realm0.f, /* args */ 1, 2, 3)".as_ptr());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_BASIC2: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_basic2() {
    RegisterThreadedTest::construct(
        REGISTER_INCUMBENT_CONTEXT_TEST_BASIC2.p(),
        Some(test_incumbent_context_test_basic2),
        c"IncumbentContextTest_Basic2".as_ptr(),
    );
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_basic2() {
    CcTest::construct(
        REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC2.p(),
        Some(test_incumbent_context_test_basic2),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_Basic2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_BASIC2.p());
}

pub unsafe fn test_incumbent_context_test_with_builtins3() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, &raw mut expected));
    let n = LocalVector::<Context>::size(contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector::<Context>::index(contexts, i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context2 -> context1 -> context.
        expected.incumbent_context = *LocalVector::<Context>::index(contexts, 1);
        expected.function_context = context;
        run(c"realm2.call1(realm1.call0, f)".as_ptr());
        run(c"realm2.call1_via_call(realm1.call0, realm1, f)".as_ptr());
        run(c"realm2.call_via_apply(realm1.call0, [f])".as_ptr());
        run(c"realm2.call_via_reflect(realm1.call0, [f])".as_ptr());
        run(c"realm2.call_spread(realm1.call_spread, f, 1, 2, 3)".as_ptr());
        run(c"realm2.call1(realm1.construct0, f)".as_ptr());
        run(c"realm2.call_spread(realm1.construct_via_reflect, f, [1, 2, 3])".as_ptr());
        run(c"realm2.call_spread(realm1.construct_spread, f, 1, 2, 3)".as_ptr());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_with_builtins3() {
    RegisterThreadedTest::construct(
        REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3.p(),
        Some(test_incumbent_context_test_with_builtins3),
        c"IncumbentContextTest_WithBuiltins3".as_ptr(),
    );
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_with_builtins3() {
    CcTest::construct(
        REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3.p(),
        Some(test_incumbent_context_test_with_builtins3),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_WithBuiltins3".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS3.p());
}

pub unsafe fn test_incumbent_context_test_with_builtins4() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut expected = IncumbentTestExpectations::new();
    rt::object!(LocalVector<Context>, contexts = setup_cross_context_test(isolate, &raw mut expected));
    let n = LocalVector::<Context>::size(contexts) as i32;
    // Check calls and construct calls using various sequences of context to
    // context switches.
    for i in 0..n {
        let context = *LocalVector::<Context>::index(contexts, i as usize);
        rt::object!(context_scope = ContextScope::construct(context));
        // context -> context0 -> context -> context1.
        expected.incumbent_context = context;
        expected.function_context = *LocalVector::<Context>::index(contexts, 1);
        run(c"realm0.call1(call0, realm1.f)".as_ptr());
        run(c"realm0.call1_via_call(call0, undefined, realm1.f)".as_ptr());
        run(c"realm0.call_via_apply(call0, [realm1.f])".as_ptr());
        run(c"realm0.call_via_reflect(call0, [realm1.f])".as_ptr());
        run(c"realm0.call_spread(call_spread, realm1.f, 1, 2, 3)".as_ptr());
        run(c"realm0.call1(construct0, realm1.f)".as_ptr());
        run(c"realm0.call_spread(construct_via_reflect, realm1.f, [1, 2])".as_ptr());
        run(c"realm0.call_spread(construct_spread, realm1.f, 1, 2)".as_ptr());
    }
    check_lt!(0, expected.call_count, c"0 < expected.call_count");
}

pub static REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_incumbent_context_test_with_builtins4() {
    RegisterThreadedTest::construct(
        REGISTER_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4.p(),
        Some(test_incumbent_context_test_with_builtins4),
        c"IncumbentContextTest_WithBuiltins4".as_ptr(),
    );
}

pub static REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_incumbent_context_test_with_builtins4() {
    CcTest::construct(
        REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4.p(),
        Some(test_incumbent_context_test_with_builtins4),
        c"../../test/cctest/test-api-incumbent.cc".as_ptr(),
        c"IncumbentContextTest_WithBuiltins4".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INCUMBENT_CONTEXT_TEST_WITH_BUILTINS4.p());
}
