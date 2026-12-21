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
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api.cc, test/cctest/test-api.h

use crate::imports::strcmp;
use crate::include::{v8_object, v8_primitive};
use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, FastApiCallbackOptions, FastOneByteString, Int64Representation, c_type_info_type,
};
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local};
use crate::include::v8_maybe::nothing;
use crate::include::v8_object::{DONT_ENUM, NONE, READ_ONLY, SideEffectType};
use crate::include::v8_persistent_handle::{Global, Persistent};
use crate::include::v8_primitive::{BigInt, Boolean, Integer, Number, String, Utf8Value};
use crate::include::v8_script::{UnboundModuleScript, UnboundScript};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_unwinder::is_external;
use crate::include::v8_util::{GlobalValueMap, PersistentContainerCallbackType, PersistentValueReference};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::WeakCallbackInfo;
use crate::lib::functional::{function_3, function_6};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::optional::OptionalTryCatch;
use crate::lib::ostream::print_str;
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::src::base::logging::{check, check_2, check_eq, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::copies::base::logging::{
    cmp_eq_impl_lhs_object_null, cmp_eq_impl_lhs_object_object, cmp_eq_impl_lhs_object_smi,
};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::execution::isolate;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_js_object, is_js_receiver_heap_object, is_primitive_heap_object, is_symbol_heap_object,
};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::is_boolean;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::cctest::cctest::{
    ApiCheckerResult, CcTest, LocalContext, V8_WRAPPER_OBJECT_INDEX, compile_run_str, get_internal_field,
    v8_compile_str, v8_run_int32value, v8_str,
};
use crate::test_::cctest::copies::include::v8_util::{DefaultGlobalMapTraits, StdGlobalValueMap};
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_true;
use crate::test_::cctest::heap::heap_utils::invoke_atomic_major_gc;
use crate::test_::cctest::test_api::{
    AllocationChecker, ApiNumberChecker, ApiObjectChecker, BasicApiChecker, Behavior, ConvertJSValueBool,
    ConvertJSValueF32, ConvertJSValueF64, ConvertJSValueI32, ConvertJSValueIsize, ConvertJSValueU32,
    ConvertJSValueUsize, P_GETTER_COUNT_3, RecursiveReentrantJSChecker, ReturnValueChecker, SeqOneByteStringChecker,
    TEST_CONFIG_TAG, TEST_PTR_TAG, TEST_TYPE_TAG_A, ThrowInReentrantJSChecker, UnexpectedObjectChecker,
    WeakCallCounter, fast_return_value_callback_plain, fast_return_value_callback_plain_bool,
    fast_return_value_callback_plain_f64, fast_return_value_callback_plain_object,
    fast_return_value_callback_plain_u32, fast_return_value_callback_plain_void, get, int_key_to_void_pointer,
    new_object_for_int_key,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn check_return_value_impl_array(
    v8_isolate: Ptr<Isolate>,
    return_value: ReturnValue<Array>,
    callback: usize,
) {
    check_eq!(CcTest::isolate(), v8_isolate, c"CcTest::isolate() == v8_isolate");
    check_eq!(v8_isolate, return_value.get_isolate(), c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    let default_value = TaggedObject::new();
    // TODO(ishell): enumerator callback's return value is initialized with
    // undefined even though it's supposed to return v8::Array.
    default_value.assign(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    let check_value_map = move |return_value: ReturnValue<Array>| -> bool {
        let obj = get(return_value);
        // TODO(ishell): enumerator callback's return value is initialized with
        // undefined even though it's supposed to return v8::Array.
        is_undefined_object(obj) || is_js_object(obj)
    };
    // Default state.
    let a = get(return_value);
    let _cmp = cmp_eq_impl_lhs_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate.is_profiling() {
        check!(is_external(isolate.current_vm_state()), c"v8::IsExternal(isolate->current_vm_state())");
        check_2!(isolate.external_callback_scope(), c"isolate->external_callback_scope()");
        check_eq!(
            callback,
            isolate.external_callback_scope().callback(),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value_impl_boolean(
    v8_isolate: Ptr<Isolate>,
    return_value: ReturnValue<Boolean>,
    callback: usize,
) {
    check_eq!(CcTest::isolate(), v8_isolate, c"CcTest::isolate() == v8_isolate");
    check_eq!(v8_isolate, return_value.get_isolate(), c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    let default_value = TaggedObject::new();
    default_value.assign(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base);
    let check_value_map = move |return_value: ReturnValue<Boolean>| -> bool {
        let obj = get(return_value);
        is_boolean(obj)
    };
    // Default state.
    let a = get(return_value);
    let _cmp = cmp_eq_impl_lhs_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_bool(true);
    let _cmp = cmp_eq_impl_true(get(return_value), ReadOnlyRoots::from_isolate(isolate).true_value());
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::ReadOnlyRoots(isolate).true_value()");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate.is_profiling() {
        check!(is_external(isolate.current_vm_state()), c"v8::IsExternal(isolate->current_vm_state())");
        check_2!(isolate.external_callback_scope(), c"isolate->external_callback_scope()");
        check_eq!(
            callback,
            isolate.external_callback_scope().callback(),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value_impl_integer(
    v8_isolate: Ptr<Isolate>,
    return_value: ReturnValue<Integer>,
    callback: usize,
) {
    check_eq!(CcTest::isolate(), v8_isolate, c"CcTest::isolate() == v8_isolate");
    check_eq!(v8_isolate, return_value.get_isolate(), c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    let default_value = TaggedObject::new();
    default_value.assign(Smi::zero().base);
    let check_value_map = move |return_value: ReturnValue<Integer>| -> bool {
        let obj = get(return_value);
        is_number(obj)
    };
    // Default state.
    let a = get(return_value);
    let _cmp = cmp_eq_impl_lhs_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_i32(42);
    let _cmp = cmp_eq_impl_lhs_object_smi(get(return_value), Smi::from_int(42));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(42)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_i32(-153);
    let _cmp = cmp_eq_impl_lhs_object_smi(get(return_value), Smi::from_int(-153));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(-153)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate.is_profiling() {
        check!(is_external(isolate.current_vm_state()), c"v8::IsExternal(isolate->current_vm_state())");
        check_2!(isolate.external_callback_scope(), c"isolate->external_callback_scope()");
        check_eq!(
            callback,
            isolate.external_callback_scope().callback(),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value_impl_value(
    v8_isolate: Ptr<Isolate>,
    return_value: ReturnValue<Value>,
    callback: usize,
) {
    check_eq!(CcTest::isolate(), v8_isolate, c"CcTest::isolate() == v8_isolate");
    check_eq!(v8_isolate, return_value.get_isolate(), c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    let default_value = TaggedObject::new();
    default_value.assign(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    let check_value_map = move |return_value: ReturnValue<Value>| -> bool {
        let obj = get(return_value);
        // TODO(ishell): just `return IsJSAny(obj);` when available.
        // Similar to v8::Data::is_value().
        if is_smi_object(obj) {
            return true;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(obj);
        if is_symbol_heap_object(heap_object) {
            return !cast::<Symbol, HeapObject, _, Tagged<Symbol>>(heap_object).is_any_private();
        }
        is_primitive_heap_object(heap_object) || is_js_receiver_heap_object(heap_object)
    };
    // Default state.
    let a = get(return_value);
    let _cmp = cmp_eq_impl_lhs_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_bool(true);
    let _cmp = cmp_eq_impl_true(get(return_value), ReadOnlyRoots::from_isolate(isolate).true_value());
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::ReadOnlyRoots(isolate).true_value()");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_i32(42);
    let _cmp = cmp_eq_impl_lhs_object_smi(get(return_value), Smi::from_int(42));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(42)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_i32(-153);
    let _cmp = cmp_eq_impl_lhs_object_smi(get(return_value), Smi::from_int(-153));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(-153)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    return_value.set_null();
    let _cmp = cmp_eq_impl_lhs_object_null(get(return_value), ReadOnlyRoots::from_isolate(isolate).null_value());
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::ReadOnlyRoots(isolate).null_value()");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // Reset to default state.
    return_value.set_local(Local::<v8_object::Object>::new());
    let a_2 = get(return_value);
    let _cmp = cmp_eq_impl_lhs_object_object(default_value, a_2);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate.is_profiling() {
        check!(is_external(isolate.current_vm_state()), c"v8::IsExternal(isolate->current_vm_state())");
        check_2!(isolate.external_callback_scope(), c"isolate->external_callback_scope()");
        check_eq!(
            callback,
            isolate.external_callback_scope().callback(),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value(info: Ptr<FunctionCallbackInfo<Value>>, callback: usize) {
    check_return_value_impl_value(info.get_isolate(), info.get_return_value(), callback);
}

pub unsafe fn get_data(data: Local<Data>) -> Ptr<i32> { External::cast(data.deref()).value(TEST_CONFIG_TAG).cast() }

pub unsafe fn test_function_template_initializer(
    handler: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    handler_2: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    // Test constructor calls.
    {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let fun_templ = FunctionTemplate::make(
            isolate,
            handler,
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
        let fun = Ptr::to(&mut fun_templ.get_function(env.local())).to_local_checked();
        check!(
            Ptr::to(&mut env.arrow().global().set(
                env.local(),
                Local::from_local(v8_str(c"obj".p())),
                Local::from_local_function(fun)
            ))
            .from_just_move(),
            c"env->Global()->Set(env.local(), v8_str(\"obj\"), fun).FromJust()"
        );
        let script = v8_compile_str(c"obj()".p());
        for _ in 0..30i32 {
            check_eq!(102, v8_run_int32value(script), c"102 == v8_run_int32value(script)");
        }
    }
    // Use set_call_handler to initialize a function template, should work like
    // the previous one.
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        None,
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
    fun_templ.set_call_handler(
        handler_2,
        Local::new(),
        SideEffectType::HasSideEffect,
        Ptr::to(&mut span::<CFunction>::new()),
    );
    let fun = Ptr::to(&mut fun_templ.get_function(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_function(fun)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), fun).FromJust()"
    );
    let script = v8_compile_str(c"obj()".p());
    for _ in 0..30i32 {
        check_eq!(102, v8_run_int32value(script), c"102 == v8_run_int32value(script)");
    }
}

pub unsafe fn test_function_template_accessor(
    constructor: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    accessor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
) {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        constructor,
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
    fun_templ.prototype_template().set(
        Local::from_local_symbol(v8_primitive::Symbol::get_to_string_tag(isolate)),
        Local::from_local(v8_str(c"funky".p())),
        READ_ONLY | DONT_ENUM,
    );
    fun_templ.instance_template().set_native_data_property(
        Local::from_local(v8_str(c"m".p())),
        accessor,
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let fun = Ptr::to(&mut fun_templ.get_function(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_function(fun)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), fun).FromJust()"
    );
    let result = compile_run_str(c"(new obj()).toString()".p());
    check!(
        Ptr::to(&mut v8_str(c"[object funky]".p()).equals(env.local(), result)).from_just_move(),
        c"v8_str(\"[object funky]\")->Equals(env.local(), result).FromJust()"
    );
    compile_run_str(c"var obj_instance = new obj();".p());
    let mut script = v8_compile_str(c"obj_instance.x".p());
    for _ in 0..30i32 {
        check_eq!(1, v8_run_int32value(script), c"1 == v8_run_int32value(script)");
    }
    script = v8_compile_str(c"obj_instance.m".p());
    for _ in 0..30i32 {
        check_eq!(239, v8_run_int32value(script), c"239 == v8_run_int32value(script)");
    }
}

pub unsafe fn test_simple_callback(callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>) {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    let mut script = v8_compile_str(c"callback_object.callback(17)".p());
    for _ in 0..30i32 {
        check_eq!(51424, v8_run_int32value(script), c"51424 == v8_run_int32value(script)");
    }
    script = v8_compile_str(c"callback_object.callback(17, 24)".p());
    for _ in 0..30i32 {
        check_eq!(51425, v8_run_int32value(script), c"51425 == v8_run_int32value(script)");
    }
}

pub unsafe fn test_fast_return_values_bool() -> Local<Value> {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_plain_bool);
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    scope.escape(compile_run_str(c"callback_object.callback()".p()))
}

pub unsafe fn test_fast_return_values_f64() -> Local<Value> {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_plain_f64);
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    scope.escape(compile_run_str(c"callback_object.callback()".p()))
}

pub unsafe fn test_fast_return_values_i32() -> Local<Value> {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_plain);
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    scope.escape(compile_run_str(c"callback_object.callback()".p()))
}

pub unsafe fn test_fast_return_values_u32() -> Local<Value> {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_plain_u32);
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    scope.escape(compile_run_str(c"callback_object.callback()".p()))
}

pub unsafe fn test_fast_return_values_object() -> Local<Value> {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_plain_object);
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    scope.escape(compile_run_str(c"callback_object.callback()".p()))
}

pub unsafe fn test_fast_return_values_void() -> Local<Value> {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_plain_void);
    object_template.set_isolate(
        isolate,
        c"callback".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    check!(
        Ptr::to(&mut (*env).deref().global().set(
            env.local(),
            Local::from_local(v8_str(c"callback_object".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    scope.escape(compile_run_str(c"callback_object.callback()".p()))
}

pub unsafe fn pass_unique(ret: Ptr<Global<String>>, unique: Ptr<Global<String>>) { unique.pass(ret); }

pub unsafe fn return_unique(ret: Ptr<Global<String>>, isolate: Ptr<Isolate>, global: Ptr<Persistent<String>>) {
    rt::scoped!(Global<String>, unique = Global::<String>::with_isolate_persistent_base(isolate, global.cast()));
    unique.pass(ret);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhantomStdMapTraits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackDataType {
    pub map: Ptr<GlobalValueMap<PhantomStdMapTraits>>,
    pub key: i32,
}

impl PhantomStdMapTraits {
    pub const CALLBACK_TYPE: PersistentContainerCallbackType = PersistentContainerCallbackType::WeakWithInternalFields;

    #[inline]
    pub unsafe fn weak_callback_parameter(
        map: Ptr<GlobalValueMap<Self>>,
        key: Ptr<i32>,
        value: Local<v8_object::Object>,
    ) -> Ptr<WeakCallbackDataType> {
        let data = rt::operator_new(size_of::<WeakCallbackDataType>()).cast::<WeakCallbackDataType>();
        data.m().map = map;
        data.m().key = *key;
        data
    }

    #[inline]
    pub unsafe fn map_from_weak_callback_info(
        data: Ptr<WeakCallbackInfo<WeakCallbackDataType>>,
    ) -> Ptr<GlobalValueMap<Self>> {
        data.get_parameter().map
    }

    #[inline]
    pub unsafe fn key_from_weak_callback_info(data: Ptr<WeakCallbackInfo<WeakCallbackDataType>>) -> i32 {
        data.get_parameter().key
    }

    #[inline]
    pub unsafe fn dispose_callback_data(data: Ptr<WeakCallbackDataType>) {
        if !data.is_null() {
            rt::operator_delete(data.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn dispose(isolate: Ptr<Isolate>, value: Ptr<Global<v8_object::Object>>, key: i32) {
        check_eq!(
            int_key_to_void_pointer(key),
            v8_object::Object::get_aligned_pointer_from_internal_field_object(value.cast(), 0, TEST_TYPE_TAG_A),
            c"IntKeyToVoidPointer(key) == v8::Object::GetAlignedPointerFromInternalField(value, 0, kTestTypeTagA)"
        );
    }

    #[inline]
    pub unsafe fn dispose_weak(info: Ptr<WeakCallbackInfo<WeakCallbackDataType>>) {
        let key = Self::key_from_weak_callback_info(info);
        check_eq!(
            int_key_to_void_pointer(key),
            info.get_internal_field(0),
            c"IntKeyToVoidPointer(key) == info.GetInternalField(0)"
        );
        Self::dispose_callback_data(info.get_parameter());
    }
}

pub unsafe fn test_global_value_map_global_value_map() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::scoped!(Global<ObjectTemplate>, templ = Global::<ObjectTemplate>::new());
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut t = ObjectTemplate::make(isolate, Local::new());
        t.set_internal_field_count(1);
        templ.reset_with_isolate(isolate, t.p());
    }
    rt::object!(map = GlobalValueMap::<PhantomStdMapTraits>::construct(isolate));
    let global_handles = isolate.cast::<isolate::Isolate>().global_handles();
    let initial_handle_count = global_handles.handles_count();
    check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut obj = map.get(7);
        check!(obj.base.is_empty(), c"obj.IsEmpty()");
        let expected = v8_object::Object::make(isolate);
        {
            let mut t: i32 = 7;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), expected));
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        obj = map.get(7);
        check!(
            Ptr::to(&mut expected.equals(env.local(), Local::from_local_object(obj))).from_just_move(),
            c"expected->Equals(env.local(), obj).FromJust()"
        );
        let mut ref_ = map.get_reference(7);
        check!(
            Ptr::to(&mut expected.equals(env.local(), Local::from_local_object(ref_.new_local(isolate))))
                .from_just_move(),
            c"expected->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
        rt::object!(Global<v8_object::Object>, mut removed = map.remove::<{ PhantomStdMapTraits::CALLBACK_TYPE as u32 }, WeakCallbackDataType, WeakCallbackDataType>(7));
        check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
        check!(expected.eq_persistent_base(removed.base.p()), c"expected == removed");
        {
            rt::object!(Global<v8_object::Object>, t = map.remove::<{ PhantomStdMapTraits::CALLBACK_TYPE as u32 }, WeakCallbackDataType, WeakCallbackDataType>(7));
            removed.assign(t);
        }
        check!(removed.is_empty(), c"removed.IsEmpty()");
        {
            let mut t: i32 = 8;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), expected));
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        {
            let mut t: i32 = 8;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), expected));
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        let mut ref_ = PersistentValueReference::<PhantomStdMapTraits>::new();
        let expected2 = new_object_for_int_key(isolate, templ.p(), 8);
        {
            let mut t: i32 = 8;
            rt::scoped!(Global<v8_object::Object>, t_2 = Global::with_isolate(isolate, expected2));
            rt::object!(Global<v8_object::Object>, t_3 = map.set_global(t.p(), t_2.p(), ref_.p()));
            removed.assign(t_3);
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        check!(expected.eq_persistent_base(removed.base.p()), c"expected == removed");
        check!(
            Ptr::to(&mut expected2.equals(env.local(), Local::from_local_object(ref_.new_local(isolate))))
                .from_just_move(),
            c"expected2->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
    }
    check_eq!(
        initial_handle_count.wrapping_add(1),
        global_handles.handles_count(),
        c"initial_handle_count + 1 == global_handles->handles_count()"
    );
    if map.is_weak::<{ PhantomStdMapTraits::CALLBACK_TYPE as u32 }>() {
        // We need to invoke GC without stack, otherwise the weak reference may not
        // be cleared because of conservative stack scanning.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
        invoke_atomic_major_gc(CcTest::heap());
    } else {
        map.clear::<{ PhantomStdMapTraits::CALLBACK_TYPE as u32 }, WeakCallbackDataType, _>();
    }
    check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
    check_eq!(
        initial_handle_count,
        global_handles.handles_count(),
        c"initial_handle_count == global_handles->handles_count()"
    );
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = new_object_for_int_key(isolate, templ.p(), 9);
        {
            let mut t: i32 = 9;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), value));
        }
        map.clear::<{ PhantomStdMapTraits::CALLBACK_TYPE as u32 }, WeakCallbackDataType, _>();
    }
    check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
    check_eq!(
        initial_handle_count,
        global_handles.handles_count(),
        c"initial_handle_count == global_handles->handles_count()"
    );
}

pub unsafe fn test_global_value_map_std_global_value_map() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    rt::scoped!(Global<ObjectTemplate>, templ = Global::<ObjectTemplate>::new());
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut t = ObjectTemplate::make(isolate, Local::new());
        t.set_internal_field_count(1);
        templ.reset_with_isolate(isolate, t.p());
    }
    rt::object!(map = StdGlobalValueMap::construct(isolate));
    let global_handles = isolate.cast::<isolate::Isolate>().global_handles();
    let initial_handle_count = global_handles.handles_count();
    check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut obj = map.get(7);
        check!(obj.base.is_empty(), c"obj.IsEmpty()");
        let expected = v8_object::Object::make(isolate);
        {
            let mut t: i32 = 7;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), expected));
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        obj = map.get(7);
        check!(
            Ptr::to(&mut expected.equals(env.local(), Local::from_local_object(obj))).from_just_move(),
            c"expected->Equals(env.local(), obj).FromJust()"
        );
        let mut ref_ = map.get_reference(7);
        check!(
            Ptr::to(&mut expected.equals(env.local(), Local::from_local_object(ref_.new_local(isolate))))
                .from_just_move(),
            c"expected->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
        rt::object!(Global<v8_object::Object>, mut removed = map.remove::<{ DefaultGlobalMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, ()>(7));
        check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
        check!(expected.eq_persistent_base(removed.base.p()), c"expected == removed");
        {
            rt::object!(
                Global<v8_object::Object>,
                t = map.remove::<{ DefaultGlobalMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, ()>(7)
            );
            removed.assign(t);
        }
        check!(removed.is_empty(), c"removed.IsEmpty()");
        {
            let mut t: i32 = 8;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), expected));
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        {
            let mut t: i32 = 8;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), expected));
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        let mut ref_ = PersistentValueReference::<DefaultGlobalMapTraits>::new();
        let expected2 = new_object_for_int_key(isolate, templ.p(), 8);
        {
            let mut t: i32 = 8;
            rt::scoped!(Global<v8_object::Object>, t_2 = Global::with_isolate(isolate, expected2));
            rt::object!(Global<v8_object::Object>, t_3 = map.set_global(t.p(), t_2.p(), ref_.p()));
            removed.assign(t_3);
        }
        check_eq!(1, map.size() as i32, c"1 == static_cast<int>(map.Size())");
        check!(expected.eq_persistent_base(removed.base.p()), c"expected == removed");
        check!(
            Ptr::to(&mut expected2.equals(env.local(), Local::from_local_object(ref_.new_local(isolate))))
                .from_just_move(),
            c"expected2->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
    }
    check_eq!(
        initial_handle_count.wrapping_add(1),
        global_handles.handles_count(),
        c"initial_handle_count + 1 == global_handles->handles_count()"
    );
    if map.is_weak::<{ DefaultGlobalMapTraits::CALLBACK_TYPE as u32 }>() {
        // We need to invoke GC without stack, otherwise the weak reference may not
        // be cleared because of conservative stack scanning.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
        invoke_atomic_major_gc(CcTest::heap());
    } else {
        map.clear::<{ DefaultGlobalMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, _>();
    }
    check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
    check_eq!(
        initial_handle_count,
        global_handles.handles_count(),
        c"initial_handle_count == global_handles->handles_count()"
    );
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = new_object_for_int_key(isolate, templ.p(), 9);
        {
            let mut t: i32 = 9;
            rt::object!(Global<v8_object::Object>, t_2 = map.set(t.p(), value));
        }
        map.clear::<{ DefaultGlobalMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, _>();
    }
    check_eq!(0, map.size() as i32, c"0 == static_cast<int>(map.Size())");
    check_eq!(
        initial_handle_count,
        global_handles.handles_count(),
        c"initial_handle_count == global_handles->handles_count()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallCounterAndPersistent {
    pub counter: Ptr<WeakCallCounter>,
    pub handle: Persistent<Value>,
}

impl WeakCallCounterAndPersistent {
    #[inline]
    pub unsafe fn destroy(&self) { self.handle.destroy(); }

    #[inline]
    pub unsafe fn new(counter: Ptr<WeakCallCounter>) -> Self { Self { counter, handle: Persistent::new() } }
}

pub unsafe fn weak_pointer_callback(data: Ptr<WeakCallbackInfo<WeakCallCounterAndPersistent>>) {
    check_eq!(1234, data.get_parameter().counter.id(), c"1234 == data.GetParameter()->counter->id()");
    data.get_parameter().counter.increment();
    data.get_parameter().handle.reset();
}

pub unsafe fn weak_pointer_callback_plain(p0: *const WeakCallbackInfo<WeakCallCounterAndPersistent>) {
    weak_pointer_callback(Ptr::new(p0))
}

pub unsafe fn load_ic_fast_api_direct_call_gc_move_stub(
    accessor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
) {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_native_data_property(
        Local::from_local(v8_str(c"p1".p())),
        accessor,
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Ptr::to(&mut context.arrow().global().set(context.local(), Local::from_local(v8_str(c"o1".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()))).from_just_move(), c"context->Global() ->Set(context.local(), v8_str(\"o1\"), obj->NewInstance(context.local()).ToLocalChecked()) .FromJust()");
    *P_GETTER_COUNT_3.p().m() = 0;
    let result = compile_run_str(c"function f() {  for (var i = 0; i < 30; i++) o1.p1;  return o1.p1}f();".p());
    check!(
        Ptr::to(&mut v8_str(c"Direct Getter Result".p()).equals(context.local(), result)).from_just_move(),
        c"v8_str(\"Direct Getter Result\") ->Equals(context.local(), result) .FromJust()"
    );
    check_eq!(31, *P_GETTER_COUNT_3.p(), c"31 == p_getter_count_3");
}

pub unsafe fn check_magic_comments_unbound_module_script(
    isolate: Ptr<Isolate>,
    unbound_script: Local<UnboundModuleScript>,
    expected_source_url: Ptr<i8>,
    expected_source_mapping_url: Ptr<i8>,
) {
    if !expected_source_url.is_null() {
        rt::object!(url = Utf8Value::construct(isolate, unbound_script.get_source_url()));
        check_eq!(
            0,
            strcmp(expected_source_url.raw(), (*url).deref_mut().raw()),
            c"0 == strcmp(expected_source_url, *url)"
        );
    } else {
        check!(unbound_script.get_source_url().is_undefined(), c"unbound_script->GetSourceURL()->IsUndefined()");
    }
    if !expected_source_mapping_url.is_null() {
        rt::object!(url = Utf8Value::construct(isolate, unbound_script.get_source_mapping_url()));
        check_eq!(
            0,
            strcmp(expected_source_mapping_url.raw(), (*url).deref_mut().raw()),
            c"0 == strcmp(expected_source_mapping_url, *url)"
        );
    } else {
        check!(
            unbound_script.get_source_mapping_url().is_undefined(),
            c"unbound_script->GetSourceMappingURL()->IsUndefined()"
        );
    }
}

pub unsafe fn check_magic_comments_unbound_script(
    isolate: Ptr<Isolate>,
    unbound_script: Local<UnboundScript>,
    expected_source_url: Ptr<i8>,
    expected_source_mapping_url: Ptr<i8>,
) {
    if !expected_source_url.is_null() {
        rt::object!(url = Utf8Value::construct(isolate, unbound_script.get_source_url()));
        check_eq!(
            0,
            strcmp(expected_source_url.raw(), (*url).deref_mut().raw()),
            c"0 == strcmp(expected_source_url, *url)"
        );
    } else {
        check!(unbound_script.get_source_url().is_undefined(), c"unbound_script->GetSourceURL()->IsUndefined()");
    }
    if !expected_source_mapping_url.is_null() {
        rt::object!(url = Utf8Value::construct(isolate, unbound_script.get_source_mapping_url()));
        check_eq!(
            0,
            strcmp(expected_source_mapping_url.raw(), (*url).deref_mut().raw()),
            c"0 == strcmp(expected_source_mapping_url, *url)"
        );
    } else {
        check!(
            unbound_script.get_source_mapping_url().is_undefined(),
            c"unbound_script->GetSourceMappingURL()->IsUndefined()"
        );
    }
}

impl BasicApiChecker<bool, ApiNumberChecker<bool>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: bool, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: bool) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueBool>(Ptr::new(p0))
    }
}

impl BasicApiChecker<bool, ReturnValueChecker<bool>, bool> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: bool, p2: *mut FastApiCallbackOptions) -> bool {
        Self::fast_callback_2(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: bool) -> bool {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<f64, ApiNumberChecker<f64>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f64) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueF64>(Ptr::new(p0))
    }
}

impl BasicApiChecker<f64, ReturnValueChecker<f64>, f64> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f64) -> f64 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<f32, ApiNumberChecker<f32>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueF32>(Ptr::new(p0))
    }
}

impl BasicApiChecker<f32, ReturnValueChecker<f32>, f32> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) -> f32 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f32) -> f32 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<i32, RecursiveReentrantJSChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<i32, AllocationChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<i32, ApiNumberChecker<i32>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueI32>(Ptr::new(p0))
    }
}

impl BasicApiChecker<i32, ReturnValueChecker<i32>, i32> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) -> i32 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) -> i32 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<i32, ThrowInReentrantJSChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<isize, ApiNumberChecker<isize>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: isize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: isize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueIsize>(Ptr::new(p0))
    }
}

impl BasicApiChecker<u32, ApiNumberChecker<u32>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: u32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueU32>(Ptr::new(p0))
    }
}

impl BasicApiChecker<u32, ReturnValueChecker<u32>, u32> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) -> u32 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: u32) -> u32 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<usize, ApiNumberChecker<usize>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: usize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<ConvertJSValueUsize>(Ptr::new(p0))
    }
}

impl BasicApiChecker<Local<Value>, ApiObjectChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: usize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl BasicApiChecker<Local<Value>, UnexpectedObjectChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: usize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback::<()>(Ptr::new(p0))
    }
}

impl ApiNumberChecker<bool> {
    #[inline]
    pub unsafe fn new(value: bool, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::new(),
            fast_value: false,
            slow_value: nothing::<bool>(),
            raise_exception,
            args_count,
        }
    }

    pub unsafe fn fast_callback_plain(p0: usize, p1: bool, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }
}

impl ApiNumberChecker<f64> {
    #[inline]
    pub unsafe fn new(value: f64, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::new(),
            fast_value: 0.0,
            slow_value: nothing::<f64>(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<f32> {
    #[inline]
    pub unsafe fn new(value: f32, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::new(),
            fast_value: 0.0,
            slow_value: nothing::<f32>(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<i32> {
    #[inline]
    pub unsafe fn new(value: i32, raise_exception: Behavior, args_count: i32) -> Self {
        Self { base: BasicApiChecker::new(), fast_value: 0, slow_value: nothing::<i32>(), raise_exception, args_count }
    }
}

impl ApiNumberChecker<isize> {
    #[inline]
    pub unsafe fn new(value: isize, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::new(),
            fast_value: 0,
            slow_value: nothing::<isize>(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<u32> {
    #[inline]
    pub unsafe fn new(value: u32, raise_exception: Behavior, args_count: i32) -> Self {
        Self { base: BasicApiChecker::new(), fast_value: 0, slow_value: nothing::<u32>(), raise_exception, args_count }
    }
}

impl ApiNumberChecker<usize> {
    #[inline]
    pub unsafe fn new(value: usize, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::new(),
            fast_value: 0,
            slow_value: nothing::<usize>(),
            raise_exception,
            args_count,
        }
    }
}

pub unsafe fn setup_test_bool_api_number_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<bool, ApiNumberChecker<bool>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, bool, *mut FastApiCallbackOptions), (), v8_object::Object, bool>(
                Some(BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, bool), (), v8_object::Object, bool>(
                Some(BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_bool_return_value_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<bool, ReturnValueChecker<bool>, bool>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p().m() = CFunction::make::<
            unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool,
            bool,
            v8_object::Object,
            bool,
        >(
            Some(BasicApiChecker::<bool, ReturnValueChecker<bool>, bool>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, bool) -> bool, bool, v8_object::Object, bool>(
                Some(BasicApiChecker::<bool, ReturnValueChecker<bool>, bool>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<bool, ReturnValueChecker<bool>, bool>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_f64_api_number_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<f64, ApiNumberChecker<f64>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER.p().m() = CFunction::make_2::<f64, (), _, false>(
            Some(BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER.p().m() = CFunction::make_3::<f64, (), _, false>(
            Some(BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_f64_return_value_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<f64, ReturnValueChecker<f64>, f64>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER.p().m() = CFunction::make_2::<f64, f64, _, true>(
            Some(BasicApiChecker::<f64, ReturnValueChecker<f64>, f64>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER.p().m() = CFunction::make_3::<f64, f64, _, true>(
            Some(BasicApiChecker::<f64, ReturnValueChecker<f64>, f64>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f64, ReturnValueChecker<f64>, f64>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_f32_api_number_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<f32, ApiNumberChecker<f32>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER.p().m() = CFunction::make_2::<f32, (), _, false>(
            Some(BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER.p().m() = CFunction::make_3::<f32, (), _, false>(
            Some(BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_f32_return_value_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<f32, ReturnValueChecker<f32>, f32>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER.p().m() = CFunction::make_2::<f32, f32, _, true>(
            Some(BasicApiChecker::<f32, ReturnValueChecker<f32>, f32>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER.p().m() = CFunction::make_3::<f32, f32, _, true>(
            Some(BasicApiChecker::<f32, ReturnValueChecker<f32>, f32>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f32, ReturnValueChecker<f32>, f32>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_recursive_reentrant_js_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<i32, RecursiveReentrantJSChecker, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, RecursiveReentrantJSChecker, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, RecursiveReentrantJSChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, RecursiveReentrantJSChecker, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_allocation_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<i32, AllocationChecker, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_ALLOCATION_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_ALLOCATION_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, AllocationChecker, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_ALLOCATION_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, AllocationChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> =
        if has_options { C_FUNC_OPTIONS_ALLOCATION_CHECKER.p() } else { C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER.p() };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, AllocationChecker, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_i32_api_number_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<i32, ApiNumberChecker<i32>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_i32_return_value_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<i32, ReturnValueChecker<i32>, i32>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32, i32, v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, ReturnValueChecker<i32>, i32>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32) -> i32, i32, v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, ReturnValueChecker<i32>, i32>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, ReturnValueChecker<i32>, i32>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_throw_in_reentrant_js_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<i32, ThrowInReentrantJSChecker, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, ThrowInReentrantJSChecker, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, i32), (), v8_object::Object, i32>(
                Some(BasicApiChecker::<i32, ThrowInReentrantJSChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, ThrowInReentrantJSChecker, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_isize(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<isize, ApiNumberChecker<isize>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_ISIZE_GUARD.begin() {
        *C_FUNC_OPTIONS_ISIZE.p().m() =
            CFunction::make::<unsafe fn(usize, isize, *mut FastApiCallbackOptions), (), v8_object::Object, isize>(
                Some(BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_ISIZE_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_ISIZE_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_ISIZE.p().m() = CFunction::make::<unsafe fn(usize, isize), (), v8_object::Object, isize>(
            Some(BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_ISIZE_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options { C_FUNC_OPTIONS_ISIZE.p() } else { C_FUNC_NO_OPTIONS_ISIZE.p() };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_u32_api_number_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<u32, ApiNumberChecker<u32>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, u32, *mut FastApiCallbackOptions), (), v8_object::Object, u32>(
                Some(BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, u32), (), v8_object::Object, u32>(
                Some(BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_u32_return_value_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<u32, ReturnValueChecker<u32>, u32>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32, u32, v8_object::Object, u32>(
                Some(BasicApiChecker::<u32, ReturnValueChecker<u32>, u32>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, u32) -> u32, u32, v8_object::Object, u32>(
                Some(BasicApiChecker::<u32, ReturnValueChecker<u32>, u32>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<u32, ReturnValueChecker<u32>, u32>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_usize(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<usize, ApiNumberChecker<usize>, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_USIZE_GUARD.begin() {
        *C_FUNC_OPTIONS_USIZE.p().m() =
            CFunction::make::<unsafe fn(usize, usize, *mut FastApiCallbackOptions), (), v8_object::Object, usize>(
                Some(BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_USIZE_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_USIZE_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_USIZE.p().m() = CFunction::make::<unsafe fn(usize, usize), (), v8_object::Object, usize>(
            Some(BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_USIZE_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options { C_FUNC_OPTIONS_USIZE.p() } else { C_FUNC_NO_OPTIONS_USIZE.p() };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_api_object_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<Local<Value>, ApiObjectChecker, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_API_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_API_OBJECT_CHECKER.p().m() = CFunction::make::<
            unsafe fn(usize, usize, *mut FastApiCallbackOptions),
            (),
            v8_object::Object,
            Local<Value>,
        >(
            Some(BasicApiChecker::<Local<Value>, ApiObjectChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_API_OBJECT_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, usize), (), v8_object::Object, Local<Value>>(
                Some(BasicApiChecker::<Local<Value>, ApiObjectChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> =
        if has_options { C_FUNC_OPTIONS_API_OBJECT_CHECKER.p() } else { C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER.p() };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<Local<Value>, ApiObjectChecker, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub unsafe fn setup_test_unexpected_object_checker(
    initial_value: Local<Value>,
    env: Ptr<LocalContext>,
    checker: Ptr<BasicApiChecker<Local<Value>, UnexpectedObjectChecker, ()>>,
    source_code: Ptr<i8>,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        try_catch.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    }
    if C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p().m() = CFunction::make::<
            unsafe fn(usize, usize, *mut FastApiCallbackOptions),
            (),
            v8_object::Object,
            Local<Value>,
        >(
            Some(BasicApiChecker::<Local<Value>, UnexpectedObjectChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p().m() =
            CFunction::make::<unsafe fn(usize, usize), (), v8_object::Object, Local<Value>>(
                Some(BasicApiChecker::<Local<Value>, UnexpectedObjectChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.end();
    }
    let c_func_ptr: Ptr<CFunction> = if has_options {
        C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p()
    };
    check_eq!(
        c_func_ptr.argument_info(0).get_type(),
        c_type_info_type::V8_VALUE,
        c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value"
    );
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<Local<Value>, UnexpectedObjectChecker, ()>::slow_callback_plain),
        Local::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        checker_templ.set_accept_any_receiver(false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    object_template.set_isolate(
        isolate,
        c"api_func".p(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.cast(), TEST_TYPE_TAG_A);
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"receiver".p())),
            Local::from_local_object(object)
        ))
        .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"value".p())), initial_value))
            .from_just_move(),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_2!(Use::new(Ptr::to(&mut compile_run_str(source_code))));
    if setup_try_catch { try_catch.arrow_mut_2().has_caught() } else { false }
}

pub static C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_USIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_API_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_ISIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_ALLOCATION_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_API_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_ALLOCATION_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_USIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_ISIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_USIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_USIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn check_equal_bool(actual: bool, expected: bool, error_msg: Ptr<ostringstream>) {
    if actual != expected {
        print_str(
            print_str(
                print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_bool(expected),
                c", actual: ".p(),
            )
            .shl_bool(actual),
            c")".p(),
        );
    }
}

pub unsafe fn check_equal_i32(actual: i32, expected: i32, error_msg: Ptr<ostringstream>) {
    if actual != expected {
        print_str(
            print_str(
                print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_i32(expected),
                c", actual: ".p(),
            )
            .shl_i32(actual),
            c")".p(),
        );
    }
}

pub unsafe fn check_equal_isize(actual: isize, expected: isize, error_msg: Ptr<ostringstream>) {
    if actual != expected {
        print_str(
            print_str(
                print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_isize(expected),
                c", actual: ".p(),
            )
            .shl_isize(actual),
            c")".p(),
        );
    }
}

pub unsafe fn check_equal_u32(actual: u32, expected: u32, error_msg: Ptr<ostringstream>) {
    if actual != expected {
        print_str(
            print_str(
                print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_u32(expected),
                c", actual: ".p(),
            )
            .shl_u32(actual),
            c")".p(),
        );
    }
}

pub unsafe fn check_equal_usize(actual: usize, expected: usize, error_msg: Ptr<ostringstream>) {
    if actual != expected {
        print_str(
            print_str(
                print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_usize(expected),
                c", actual: ".p(),
            )
            .shl_usize(actual),
            c")".p(),
        );
    }
}

pub unsafe fn check_equal_f64(actual: f64, expected: f64, error_msg: Ptr<ostringstream>) {
    if isnan_f64(expected) {
        if !isnan_f64(actual) {
            print_str(
                print_str(
                    print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_f64(expected),
                    c", actual: ".p(),
                )
                .shl_f64(actual),
                c")".p(),
            );
        }
    } else {
        // This differentiates between -0 and +0.
        if signbit_f64(actual) != signbit_f64(expected) || actual != expected {
            print_str(
                print_str(
                    print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_f64(expected),
                    c", actual: ".p(),
                )
                .shl_f64(actual),
                c")".p(),
            );
        }
    }
}

pub unsafe fn check_equal_f32(actual: f32, expected: f32, error_msg: Ptr<ostringstream>) {
    if isnan(expected) {
        if !isnan(actual) {
            print_str(
                print_str(
                    print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_f32(expected),
                    c", actual: ".p(),
                )
                .shl_f32(actual),
                c")".p(),
            );
        }
    } else {
        // This differentiates between -0 and +0.
        if signbit(actual) != signbit(expected) || actual != expected {
            print_str(
                print_str(
                    print_str(error_msg.cast(), c"Value mismatch (expected: ".p()).shl_f32(expected),
                    c", actual: ".p(),
                )
                .shl_f32(actual),
                c")".p(),
            );
        }
    }
}

impl SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6> {
    #[inline]
    pub unsafe fn destroy(&self) { self.func.destroy(); }

    #[inline]
    pub unsafe fn test_void(f: Ptr<function_6>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_VOID_GUARD.begin() {
            *C_FUNCTION_VOID.p().m() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString),
                (),
                v8_object::Object,
                Ptr<FastOneByteString>,
            >(Some(Self::fast_callback_plain_void), Int64Representation::Number);
            C_FUNCTION_VOID_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_void),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_VOID.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_6::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    #[inline]
    pub unsafe fn fast_callback(receiver: Local<v8_object::Object>, string: Ptr<FastOneByteString>) {
        let receiver_ptr = get_internal_field::<
            SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6>,
        >(receiver.deref(), TEST_TYPE_TAG_A);
        receiver_ptr.result.bitor_assign(ApiCheckerResult::FastCalled);
        receiver_ptr.func.call();
    }

    pub unsafe fn fast_callback_plain_void(p0: usize, p1: *const FastOneByteString) {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_ptr = get_internal_field::<
            SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6>,
        >(info.this_().deref(), TEST_TYPE_TAG_A);
        receiver_ptr.result.bitor_assign(ApiCheckerResult::SlowCalled);
        check!(info.index(0).is_string(), c"info[0]->IsString()");
        // do nothing
    }

    pub unsafe fn slow_callback_plain_void(p0: *const FunctionCallbackInfo<Value>) { Self::slow_callback(Ptr::new(p0)) }
}

impl SeqOneByteStringChecker<bool, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_bool(f: Ptr<function_3<bool>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_BOOL_GUARD.begin() {
            *C_FUNCTION_BOOL.p().m() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> bool,
                bool,
                v8_object::Object,
                Ptr<FastOneByteString>,
            >(Some(Self::fast_callback_plain_bool), Int64Representation::Number);
            C_FUNCTION_BOOL_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_bool),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_BOOL.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_bool(p0: usize, p1: *const FastOneByteString) -> bool {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn slow_callback_plain_bool(p0: *const FunctionCallbackInfo<Value>) { Self::slow_callback(Ptr::new(p0)) }
}

impl SeqOneByteStringChecker<f64, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_f64(f: Ptr<function_3<f64>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_F64_GUARD.begin() {
            *C_FUNCTION_F64.p().m() = CFunction::make_3::<*const FastOneByteString, f64, _, _>(
                Some(Self::fast_callback_plain_f64),
                Int64Representation::Number,
            );
            C_FUNCTION_F64_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_f64),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_F64.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_f64(p0: usize, p1: *const FastOneByteString) -> f64 {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn slow_callback_plain_f64(p0: *const FunctionCallbackInfo<Value>) { Self::slow_callback(Ptr::new(p0)) }
}

impl SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_f32(f: Ptr<function_3<f32>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_F32_GUARD.begin() {
            *C_FUNCTION_F32.p().m() = CFunction::make_3::<*const FastOneByteString, f32, _, _>(
                Some(Self::fast_callback_plain_f32),
                Int64Representation::Number,
            );
            C_FUNCTION_F32_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_f32),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_F32.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_f32(p0: usize, p1: *const FastOneByteString) -> f32 {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn slow_callback_f32(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }>>(
            info.this_().deref(),
            TEST_TYPE_TAG_A,
        );
        receiver_ptr.result.bitor_assign(ApiCheckerResult::SlowCalled);
        check!(info.index(0).is_string(), c"info[0]->IsString()");
        Ptr::to(&mut info.get_return_value()).set_f64(receiver_ptr.func.call() as f64);
    }

    pub unsafe fn slow_callback_plain_f32(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback_f32(Ptr::new(p0))
    }
}

impl SeqOneByteStringChecker<i32, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_i32(f: Ptr<function_3<i32>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_I32_GUARD.begin() {
            *C_FUNCTION_I32.p().m() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> i32,
                i32,
                v8_object::Object,
                Ptr<FastOneByteString>,
            >(Some(Self::fast_callback_plain_i32), Int64Representation::Number);
            C_FUNCTION_I32_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_i32),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_I32.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_i32(p0: usize, p1: *const FastOneByteString) -> i32 {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn slow_callback_plain_i32(p0: *const FunctionCallbackInfo<Value>) { Self::slow_callback(Ptr::new(p0)) }
}

impl SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }> {
    #[inline]
    pub unsafe fn test_isize_bigint(f: Ptr<function_3<isize>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_ISIZE_BIGINT_GUARD.begin() {
            *C_FUNCTION_ISIZE_BIGINT.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString) -> isize,
                    isize,
                    v8_object::Object,
                    Ptr<FastOneByteString>,
                >(Some(Self::fast_callback_plain_isize_bigint), Int64Representation::BigInt);
            C_FUNCTION_ISIZE_BIGINT_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_isize_bigint),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_ISIZE_BIGINT.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_isize_bigint(p0: usize, p1: *const FastOneByteString) -> isize {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn slow_callback_isize(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }>>(
            info.this_().deref(),
            TEST_TYPE_TAG_A,
        );
        receiver_ptr.result.bitor_assign(ApiCheckerResult::SlowCalled);
        check!(info.index(0).is_string(), c"info[0]->IsString()");
        Ptr::to(&mut info.get_return_value()).set_local(BigInt::make(info.get_isolate(), receiver_ptr.func.call()));
    }

    pub unsafe fn slow_callback_plain_isize_bigint(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback_isize(Ptr::new(p0))
    }
}

impl SeqOneByteStringChecker<isize, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_isize_number(f: Ptr<function_3<isize>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_ISIZE_NUMBER_GUARD.begin() {
            *C_FUNCTION_ISIZE_NUMBER.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString) -> isize,
                    isize,
                    v8_object::Object,
                    Ptr<FastOneByteString>,
                >(Some(Self::fast_callback_plain_isize_number), Int64Representation::Number);
            C_FUNCTION_ISIZE_NUMBER_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_isize_number),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_ISIZE_NUMBER.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_isize_number(p0: usize, p1: *const FastOneByteString) -> isize {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn slow_callback_plain_isize_number(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback(Ptr::new(p0))
    }
}

impl SeqOneByteStringChecker<u32, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_u32(f: Ptr<function_3<u32>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_U32_GUARD.begin() {
            *C_FUNCTION_U32.p().m() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> u32,
                u32,
                v8_object::Object,
                Ptr<FastOneByteString>,
            >(Some(Self::fast_callback_plain_u32), Int64Representation::Number);
            C_FUNCTION_U32_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_u32),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_U32.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_u32(p0: usize, p1: *const FastOneByteString) -> u32 {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn slow_callback_plain_u32(p0: *const FunctionCallbackInfo<Value>) { Self::slow_callback(Ptr::new(p0)) }
}

impl SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }> {
    #[inline]
    pub unsafe fn test_usize_bigint(f: Ptr<function_3<usize>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_USIZE_BIGINT_GUARD.begin() {
            *C_FUNCTION_USIZE_BIGINT.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString) -> usize,
                    usize,
                    v8_object::Object,
                    Ptr<FastOneByteString>,
                >(Some(Self::fast_callback_plain_usize_bigint), Int64Representation::BigInt);
            C_FUNCTION_USIZE_BIGINT_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_usize_bigint),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_USIZE_BIGINT.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_usize_bigint(p0: usize, p1: *const FastOneByteString) -> usize {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn slow_callback_usize_bigint(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }>>(
            info.this_().deref(),
            TEST_TYPE_TAG_A,
        );
        receiver_ptr.result.bitor_assign(ApiCheckerResult::SlowCalled);
        check!(info.index(0).is_string(), c"info[0]->IsString()");
        Ptr::to(&mut info.get_return_value())
            .set_local(BigInt::new_from_unsigned(info.get_isolate(), receiver_ptr.func.call()));
    }

    pub unsafe fn slow_callback_plain_usize_bigint(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback_usize_bigint(Ptr::new(p0))
    }
}

impl SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_usize_number(f: Ptr<function_3<usize>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_USIZE_NUMBER_GUARD.begin() {
            *C_FUNCTION_USIZE_NUMBER.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString) -> usize,
                    usize,
                    v8_object::Object,
                    Ptr<FastOneByteString>,
                >(Some(Self::fast_callback_plain_usize_number), Int64Representation::Number);
            C_FUNCTION_USIZE_NUMBER_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_usize_number),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_USIZE_NUMBER.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_usize_number(p0: usize, p1: *const FastOneByteString) -> usize {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn slow_callback_usize_number(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }>>(
            info.this_().deref(),
            TEST_TYPE_TAG_A,
        );
        receiver_ptr.result.bitor_assign(ApiCheckerResult::SlowCalled);
        check!(info.index(0).is_string(), c"info[0]->IsString()");
        Ptr::to(&mut info.get_return_value())
            .set_local(Number::make_f64(info.get_isolate(), receiver_ptr.func.call() as f64));
    }

    pub unsafe fn slow_callback_plain_usize_number(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback_usize_number(Ptr::new(p0))
    }
}

impl SeqOneByteStringChecker<Ptr<rt::c_void>, { Int64Representation::Number as u8 }, function_3<*mut rt::c_void>> {
    #[inline]
    pub unsafe fn test_void_ptr(f: Ptr<function_3<*mut rt::c_void>>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        if C_FUNCTION_VOID_PTR_GUARD.begin() {
            *C_FUNCTION_VOID_PTR.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void,
                    Ptr<rt::c_void>,
                    v8_object::Object,
                    Ptr<FastOneByteString>,
                >(Some(Self::fast_callback_plain_void_ptr), Int64Representation::Number);
            C_FUNCTION_VOID_PTR_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_plain_void_ptr),
            Local::new(),
            Local::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_VOID_PTR.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::new());
        object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
        object_template.set_isolate(
            isolate,
            c"api_func".p(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(Ptr::to(&mut rt::scoped(function_3::new_copy(f)).0)));
        let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
        object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, checker.p().cast(), TEST_TYPE_TAG_A);
        check!(
            Ptr::to(&mut (*env).deref().global().set(
                env.local(),
                Local::from_local(v8_str(c"receiver".p())),
                Local::from_local_object(object)
            ))
            .from_just_move(),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');".p(),
        );
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        checker.reset();
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_fast(), c"checker.DidCallFast()");
        checker.reset();
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(checker.did_call_slow(), c"checker.DidCallSlow()");
        compile_run_str(c"if (typeof slowr !== 'object') { throw new Error(`${slowr} is not object`) }".p());
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    }

    #[inline]
    pub unsafe fn fast_callback_void(
        receiver: Local<v8_object::Object>,
        string: Ptr<FastOneByteString>,
    ) -> Ptr<rt::c_void> {
        let receiver_ptr = get_internal_field::<
            SeqOneByteStringChecker<
                Ptr<rt::c_void>,
                { Int64Representation::Number as u8 },
                function_3<*mut rt::c_void>,
            >,
        >(receiver.deref(), TEST_TYPE_TAG_A);
        receiver_ptr.result.bitor_assign(ApiCheckerResult::FastCalled);
        receiver_ptr.func.call_2()
    }

    pub unsafe fn fast_callback_plain_void_ptr(p0: usize, p1: *const FastOneByteString) -> *mut rt::c_void {
        Self::fast_callback_void(rt::same_bytes(p0), Ptr::new(p1)).raw()
    }

    #[inline]
    pub unsafe fn slow_callback_void(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_ptr = get_internal_field::<
            SeqOneByteStringChecker<
                Ptr<rt::c_void>,
                { Int64Representation::Number as u8 },
                function_3<*mut rt::c_void>,
            >,
        >(info.this_().deref(), TEST_TYPE_TAG_A);
        receiver_ptr.result.bitor_assign(ApiCheckerResult::SlowCalled);
        check!(info.index(0).is_string(), c"info[0]->IsString()");
        Ptr::to(&mut info.get_return_value()).set_local(External::make(
            info.get_isolate(),
            receiver_ptr.func.call_2(),
            TEST_PTR_TAG,
        ));
    }

    pub unsafe fn slow_callback_plain_void_ptr(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_callback_void(Ptr::new(p0))
    }
}

pub static C_FUNCTION_F64: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_ISIZE_BIGINT: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_F32: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_ISIZE_NUMBER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_VOID: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_BOOL: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_USIZE_NUMBER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_VOID_PTR: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_USIZE_BIGINT: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_U32: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_I32: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_USIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_ISIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_USIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_ISIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_VOID_PTR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl rt::Destroy for SeqOneByteStringChecker<bool, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<bool, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<bool, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<f64, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<f64, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<f64, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<i32, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<i32, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<i32, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }>) {
        <SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<isize, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<isize, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<isize, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<u32, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<u32, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<u32, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }>) {
        <SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }>) {
        <SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }>>::destroy(&*this)
    }
}

impl rt::Destroy
    for SeqOneByteStringChecker<Ptr<rt::c_void>, { Int64Representation::Number as u8 }, function_3<*mut rt::c_void>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SeqOneByteStringChecker<
            Ptr<rt::c_void>,
            { Int64Representation::Number as u8 },
            function_3<*mut rt::c_void>,
        >,
    ) {
        SeqOneByteStringChecker::<Ptr<rt::c_void>, { Int64Representation::Number as u8 }, function_3<*mut rt::c_void>>::destroy(&*this)
    }
}

impl rt::Destroy for SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6>) {
        SeqOneByteStringChecker::<(), { Int64Representation::Number as u8 }, function_6>::destroy(&*this)
    }
}

pub unsafe fn test_copy_and_move_construction_and_assignment() {
    // A struct with deprecated fields will trigger a deprecation warning when
    // using the copy or move constructor (without special care), see
    // https://crbug.com/v8/13092.

    rt::object!(orig = CreateParams::construct());
    // Use move constructor.
    rt::object!(moved = CreateParams::construct_move(orig));
    // Use copy constructor.
    rt::object!(copied = CreateParams::construct_copy(moved));
    // Use move assignment.
    orig.assign_move(moved);
    // Use copy assignment.
    orig.assign(copied);
}
