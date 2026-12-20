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

use crate::include::{v8_object, v8_primitive};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionBoolBool, CFunctionBuilderWithFunctionBoolFastOneByteString,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void, CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void, CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid, CFunctionBuilderWithFunctionI32FastOneByteString,
    CFunctionBuilderWithFunctionI32I32, CFunctionBuilderWithFunctionIsize,
    CFunctionBuilderWithFunctionU32FastOneByteString, CFunctionBuilderWithFunctionU32U32,
    CFunctionBuilderWithFunctionUsize, CFunctionBuilderWithFunctionVoidBool,
    CFunctionBuilderWithFunctionVoidFastOneByteString, CFunctionBuilderWithFunctionVoidI32,
    CFunctionBuilderWithFunctionVoidIsize, CFunctionBuilderWithFunctionVoidPtrFastOneByteString,
    CFunctionBuilderWithFunctionVoidU32, CFunctionBuilderWithFunctionVoidUsize, CFunctionBuilderWithFunctionVoidValue,
    FastApiCallbackOptions, FastOneByteString, Int64Representation, c_type_info_type,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, nothing_2, nothing_6};
use crate::include::v8_object::{DONT_ENUM, NONE, READ_ONLY, SideEffectType};
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentBase};
use crate::include::v8_primitive::{BigInt, Boolean, Integer, Name, Number, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_unwinder::is_external;
use crate::include::v8_util::{
    GlobalValueMap, PersistentContainerCallbackType, PersistentValueMapBase, PersistentValueReference,
};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::WeakCallbackInfo;
use crate::lib::functional::{function_2, function_6};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::optional::OptionalTryCatch;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::flags::ApiCheckerResultFlags;
use crate::src::base::logging::{check, check_2, check_eq, check_eq_3, cmp_eq_impl_ptr_ptr, cmp_eq_impl_void, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::copies::base::logging::{cmp_eq_impl_object_null, cmp_eq_impl_object_object, cmp_eq_impl_object_smi};
use crate::src::copies::include::v8_maybe::{nothing_bool, nothing_f64, nothing_i32, nothing_isize};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::execution::isolate;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::handles::global_handles::GlobalHandles;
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
use crate::test_::cctest::copies::include::v8_maybe::nothing;
use crate::test_::cctest::copies::include::v8_util::{DefaultGlobalMapTraits, StdGlobalValueMap};
use crate::test_::cctest::copies::src::base::logging::{cmp_eq_impl_c_type_info_type, cmp_eq_impl_object_true};
use crate::test_::cctest::heap::heap_utils::invoke_atomic_major_gc;
use crate::test_::cctest::test_api::{
    AllocationChecker, ApiNumberChecker, ApiObjectChecker, BasicApiChecker, Behavior, ConvertJSValueBool,
    ConvertJSValueF32, ConvertJSValueF64, ConvertJSValueI32, ConvertJSValueIsize, ConvertJSValueU32,
    ConvertJSValueUsize, P_GETTER_COUNT_3, RecursiveReentrantJSChecker, ReturnValueChecker, SeqOneByteStringChecker,
    TEST_CONFIG_TAG, TEST_PTR_TAG, TEST_TYPE_TAG_A, ThrowInReentrantJSChecker, UnexpectedObjectChecker,
    WeakCallCounter, fast_return_value_callback, fast_return_value_callback_bool, fast_return_value_callback_f64,
    fast_return_value_callback_object, fast_return_value_callback_u32, fast_return_value_callback_void, get,
    int_key_to_void_pointer, new_object_for_int_key,
};

pub unsafe fn check_return_value_impl_array(
    v8_isolate: *mut Isolate,
    return_value: ReturnValue<Array>,
    callback: usize,
) {
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(CcTest::isolate(), v8_isolate);
    rt::check!(_cmp, v8_fatal, c"CcTest::isolate() == v8_isolate");
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(v8_isolate, return_value.get_isolate());
    rt::check!(_cmp, v8_fatal, c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate as *mut isolate::Isolate;
    let mut default_value = TaggedObject::new();
    // TODO(ishell): enumerator callback's return value is initialized with
    // undefined even though it's supposed to return v8::Array.
    TaggedObject::assign(&raw mut default_value, ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    let check_value_map = move |return_value: ReturnValue<Array>| -> bool {
        let obj = get::<Array>(return_value);
        // TODO(ishell): enumerator callback's return value is initialized with
        // undefined even though it's supposed to return v8::Array.
        is_undefined_object(obj) || is_js_object(obj)
    };
    // Default state.
    let a = get::<Array>(return_value);
    let _cmp = cmp_eq_impl_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate::Isolate::is_profiling(isolate) {
        check!(
            is_external(isolate::Isolate::current_vm_state(isolate)),
            c"v8::IsExternal(isolate->current_vm_state())"
        );
        check_2!(isolate::Isolate::external_callback_scope(isolate), c"isolate->external_callback_scope()");
        check_eq_3!(
            callback,
            ExternalCallbackScope::callback(isolate::Isolate::external_callback_scope(isolate)),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value_impl_boolean(
    v8_isolate: *mut Isolate,
    mut return_value: ReturnValue<Boolean>,
    callback: usize,
) {
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(CcTest::isolate(), v8_isolate);
    rt::check!(_cmp, v8_fatal, c"CcTest::isolate() == v8_isolate");
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(v8_isolate, return_value.get_isolate());
    rt::check!(_cmp, v8_fatal, c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate as *mut isolate::Isolate;
    let mut default_value = TaggedObject::new();
    TaggedObject::assign(&raw mut default_value, ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base);
    let check_value_map = move |return_value: ReturnValue<Boolean>| -> bool {
        let obj = get::<Boolean>(return_value);
        is_boolean(obj)
    };
    // Default state.
    let a = get::<Boolean>(return_value);
    let _cmp = cmp_eq_impl_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Boolean>::set_bool(&raw mut return_value, true);
    let _cmp = cmp_eq_impl_object_true(get::<Boolean>(return_value), ReadOnlyRoots::from_isolate(isolate).true_value());
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::ReadOnlyRoots(isolate).true_value()");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate::Isolate::is_profiling(isolate) {
        check!(
            is_external(isolate::Isolate::current_vm_state(isolate)),
            c"v8::IsExternal(isolate->current_vm_state())"
        );
        check_2!(isolate::Isolate::external_callback_scope(isolate), c"isolate->external_callback_scope()");
        check_eq_3!(
            callback,
            ExternalCallbackScope::callback(isolate::Isolate::external_callback_scope(isolate)),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value_impl_integer(
    v8_isolate: *mut Isolate,
    mut return_value: ReturnValue<Integer>,
    callback: usize,
) {
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(CcTest::isolate(), v8_isolate);
    rt::check!(_cmp, v8_fatal, c"CcTest::isolate() == v8_isolate");
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(v8_isolate, return_value.get_isolate());
    rt::check!(_cmp, v8_fatal, c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate as *mut isolate::Isolate;
    let mut default_value = TaggedObject::new();
    TaggedObject::assign(&raw mut default_value, Smi::zero().base);
    let check_value_map = move |return_value: ReturnValue<Integer>| -> bool {
        let obj = get::<Integer>(return_value);
        is_number(obj)
    };
    // Default state.
    let a = get::<Integer>(return_value);
    let _cmp = cmp_eq_impl_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Integer>::set_i32(&raw mut return_value, 42);
    let _cmp = cmp_eq_impl_object_smi(get::<Integer>(return_value), Smi::from_int(42));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(42)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Integer>::set_i32(&raw mut return_value, -153);
    let _cmp = cmp_eq_impl_object_smi(get::<Integer>(return_value), Smi::from_int(-153));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(-153)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate::Isolate::is_profiling(isolate) {
        check!(
            is_external(isolate::Isolate::current_vm_state(isolate)),
            c"v8::IsExternal(isolate->current_vm_state())"
        );
        check_2!(isolate::Isolate::external_callback_scope(isolate), c"isolate->external_callback_scope()");
        check_eq_3!(
            callback,
            ExternalCallbackScope::callback(isolate::Isolate::external_callback_scope(isolate)),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn check_return_value_impl_value(
    v8_isolate: *mut Isolate,
    mut return_value: ReturnValue<Value>,
    callback: usize,
) {
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(CcTest::isolate(), v8_isolate);
    rt::check!(_cmp, v8_fatal, c"CcTest::isolate() == v8_isolate");
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(v8_isolate, return_value.get_isolate());
    rt::check!(_cmp, v8_fatal, c"v8_isolate == return_value.GetIsolate()");
    let isolate = v8_isolate as *mut isolate::Isolate;
    let mut default_value = TaggedObject::new();
    TaggedObject::assign(&raw mut default_value, ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    let check_value_map = move |return_value: ReturnValue<Value>| -> bool {
        let obj = get::<Value>(return_value);
        // TODO(ishell): just `return IsJSAny(obj);` when available.
        // Similar to v8::Data::is_value().
        if is_smi_object(obj) {
            return true;
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
        if is_symbol_heap_object(heap_object) {
            return !Symbol::is_any_private(
                cast::<TaggedHeapObject, Tagged<Symbol>, Symbol, HeapObject>(heap_object).arrow(),
            );
        }
        is_primitive_heap_object(heap_object) || is_js_receiver_heap_object(heap_object)
    };
    // Default state.
    let a = get::<Value>(return_value);
    let _cmp = cmp_eq_impl_object_object(default_value, a);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Value>::set_bool(&raw mut return_value, true);
    let _cmp = cmp_eq_impl_object_true(get::<Value>(return_value), ReadOnlyRoots::from_isolate(isolate).true_value());
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::ReadOnlyRoots(isolate).true_value()");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Value>::set_i32(&raw mut return_value, 42);
    let _cmp = cmp_eq_impl_object_smi(get::<Value>(return_value), Smi::from_int(42));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(42)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Value>::set_i32(&raw mut return_value, -153);
    let _cmp = cmp_eq_impl_object_smi(get::<Value>(return_value), Smi::from_int(-153));
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::Smi::FromInt(-153)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    ReturnValue::<Value>::set_null(&raw mut return_value);
    let _cmp = cmp_eq_impl_object_null(get::<Value>(return_value), ReadOnlyRoots::from_isolate(isolate).null_value());
    rt::check!(_cmp, v8_fatal, c"Get(return_value) == i::ReadOnlyRoots(isolate).null_value()");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // Reset to default state.
    ReturnValue::<Value>::set_local::<v8_object::Object>(&raw mut return_value, Local::<v8_object::Object>::new());
    let a_2 = get::<Value>(return_value);
    let _cmp = cmp_eq_impl_object_object(default_value, a_2);
    rt::check!(_cmp, v8_fatal, c"default_value == Get(return_value)");
    check!(check_value_map(return_value), c"CheckValueMap(return_value)");
    // If CPU profiler is active check that when API callback is invoked
    // VMState is set to EXTERNAL.
    if isolate::Isolate::is_profiling(isolate) {
        check!(
            is_external(isolate::Isolate::current_vm_state(isolate)),
            c"v8::IsExternal(isolate->current_vm_state())"
        );
        check_2!(isolate::Isolate::external_callback_scope(isolate), c"isolate->external_callback_scope()");
        check_eq_3!(
            callback,
            ExternalCallbackScope::callback(isolate::Isolate::external_callback_scope(isolate)),
            c"callback == isolate->external_callback_scope()->callback()"
        );
    }
}

pub unsafe fn get_data(data: Local<Data>) -> *mut i32 {
    External::value(External::cast(Local::<Data>::deref(&raw const data)), TEST_CONFIG_TAG) as *mut i32
}

pub unsafe fn test_function_template_initializer(
    handler: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    handler_2: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    // Test constructor calls.
    {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let fun_templ = FunctionTemplate::make(
            isolate,
            handler,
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
        let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun_templ),
            LocalContext::local(env),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
                Local::<Value>::from_local_function(fun)
            )),
            c"env->Global()->Set(env.local(), v8_str(\"obj\"), fun).FromJust()"
        );
        let script = v8_compile_str(c"obj()".as_ptr());
        for _ in 0..30i32 {
            check_eq!(102, v8_run_int32value(script), c"102 == v8_run_int32value(script)");
        }
    }
    // Use set_call_handler to initialize a function template, should work like
    // the previous one.
    {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let fun_templ = FunctionTemplate::make(
            isolate,
            None,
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
        FunctionTemplate::set_call_handler(
            Local::<FunctionTemplate>::arrow(&raw const fun_templ),
            handler_2,
            Local::<Data>::new(),
            SideEffectType::HasSideEffect,
            &span::<CFunction, *const CFunction>::new(),
        );
        let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun_templ),
            LocalContext::local(env),
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
                Local::<Value>::from_local_function(fun)
            )),
            c"env->Global()->Set(env.local(), v8_str(\"obj\"), fun).FromJust()"
        );
        let script = v8_compile_str(c"obj()".as_ptr());
        for _ in 0..30i32 {
            check_eq!(102, v8_run_int32value(script), c"102 == v8_run_int32value(script)");
        }
    }
}

pub unsafe fn test_function_template_accessor(
    constructor: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    accessor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
) {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun_templ = FunctionTemplate::make(
        isolate,
        constructor,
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
    Template::set(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::from_local_symbol(v8_primitive::Symbol::get_to_string_tag(isolate)),
        Local::<Data>::from_local(v8_str(c"funky".as_ptr())),
        READ_ONLY | DONT_ENUM,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const fun_templ,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"m".as_ptr())),
        accessor,
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_function(fun)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"obj\"), fun).FromJust()"
    );
    let result = compile_run_str(c"(new obj()).toString()".as_ptr());
    check!(
        Maybe::<bool>::from_just_move(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"[object funky]".as_ptr())) as *const Value,
            LocalContext::local(env),
            result
        )),
        c"v8_str(\"[object funky]\")->Equals(env.local(), result).FromJust()"
    );
    compile_run_str(c"var obj_instance = new obj();".as_ptr());
    let mut script = v8_compile_str(c"obj_instance.x".as_ptr());
    for _ in 0..30i32 {
        check_eq!(1, v8_run_int32value(script), c"1 == v8_run_int32value(script)");
    }
    script = v8_compile_str(c"obj_instance.m".as_ptr());
    for _ in 0..30i32 {
        check_eq!(239, v8_run_int32value(script), c"239 == v8_run_int32value(script)");
    }
}

pub unsafe fn test_simple_callback(callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>) {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    let mut script = v8_compile_str(c"callback_object.callback(17)".as_ptr());
    for _ in 0..30i32 {
        check_eq!(51424, v8_run_int32value(script), c"51424 == v8_run_int32value(script)");
    }
    script = v8_compile_str(c"callback_object.callback(17, 24)".as_ptr());
    for _ in 0..30i32 {
        check_eq!(51425, v8_run_int32value(script), c"51425 == v8_run_int32value(script)");
    }
}

pub unsafe fn test_fast_return_values_bool() -> Local<Value> {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_bool);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    EscapableHandleScope::escape::<Value>(scope, compile_run_str(c"callback_object.callback()".as_ptr()))
}

pub unsafe fn test_fast_return_values_f64() -> Local<Value> {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_f64);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    EscapableHandleScope::escape::<Value>(scope, compile_run_str(c"callback_object.callback()".as_ptr()))
}

pub unsafe fn test_fast_return_values_i32() -> Local<Value> {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    EscapableHandleScope::escape::<Value>(scope, compile_run_str(c"callback_object.callback()".as_ptr()))
}

pub unsafe fn test_fast_return_values_u32() -> Local<Value> {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_u32);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    EscapableHandleScope::escape::<Value>(scope, compile_run_str(c"callback_object.callback()".as_ptr()))
}

pub unsafe fn test_fast_return_values_object() -> Local<Value> {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_object);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    EscapableHandleScope::escape::<Value>(scope, compile_run_str(c"callback_object.callback()".as_ptr()))
}

pub unsafe fn test_fast_return_values_void() -> Local<Value> {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::object!(scope = EscapableHandleScope::construct(isolate));
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = Some(fast_return_value_callback_void);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"callback".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            callback,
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
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"callback_object".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env.local(), v8_str(\"callback_object\"), object) .FromJust()"
    );
    EscapableHandleScope::escape::<Value>(scope, compile_run_str(c"callback_object.callback()".as_ptr()))
}

pub unsafe fn pass_unique(ret: *mut Global<String>, unique: *mut Global<String>) {
    Global::<String>::pass(ret, unique);
}

pub unsafe fn return_unique(ret: *mut Global<String>, isolate: *mut Isolate, global: *const Persistent<String>) {
    rt::scoped!(
        Global<String>,
        unique = Global::<String>::with_isolate_persistent_base(isolate, global as *const PersistentBase<String>)
    );
    Global::<String>::pass(ret, &raw mut unique);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhantomStdMapTraits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackDataType {
    pub map: *mut GlobalValueMap<PhantomStdMapTraits>,
    pub key: i32,
}

impl PhantomStdMapTraits {
    pub const CALLBACK_TYPE: PersistentContainerCallbackType = PersistentContainerCallbackType::WeakWithInternalFields;

    #[inline]
    pub unsafe fn weak_callback_parameter(
        map: *mut GlobalValueMap<Self>,
        key: *const i32,
        value: Local<v8_object::Object>,
    ) -> *mut WeakCallbackDataType {
        let data = rt::operator_new(size_of::<WeakCallbackDataType>()) as *mut WeakCallbackDataType;
        (*data).map = map;
        (*data).key = *key;
        data
    }

    #[inline]
    pub unsafe fn map_from_weak_callback_info(
        data: *const WeakCallbackInfo<WeakCallbackDataType>,
    ) -> *mut GlobalValueMap<Self> {
        (*<WeakCallbackInfo<WeakCallbackDataType>>::get_parameter(data)).map
    }

    #[inline]
    pub unsafe fn key_from_weak_callback_info(data: *const WeakCallbackInfo<WeakCallbackDataType>) -> i32 {
        (*<WeakCallbackInfo<WeakCallbackDataType>>::get_parameter(data)).key
    }

    #[inline]
    pub unsafe fn dispose_callback_data(data: *mut WeakCallbackDataType) {
        if !data.is_null() {
            rt::operator_delete(data as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<v8_object::Object>, key: i32) {
        let _cmp = cmp_eq_impl_void(
            int_key_to_void_pointer(key),
            v8_object::Object::get_aligned_pointer_from_internal_field_object(
                value as *const PersistentBase<v8_object::Object>,
                0,
                TEST_TYPE_TAG_A,
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"IntKeyToVoidPointer(key) == v8::Object::GetAlignedPointerFromInternalField(value, 0, kTestTypeTagA)"
        );
    }

    #[inline]
    pub unsafe fn dispose_weak(info: *const WeakCallbackInfo<WeakCallbackDataType>) {
        let key = Self::key_from_weak_callback_info(info);
        let _cmp = cmp_eq_impl_void(
            int_key_to_void_pointer(key),
            <WeakCallbackInfo<WeakCallbackDataType>>::get_internal_field(info, 0),
        );
        rt::check!(_cmp, v8_fatal, c"IntKeyToVoidPointer(key) == info.GetInternalField(0)");
        Self::dispose_callback_data(<WeakCallbackInfo<WeakCallbackDataType>>::get_parameter(info));
    }
}

pub unsafe fn test_global_value_map_global_value_map() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::scoped!(Global<ObjectTemplate>, templ = Global::<ObjectTemplate>::new());
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let t = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const t), 1);
        PersistentBase::<ObjectTemplate>::reset_with_isolate(&raw mut templ.base, isolate, &raw const t);
    }
    rt::object!(map = GlobalValueMap::<PhantomStdMapTraits>::construct(isolate));
    let global_handles = isolate::Isolate::global_handles(isolate as *const isolate::Isolate);
    let initial_handle_count = GlobalHandles::handles_count(global_handles);
    check_eq!(
        0,
        PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
        ) as i32,
        c"0 == static_cast<int>(map.Size())"
    );
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut obj = PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::get(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>,
            7,
        );
        check!(obj.base.base.is_empty(), c"obj.IsEmpty()");
        let expected = v8_object::Object::make(isolate);
        {
            let t: i32 = 7;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<PhantomStdMapTraits>::set(t_2.p(), map, &raw const t, expected);
            t_2.live();
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        obj = PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::get(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>,
            7,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<v8_object::Object>::arrow(&raw const expected) as *const Value,
                LocalContext::local(env),
                Local::<Value>::from_local_object(obj)
            )),
            c"expected->Equals(env.local(), obj).FromJust()"
        );
        let mut ref_ = PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::get_reference(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>,
            7,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<v8_object::Object>::arrow(&raw const expected) as *const Value,
                LocalContext::local(env),
                Local::<Value>::from_local_object(ref_.new_local(isolate))
            )),
            c"expected->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
        let mut removed = rt::room!(Global<v8_object::Object>);
        PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::remove::<
            { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
            WeakCallbackDataType,
            WeakCallbackDataType,
        >(&raw mut removed, map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>, 7);
        let _removed = rt::guard(&raw mut removed);
        check_eq!(
            0,
            PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
            ) as i32,
            c"0 == static_cast<int>(map.Size())"
        );
        check!(
            Local::<v8_object::Object>::eq_persistent_base(&raw const expected, &raw const removed.base),
            c"expected == removed"
        );
        {
            rt::temp!(t, Global<v8_object::Object>);
            PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::remove::<
                { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
                WeakCallbackDataType,
                WeakCallbackDataType,
            >(t.p(), map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>, 7);
            Global::<v8_object::Object>::assign(&raw mut removed, t.live());
        }
        check!(removed.base.base.is_empty(), c"removed.IsEmpty()");
        {
            let t: i32 = 8;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<PhantomStdMapTraits>::set(t_2.p(), map, &raw const t, expected);
            t_2.live();
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        {
            let t: i32 = 8;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<PhantomStdMapTraits>::set(t_2.p(), map, &raw const t, expected);
            t_2.live();
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        let mut ref_ = PersistentValueReference::<PhantomStdMapTraits>::new();
        let expected2 = new_object_for_int_key(isolate, &raw const templ, 8);
        {
            let t: i32 = 8;
            rt::temp!(t_2, Global<v8_object::Object>);
            rt::temp!(t_3, Global<v8_object::Object>);
            GlobalValueMap::<PhantomStdMapTraits>::set_global(
                t_3.p(),
                map,
                &raw const t,
                {
                    *t_2.p() = Global::<v8_object::Object>::with_isolate(isolate, expected2);
                    t_2.live()
                },
                &raw mut ref_,
            );
            Global::<v8_object::Object>::assign(&raw mut removed, t_3.live());
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        check!(
            Local::<v8_object::Object>::eq_persistent_base(&raw const expected, &raw const removed.base),
            c"expected == removed"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<v8_object::Object>::arrow(&raw const expected2) as *const Value,
                LocalContext::local(env),
                Local::<Value>::from_local_object(ref_.new_local(isolate))
            )),
            c"expected2->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
    }
    check_eq_3!(
        initial_handle_count.wrapping_add(1),
        GlobalHandles::handles_count(global_handles),
        c"initial_handle_count + 1 == global_handles->handles_count()"
    );
    if PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::is_weak::<
        { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
    >(map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>)
    {
        // We need to invoke GC without stack, otherwise the weak reference may not
        // be cleared because of conservative stack scanning.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
        invoke_atomic_major_gc(CcTest::heap());
    } else {
        PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::clear::<
            { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
            WeakCallbackDataType,
            WeakCallbackDataType,
        >(map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>);
    }
    check_eq!(
        0,
        PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
        ) as i32,
        c"0 == static_cast<int>(map.Size())"
    );
    check_eq_3!(
        initial_handle_count,
        GlobalHandles::handles_count(global_handles),
        c"initial_handle_count == global_handles->handles_count()"
    );
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = new_object_for_int_key(isolate, &raw const templ, 9);
        {
            let t: i32 = 9;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<PhantomStdMapTraits>::set(t_2.p(), map, &raw const t, value);
            t_2.live();
        }
        PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::clear::<
            { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
            WeakCallbackDataType,
            WeakCallbackDataType,
        >(map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>);
    }
    check_eq!(
        0,
        PersistentValueMapBase::<i32, v8_object::Object, PhantomStdMapTraits>::size(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, PhantomStdMapTraits>
        ) as i32,
        c"0 == static_cast<int>(map.Size())"
    );
    check_eq_3!(
        initial_handle_count,
        GlobalHandles::handles_count(global_handles),
        c"initial_handle_count == global_handles->handles_count()"
    );
}

pub unsafe fn test_global_value_map_std_global_value_map() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    rt::scoped!(Global<ObjectTemplate>, templ = Global::<ObjectTemplate>::new());
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let t = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const t), 1);
        PersistentBase::<ObjectTemplate>::reset_with_isolate(&raw mut templ.base, isolate, &raw const t);
    }
    rt::object!(map = StdGlobalValueMap::construct(isolate));
    let global_handles = isolate::Isolate::global_handles(isolate as *const isolate::Isolate);
    let initial_handle_count = GlobalHandles::handles_count(global_handles);
    check_eq!(
        0,
        PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
        ) as i32,
        c"0 == static_cast<int>(map.Size())"
    );
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut obj = PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::get(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>,
            7,
        );
        check!(obj.base.base.is_empty(), c"obj.IsEmpty()");
        let expected = v8_object::Object::make(isolate);
        {
            let t: i32 = 7;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<DefaultGlobalMapTraits>::set(
                t_2.p(),
                map as *mut GlobalValueMap<DefaultGlobalMapTraits>,
                &raw const t,
                expected,
            );
            t_2.live();
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        obj = PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::get(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>,
            7,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<v8_object::Object>::arrow(&raw const expected) as *const Value,
                LocalContext::local(env),
                Local::<Value>::from_local_object(obj)
            )),
            c"expected->Equals(env.local(), obj).FromJust()"
        );
        let mut ref_ = PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::get_reference(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>,
            7,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<v8_object::Object>::arrow(&raw const expected) as *const Value,
                LocalContext::local(env),
                Local::<Value>::from_local_object(ref_.new_local(isolate))
            )),
            c"expected->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
        let mut removed = rt::room!(Global<v8_object::Object>);
        PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::remove::<
            { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
            rt::c_void,
            (),
        >(
            &raw mut removed, map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>, 7
        );
        let _removed = rt::guard(&raw mut removed);
        check_eq!(
            0,
            PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
            ) as i32,
            c"0 == static_cast<int>(map.Size())"
        );
        check!(
            Local::<v8_object::Object>::eq_persistent_base(&raw const expected, &raw const removed.base),
            c"expected == removed"
        );
        {
            rt::temp!(t, Global<v8_object::Object>);
            PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::remove::<
                { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
                rt::c_void,
                (),
            >(t.p(), map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>, 7);
            Global::<v8_object::Object>::assign(&raw mut removed, t.live());
        }
        check!(removed.base.base.is_empty(), c"removed.IsEmpty()");
        {
            let t: i32 = 8;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<DefaultGlobalMapTraits>::set(
                t_2.p(),
                map as *mut GlobalValueMap<DefaultGlobalMapTraits>,
                &raw const t,
                expected,
            );
            t_2.live();
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        {
            let t: i32 = 8;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<DefaultGlobalMapTraits>::set(
                t_2.p(),
                map as *mut GlobalValueMap<DefaultGlobalMapTraits>,
                &raw const t,
                expected,
            );
            t_2.live();
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        let mut ref_ = PersistentValueReference::<DefaultGlobalMapTraits>::new();
        let expected2 = new_object_for_int_key(isolate, &raw const templ, 8);
        {
            let t: i32 = 8;
            rt::temp!(t_2, Global<v8_object::Object>);
            rt::temp!(t_3, Global<v8_object::Object>);
            GlobalValueMap::<DefaultGlobalMapTraits>::set_global(
                t_3.p(),
                map as *mut GlobalValueMap<DefaultGlobalMapTraits>,
                &raw const t,
                {
                    *t_2.p() = Global::<v8_object::Object>::with_isolate(isolate, expected2);
                    t_2.live()
                },
                &raw mut ref_,
            );
            Global::<v8_object::Object>::assign(&raw mut removed, t_3.live());
        }
        check_eq!(
            1,
            PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
                map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
            ) as i32,
            c"1 == static_cast<int>(map.Size())"
        );
        check!(
            Local::<v8_object::Object>::eq_persistent_base(&raw const expected, &raw const removed.base),
            c"expected == removed"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Value::equals(
                Local::<v8_object::Object>::arrow(&raw const expected2) as *const Value,
                LocalContext::local(env),
                Local::<Value>::from_local_object(ref_.new_local(isolate))
            )),
            c"expected2->Equals(env.local(), ref.NewLocal(isolate)).FromJust()"
        );
    }
    check_eq_3!(
        initial_handle_count.wrapping_add(1),
        GlobalHandles::handles_count(global_handles),
        c"initial_handle_count + 1 == global_handles->handles_count()"
    );
    if PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::is_weak::<
        { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
    >(map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>)
    {
        // We need to invoke GC without stack, otherwise the weak reference may not
        // be cleared because of conservative stack scanning.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
        invoke_atomic_major_gc(CcTest::heap());
    } else {
        PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::clear::<
            { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
            rt::c_void,
            (),
        >(map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>);
    }
    check_eq!(
        0,
        PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
        ) as i32,
        c"0 == static_cast<int>(map.Size())"
    );
    check_eq_3!(
        initial_handle_count,
        GlobalHandles::handles_count(global_handles),
        c"initial_handle_count == global_handles->handles_count()"
    );
    {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = new_object_for_int_key(isolate, &raw const templ, 9);
        {
            let t: i32 = 9;
            rt::temp!(t_2, Global<v8_object::Object>);
            GlobalValueMap::<DefaultGlobalMapTraits>::set(
                t_2.p(),
                map as *mut GlobalValueMap<DefaultGlobalMapTraits>,
                &raw const t,
                value,
            );
            t_2.live();
        }
        PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::clear::<
            { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
            rt::c_void,
            (),
        >(map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>);
    }
    check_eq!(
        0,
        PersistentValueMapBase::<i32, v8_object::Object, DefaultGlobalMapTraits>::size(
            map as *mut PersistentValueMapBase<i32, v8_object::Object, DefaultGlobalMapTraits>
        ) as i32,
        c"0 == static_cast<int>(map.Size())"
    );
    check_eq_3!(
        initial_handle_count,
        GlobalHandles::handles_count(global_handles),
        c"initial_handle_count == global_handles->handles_count()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallCounterAndPersistent {
    pub counter: *mut WeakCallCounter,
    pub handle: Persistent<Value>,
}

impl WeakCallCounterAndPersistent {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Persistent::<Value>::destroy(&raw mut (*this).handle); }

    #[inline]
    pub unsafe fn new(counter: *mut WeakCallCounter) -> Self { Self { counter, handle: Persistent::<Value>::new() } }
}

pub unsafe fn weak_pointer_callback(data: *const WeakCallbackInfo<WeakCallCounterAndPersistent>) {
    check_eq!(
        1234,
        WeakCallCounter::id((*<WeakCallbackInfo<WeakCallCounterAndPersistent>>::get_parameter(data)).counter),
        c"1234 == data.GetParameter()->counter->id()"
    );
    WeakCallCounter::increment((*<WeakCallbackInfo<WeakCallCounterAndPersistent>>::get_parameter(data)).counter);
    PersistentBase::<Value>::reset(
        &raw mut (*<WeakCallbackInfo<WeakCallCounterAndPersistent>>::get_parameter(data)).handle.base,
    );
}

pub unsafe fn load_ic_fast_api_direct_call_gc_move_stub(
    accessor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
) {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
        Local::<Name>::from_local(v8_str(c"p1".as_ptr())),
        accessor,
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    check!(Maybe::<bool>::from_just_move(&mut v8_object::Object::set(Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"o1".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(context)))))), c"context->Global() ->Set(context.local(), v8_str(\"o1\"), obj->NewInstance(context.local()).ToLocalChecked()) .FromJust()");
    *P_GETTER_COUNT_3.p() = 0;
    let result = compile_run_str(c"function f() {  for (var i = 0; i < 30; i++) o1.p1;  return o1.p1}f();".as_ptr());
    check!(
        Maybe::<bool>::from_just_move(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"Direct Getter Result".as_ptr())) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_str(\"Direct Getter Result\") ->Equals(context.local(), result) .FromJust()"
    );
    check_eq!(31, *P_GETTER_COUNT_3.p(), c"31 == p_getter_count_3");
}

impl BasicApiChecker<bool, ApiNumberChecker<bool>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: bool, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: bool) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<bool>::slow_callback::<ConvertJSValueBool>(info);
    }
}

impl BasicApiChecker<bool, ReturnValueChecker<bool>, bool> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: bool, p2: *mut FastApiCallbackOptions) -> bool {
        Self::fast_callback_2(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: bool) -> bool {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ReturnValueChecker::<bool>::slow_callback(info);
    }
}

impl BasicApiChecker<f64, ApiNumberChecker<f64>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f64) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<f64>::slow_callback::<ConvertJSValueF64>(info);
    }
}

impl BasicApiChecker<f64, ReturnValueChecker<f64>, f64> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f64) -> f64 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ReturnValueChecker::<f64>::slow_callback(info);
    }
}

impl BasicApiChecker<f32, ApiNumberChecker<f32>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<f32>::slow_callback::<ConvertJSValueF32>(info);
    }
}

impl BasicApiChecker<f32, ReturnValueChecker<f32>, f32> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) -> f32 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: f32) -> f32 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ReturnValueChecker::<f32>::slow_callback(info);
    }
}

impl BasicApiChecker<i32, RecursiveReentrantJSChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        RecursiveReentrantJSChecker::slow_callback(info);
    }
}

impl BasicApiChecker<i32, AllocationChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        AllocationChecker::slow_callback(info);
    }
}

impl BasicApiChecker<i32, ApiNumberChecker<i32>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<i32>::slow_callback::<ConvertJSValueI32>(info);
    }
}

impl BasicApiChecker<i32, ReturnValueChecker<i32>, i32> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) -> i32 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) -> i32 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ReturnValueChecker::<i32>::slow_callback(info);
    }
}

impl BasicApiChecker<i32, ThrowInReentrantJSChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: i32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ThrowInReentrantJSChecker::slow_callback(info);
    }
}

impl BasicApiChecker<isize, ApiNumberChecker<isize>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: isize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: isize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<isize>::slow_callback::<ConvertJSValueIsize>(info);
    }
}

impl BasicApiChecker<u32, ApiNumberChecker<u32>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: u32) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<u32>::slow_callback::<ConvertJSValueU32>(info);
    }
}

impl BasicApiChecker<u32, ReturnValueChecker<u32>, u32> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) -> u32 {
        Self::fast_callback_2(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: u32) -> u32 {
        Self::fast_callback_no_options_2(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ReturnValueChecker::<u32>::slow_callback(info);
    }
}

impl BasicApiChecker<usize, ApiNumberChecker<usize>, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: usize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiNumberChecker::<usize>::slow_callback::<ConvertJSValueUsize>(info);
    }
}

impl BasicApiChecker<Local<Value>, ApiObjectChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: usize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        ApiObjectChecker::slow_callback(info);
    }
}

impl BasicApiChecker<Local<Value>, UnexpectedObjectChecker, ()> {
    pub unsafe fn fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn fast_callback_no_options_plain(p0: usize, p1: usize) {
        Self::fast_callback_no_options(rt::same_bytes(p0), rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        UnexpectedObjectChecker::slow_callback(info);
    }
}

impl ApiNumberChecker<bool> {
    #[inline]
    pub unsafe fn new(value: bool, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::new(),
            fast_value: false,
            slow_value: nothing_bool(),
            raise_exception,
            args_count,
        }
    }

    pub unsafe fn fast_callback_plain(p0: usize, p1: bool, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }
}

impl ApiNumberChecker<f64> {
    #[inline]
    pub unsafe fn new(value: f64, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::new(),
            fast_value: 0.0,
            slow_value: nothing_f64(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<f32> {
    #[inline]
    pub unsafe fn new(value: f32, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::new(),
            fast_value: 0.0,
            slow_value: nothing(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<i32> {
    #[inline]
    pub unsafe fn new(value: i32, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::new(),
            fast_value: 0,
            slow_value: nothing_i32(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<isize> {
    #[inline]
    pub unsafe fn new(value: isize, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::new(),
            fast_value: 0,
            slow_value: nothing_isize(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<u32> {
    #[inline]
    pub unsafe fn new(value: u32, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::new(),
            fast_value: 0,
            slow_value: nothing_2(),
            raise_exception,
            args_count,
        }
    }
}

impl ApiNumberChecker<usize> {
    #[inline]
    pub unsafe fn new(value: usize, raise_exception: Behavior, args_count: i32) -> Self {
        Self {
            base: BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::new(),
            fast_value: 0,
            slow_value: nothing_6(),
            raise_exception,
            args_count,
        }
    }
}

pub unsafe fn setup_test_bool_api_number_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<bool, ApiNumberChecker<bool>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, bool, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid,
        >(
            Some(BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, bool), CFunctionBuilderWithFunctionVoidBool>(
                Some(BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<bool, ApiNumberChecker<bool>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_bool_return_value_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<bool, ReturnValueChecker<bool>, bool>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool,
            CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool,
        >(
            Some(BasicApiChecker::<bool, ReturnValueChecker<bool>, bool>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, bool) -> bool, CFunctionBuilderWithFunctionBoolBool>(
                Some(BasicApiChecker::<bool, ReturnValueChecker<bool>, bool>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<bool, ReturnValueChecker<bool>, bool>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_f64_api_number_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<f64, ApiNumberChecker<f64>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER.p() =
            CFunction::make_2::<unsafe fn(usize, f64, *mut FastApiCallbackOptions), (), f64, false>(
                Some(BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER.p() = CFunction::make_3::<unsafe fn(usize, f64), (), f64, false>(
            Some(BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f64, ApiNumberChecker<f64>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_f64_return_value_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<f64, ReturnValueChecker<f64>, f64>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER.p() =
            CFunction::make_2::<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64, f64, f64, true>(
                Some(BasicApiChecker::<f64, ReturnValueChecker<f64>, f64>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER.p() =
            CFunction::make_3::<unsafe fn(usize, f64) -> f64, f64, f64, true>(
                Some(BasicApiChecker::<f64, ReturnValueChecker<f64>, f64>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f64, ReturnValueChecker<f64>, f64>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_f32_api_number_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<f32, ApiNumberChecker<f32>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER.p() =
            CFunction::make_2::<unsafe fn(usize, f32, *mut FastApiCallbackOptions), (), f32, false>(
                Some(BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER.p() = CFunction::make_3::<unsafe fn(usize, f32), (), f32, false>(
            Some(BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f32, ApiNumberChecker<f32>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_f32_return_value_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<f32, ReturnValueChecker<f32>, f32>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER.p() =
            CFunction::make_2::<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32, f32, f32, true>(
                Some(BasicApiChecker::<f32, ReturnValueChecker<f32>, f32>::fast_callback_plain),
                Int64Representation::Number,
            );
        C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER.p() =
            CFunction::make_3::<unsafe fn(usize, f32) -> f32, f32, f32, true>(
                Some(BasicApiChecker::<f32, ReturnValueChecker<f32>, f32>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<f32, ReturnValueChecker<f32>, f32>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_recursive_reentrant_js_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<i32, RecursiveReentrantJSChecker, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, i32, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void,
        >(
            Some(BasicApiChecker::<i32, RecursiveReentrantJSChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, i32), CFunctionBuilderWithFunctionVoidI32>(
                Some(BasicApiChecker::<i32, RecursiveReentrantJSChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, RecursiveReentrantJSChecker, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_allocation_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<i32, AllocationChecker, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_ALLOCATION_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_ALLOCATION_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, i32, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void,
        >(
            Some(BasicApiChecker::<i32, AllocationChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_ALLOCATION_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, i32), CFunctionBuilderWithFunctionVoidI32>(
                Some(BasicApiChecker::<i32, AllocationChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction =
        if has_options { C_FUNC_OPTIONS_ALLOCATION_CHECKER.p() } else { C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER.p() };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, AllocationChecker, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_i32_api_number_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<i32, ApiNumberChecker<i32>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, i32, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void,
        >(
            Some(BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, i32), CFunctionBuilderWithFunctionVoidI32>(
                Some(BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, ApiNumberChecker<i32>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_i32_return_value_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<i32, ReturnValueChecker<i32>, i32>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32,
            CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32,
        >(
            Some(BasicApiChecker::<i32, ReturnValueChecker<i32>, i32>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, i32) -> i32, CFunctionBuilderWithFunctionI32I32>(
                Some(BasicApiChecker::<i32, ReturnValueChecker<i32>, i32>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, ReturnValueChecker<i32>, i32>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_throw_in_reentrant_js_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<i32, ThrowInReentrantJSChecker, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, i32, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void,
        >(
            Some(BasicApiChecker::<i32, ThrowInReentrantJSChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, i32), CFunctionBuilderWithFunctionVoidI32>(
                Some(BasicApiChecker::<i32, ThrowInReentrantJSChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<i32, ThrowInReentrantJSChecker, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_isize(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<isize, ApiNumberChecker<isize>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_ISIZE_GUARD.begin() {
        *C_FUNC_OPTIONS_ISIZE.p() = CFunction::make::<
            unsafe fn(usize, isize, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize,
        >(
            Some(BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_ISIZE_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_ISIZE_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_ISIZE.p() = CFunction::make::<unsafe fn(usize, isize), CFunctionBuilderWithFunctionVoidIsize>(
            Some(BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_ISIZE_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options { C_FUNC_OPTIONS_ISIZE.p() } else { C_FUNC_NO_OPTIONS_ISIZE.p() };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<isize, ApiNumberChecker<isize>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_u32_api_number_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<u32, ApiNumberChecker<u32>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, u32, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void,
        >(
            Some(BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, u32), CFunctionBuilderWithFunctionVoidU32>(
                Some(BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<u32, ApiNumberChecker<u32>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_u32_return_value_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<u32, ReturnValueChecker<u32>, u32>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32,
            CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32,
        >(
            Some(BasicApiChecker::<u32, ReturnValueChecker<u32>, u32>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, u32) -> u32, CFunctionBuilderWithFunctionU32U32>(
                Some(BasicApiChecker::<u32, ReturnValueChecker<u32>, u32>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<u32, ReturnValueChecker<u32>, u32>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_usize(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<usize, ApiNumberChecker<usize>, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_USIZE_GUARD.begin() {
        *C_FUNC_OPTIONS_USIZE.p() = CFunction::make::<
            unsafe fn(usize, usize, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize,
        >(
            Some(BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_USIZE_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_USIZE_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_USIZE.p() = CFunction::make::<unsafe fn(usize, usize), CFunctionBuilderWithFunctionVoidUsize>(
            Some(BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::fast_callback_no_options_plain),
            Int64Representation::Number,
        );
        C_FUNC_NO_OPTIONS_USIZE_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options { C_FUNC_OPTIONS_USIZE.p() } else { C_FUNC_NO_OPTIONS_USIZE.p() };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<usize, ApiNumberChecker<usize>, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_api_object_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<Local<Value>, ApiObjectChecker, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_API_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_API_OBJECT_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, usize, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid,
        >(
            Some(BasicApiChecker::<Local<Value>, ApiObjectChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_API_OBJECT_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, usize), CFunctionBuilderWithFunctionVoidValue>(
                Some(BasicApiChecker::<Local<Value>, ApiObjectChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction =
        if has_options { C_FUNC_OPTIONS_API_OBJECT_CHECKER.p() } else { C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER.p() };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<Local<Value>, ApiObjectChecker, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub unsafe fn setup_test_unexpected_object_checker(
    initial_value: Local<Value>,
    env: *mut LocalContext,
    checker: *mut BasicApiChecker<Local<Value>, UnexpectedObjectChecker, ()>,
    source_code: *const i8,
    has_options: bool,
    accept_any_receiver: bool,
    setup_try_catch: bool,
) -> bool {
    let mut isolate = CcTest::isolate();
    rt::scoped!(OptionalTryCatch, try_catch = OptionalTryCatch::new());
    if setup_try_catch {
        OptionalTryCatch::emplace_3::<Isolate>(&raw mut try_catch, &raw mut isolate);
    }
    if C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p() = CFunction::make::<
            unsafe fn(usize, usize, *mut FastApiCallbackOptions),
            CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid,
        >(
            Some(BasicApiChecker::<Local<Value>, UnexpectedObjectChecker, ()>::fast_callback_plain),
            Int64Representation::Number,
        );
        C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.end();
    }
    if C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.begin() {
        *C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p() =
            CFunction::make::<unsafe fn(usize, usize), CFunctionBuilderWithFunctionVoidValue>(
                Some(BasicApiChecker::<Local<Value>, UnexpectedObjectChecker, ()>::fast_callback_no_options_plain),
                Int64Representation::Number,
            );
        C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD.end();
    }
    let c_func_ptr: *mut CFunction = if has_options {
        C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p()
    } else {
        C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER.p()
    };
    let _cmp = cmp_eq_impl_c_type_info_type((*(*c_func_ptr).argument_info(0)).get_type(), c_type_info_type::V8_VALUE);
    rt::check!(_cmp, v8_fatal, c"c_func_ptr->ArgumentInfo(0).GetType() == v8::CTypeInfo::Type::kV8Value");
    let checker_templ = FunctionTemplate::make(
        isolate,
        Some(BasicApiChecker::<Local<Value>, UnexpectedObjectChecker, ()>::slow_callback),
        Local::<Data>::from_local_number(Number::make_f64(isolate, 42.5)),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func_ptr,
        0,
        0,
        0,
    );
    if !accept_any_receiver {
        FunctionTemplate::set_accept_any_receiver(Local::<FunctionTemplate>::arrow(&raw const checker_templ), false);
    }
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        c"api_func".as_ptr(),
        Local::<Data>::from_local_function_template(checker_templ),
        NONE,
    );
    let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    v8_object::Object::set_aligned_pointer_in_internal_field(
        Local::<v8_object::Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        checker as *mut rt::c_void,
        TEST_TYPE_TAG_A,
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
            Local::<Value>::from_local_object(object)
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"receiver\"), object) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"value".as_ptr())),
            initial_value
        )),
        c"(*env) ->Global() ->Set(env->local(), v8_str(\"value\"), initial_value) .FromJust()"
    );
    use_!(Use::new::<Local<Value>>(&mut compile_run_str(source_code)));
    if setup_try_catch { TryCatch::has_caught(OptionalTryCatch::arrow_mut_2(&raw mut try_catch)) } else { false }
}

pub static C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_API_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_ALLOCATION_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_USIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_ISIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_OPTIONS_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_API_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_USIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_U32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_ALLOCATION_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F64_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_I32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_OPTIONS_F32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_ISIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_USIZE: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNC_NO_OPTIONS_U32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_API_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_I32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_I32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_U32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F64_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_THROW_IN_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_UNEXPECTED_OBJECT_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_USIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F32_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_BOOL_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F32_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_ALLOCATION_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_RECURSIVE_REENTRANT_JS_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_BOOL_RETURN_VALUE_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNC_NO_OPTIONS_F64_API_NUMBER_CHECKER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn check_equal_bool(actual: bool, expected: bool, error_msg: *mut ostringstream) {
    if actual != expected {
        print_str(
            ostream::shl_bool(
                print_str(
                    ostream::shl_bool(
                        print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                        expected,
                    ),
                    c", actual: ".as_ptr(),
                ),
                actual,
            ),
            c")".as_ptr(),
        );
    }
}

pub unsafe fn check_equal_i32(actual: i32, expected: i32, error_msg: *mut ostringstream) {
    if actual != expected {
        print_str(
            ostream::shl_i32(
                print_str(
                    ostream::shl_i32(
                        print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                        expected,
                    ),
                    c", actual: ".as_ptr(),
                ),
                actual,
            ),
            c")".as_ptr(),
        );
    }
}

pub unsafe fn check_equal_isize(actual: isize, expected: isize, error_msg: *mut ostringstream) {
    if actual != expected {
        print_str(
            ostream::shl_isize(
                print_str(
                    ostream::shl_isize(
                        print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                        expected,
                    ),
                    c", actual: ".as_ptr(),
                ),
                actual,
            ),
            c")".as_ptr(),
        );
    }
}

pub unsafe fn check_equal_u32(actual: u32, expected: u32, error_msg: *mut ostringstream) {
    if actual != expected {
        print_str(
            ostream::shl_u32(
                print_str(
                    ostream::shl_u32(
                        print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                        expected,
                    ),
                    c", actual: ".as_ptr(),
                ),
                actual,
            ),
            c")".as_ptr(),
        );
    }
}

pub unsafe fn check_equal_usize(actual: usize, expected: usize, error_msg: *mut ostringstream) {
    if actual != expected {
        print_str(
            ostream::shl_usize(
                print_str(
                    ostream::shl_usize(
                        print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                        expected,
                    ),
                    c", actual: ".as_ptr(),
                ),
                actual,
            ),
            c")".as_ptr(),
        );
    }
}

pub unsafe fn check_equal_f64(actual: f64, expected: f64, error_msg: *mut ostringstream) {
    if isnan_f64(expected) {
        if !isnan_f64(actual) {
            print_str(
                ostream::shl_f64(
                    print_str(
                        ostream::shl_f64(
                            print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                            expected,
                        ),
                        c", actual: ".as_ptr(),
                    ),
                    actual,
                ),
                c")".as_ptr(),
            );
        }
    } else {
        // This differentiates between -0 and +0.
        if signbit_f64(actual) != signbit_f64(expected) || actual != expected {
            print_str(
                ostream::shl_f64(
                    print_str(
                        ostream::shl_f64(
                            print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                            expected,
                        ),
                        c", actual: ".as_ptr(),
                    ),
                    actual,
                ),
                c")".as_ptr(),
            );
        }
    }
}

pub unsafe fn check_equal_f32(actual: f32, expected: f32, error_msg: *mut ostringstream) {
    if isnan(expected) {
        if !isnan(actual) {
            print_str(
                ostream::shl_f32(
                    print_str(
                        ostream::shl_f32(
                            print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                            expected,
                        ),
                        c", actual: ".as_ptr(),
                    ),
                    actual,
                ),
                c")".as_ptr(),
            );
        }
    } else {
        // This differentiates between -0 and +0.
        if signbit(actual) != signbit(expected) || actual != expected {
            print_str(
                ostream::shl_f32(
                    print_str(
                        ostream::shl_f32(
                            print_str(error_msg as *mut ostream, c"Value mismatch (expected: ".as_ptr()),
                            expected,
                        ),
                        c", actual: ".as_ptr(),
                    ),
                    actual,
                ),
                c")".as_ptr(),
            );
        }
    }
}

impl SeqOneByteStringChecker<bool, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_bool(f: *mut function_2<bool>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_BOOL_GUARD.begin() {
            *C_FUNCTION_BOOL.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> bool,
                CFunctionBuilderWithFunctionBoolFastOneByteString,
            >(Some(Self::fast_callback_plain_bool), Int64Representation::Number);
            C_FUNCTION_BOOL_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_bool),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_BOOL.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<bool>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_bool(p0: usize, p1: *const FastOneByteString) -> bool {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_bool(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<bool, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_bool(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            function_2::<bool>::call(&raw const (*receiver_ptr).func),
        );
    }
}

impl SeqOneByteStringChecker<f64, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_f64(f: *mut function_2<f64>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_F64_GUARD.begin() {
            *C_FUNCTION_F64.p() = CFunction::make_3::<
                unsafe fn(usize, *const FastOneByteString) -> f64,
                f64,
                *const FastOneByteString,
                false,
            >(Some(Self::fast_callback_plain_f64), Int64Representation::Number);
            C_FUNCTION_F64_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_f64),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_F64.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<f64>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_f64(p0: usize, p1: *const FastOneByteString) -> f64 {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_f64(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<f64, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_f64(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            function_2::<f64>::call(&raw const (*receiver_ptr).func),
        );
    }
}

impl SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_f32(f: *mut function_2<f32>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_F32_GUARD.begin() {
            *C_FUNCTION_F32.p() = CFunction::make_3::<
                unsafe fn(usize, *const FastOneByteString) -> f32,
                f32,
                *const FastOneByteString,
                false,
            >(Some(Self::fast_callback_plain_f32), Int64Representation::Number);
            C_FUNCTION_F32_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_f32),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_F32.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<f32>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_f32(p0: usize, p1: *const FastOneByteString) -> f32 {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_f32(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<f32, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_f64(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            function_2::<f32>::call(&raw const (*receiver_ptr).func) as f64,
        );
    }
}

impl SeqOneByteStringChecker<i32, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_i32(f: *mut function_2<i32>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_I32_GUARD.begin() {
            *C_FUNCTION_I32.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> i32,
                CFunctionBuilderWithFunctionI32FastOneByteString,
            >(Some(Self::fast_callback_plain_i32), Int64Representation::Number);
            C_FUNCTION_I32_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_i32),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_I32.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<i32>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_i32(p0: usize, p1: *const FastOneByteString) -> i32 {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_i32(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<i32, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_i32(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            function_2::<i32>::call(&raw const (*receiver_ptr).func),
        );
    }
}

impl SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }> {
    #[inline]
    pub unsafe fn test_isize_bigint(f: *mut function_2<isize>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_ISIZE_BIGINT_GUARD.begin() {
            *C_FUNCTION_ISIZE_BIGINT.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> isize,
                CFunctionBuilderWithFunctionIsize,
            >(
                Some(Self::fast_callback_plain_isize_bigint), Int64Representation::BigInt
            );
            C_FUNCTION_ISIZE_BIGINT_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_isize_bigint),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_ISIZE_BIGINT.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<isize>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_isize_bigint(p0: usize, p1: *const FastOneByteString) -> isize {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_isize_bigint(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<isize, { Int64Representation::BigInt as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_local::<BigInt>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            BigInt::make(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                function_2::<isize>::call(&raw const (*receiver_ptr).func),
            ),
        );
    }
}

impl SeqOneByteStringChecker<isize, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_isize_number(f: *mut function_2<isize>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_ISIZE_NUMBER_GUARD.begin() {
            *C_FUNCTION_ISIZE_NUMBER.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> isize,
                CFunctionBuilderWithFunctionIsize,
            >(
                Some(Self::fast_callback_plain_isize_number), Int64Representation::Number
            );
            C_FUNCTION_ISIZE_NUMBER_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_isize_number),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_ISIZE_NUMBER.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<isize>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_isize_number(p0: usize, p1: *const FastOneByteString) -> isize {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_isize_number(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<isize, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_isize(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            function_2::<isize>::call(&raw const (*receiver_ptr).func),
        );
    }
}

impl SeqOneByteStringChecker<u32, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_u32(f: *mut function_2<u32>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_U32_GUARD.begin() {
            *C_FUNCTION_U32.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> u32,
                CFunctionBuilderWithFunctionU32FastOneByteString,
            >(Some(Self::fast_callback_plain_u32), Int64Representation::Number);
            C_FUNCTION_U32_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_u32),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_U32.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<u32>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_u32(p0: usize, p1: *const FastOneByteString) -> u32 {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_u32(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<u32, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_u32(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            function_2::<u32>::call(&raw const (*receiver_ptr).func),
        );
    }
}

impl SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }> {
    #[inline]
    pub unsafe fn test_usize_bigint(f: *mut function_2<usize>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_USIZE_BIGINT_GUARD.begin() {
            *C_FUNCTION_USIZE_BIGINT.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> usize,
                CFunctionBuilderWithFunctionUsize,
            >(
                Some(Self::fast_callback_plain_usize_bigint), Int64Representation::BigInt
            );
            C_FUNCTION_USIZE_BIGINT_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_usize_bigint),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_USIZE_BIGINT.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<usize>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_usize_bigint(p0: usize, p1: *const FastOneByteString) -> usize {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_usize_bigint(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<usize, { Int64Representation::BigInt as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_local::<BigInt>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            BigInt::new_from_unsigned(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                function_2::<usize>::call(&raw const (*receiver_ptr).func),
            ),
        );
    }
}

impl SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_usize_number(f: *mut function_2<usize>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_USIZE_NUMBER_GUARD.begin() {
            *C_FUNCTION_USIZE_NUMBER.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString) -> usize,
                CFunctionBuilderWithFunctionUsize,
            >(
                Some(Self::fast_callback_plain_usize_number), Int64Representation::Number
            );
            C_FUNCTION_USIZE_NUMBER_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_usize_number),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_USIZE_NUMBER.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<usize>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_usize_number(p0: usize, p1: *const FastOneByteString) -> usize {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_usize_number(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr = get_internal_field::<SeqOneByteStringChecker<usize, { Int64Representation::Number as u8 }>>(
            Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
            TEST_TYPE_TAG_A,
        );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                function_2::<usize>::call(&raw const (*receiver_ptr).func) as f64,
            ),
        );
    }
}

impl SeqOneByteStringChecker<*mut rt::c_void, { Int64Representation::Number as u8 }> {
    #[inline]
    pub unsafe fn test_void_ptr(f: *mut function_2<*mut rt::c_void>) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_VOID_PTR_GUARD.begin() {
            *C_FUNCTION_VOID_PTR.p() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void,
                    CFunctionBuilderWithFunctionVoidPtrFastOneByteString,
                >(Some(Self::fast_callback_plain_void_ptr), Int64Representation::Number);
            C_FUNCTION_VOID_PTR_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_void_ptr),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_VOID_PTR.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_2::<*mut rt::c_void>::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (typeof slowr !== 'object') { throw new Error(`${slowr} is not object`) }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    pub unsafe fn fast_callback_plain_void_ptr(p0: usize, p1: *const FastOneByteString) -> *mut rt::c_void {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_void_ptr(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr =
            get_internal_field::<SeqOneByteStringChecker<*mut rt::c_void, { Int64Representation::Number as u8 }>>(
                Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
                TEST_TYPE_TAG_A,
            );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        ReturnValue::<Value>::set_local::<External>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            External::make(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                function_2::<*mut rt::c_void>::call(&raw const (*receiver_ptr).func),
                TEST_PTR_TAG,
            ),
        );
    }
}

impl SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6> {
    #[inline]
    pub unsafe fn test_void(f: *mut function_6) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        if C_FUNCTION_VOID_GUARD.begin() {
            *C_FUNCTION_VOID.p() = CFunction::make::<
                unsafe fn(usize, *const FastOneByteString),
                CFunctionBuilderWithFunctionVoidFastOneByteString,
            >(Some(Self::fast_callback_plain_void), Int64Representation::Number);
            C_FUNCTION_VOID_GUARD.end();
        }
        let checker_templ = FunctionTemplate::make(
            isolate,
            Some(Self::slow_callback_void),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            1,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
            C_FUNCTION_VOID.p(),
            0,
            0,
            0,
        );
        let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            V8_WRAPPER_OBJECT_INDEX + 1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"api_func".as_ptr(),
            Local::<Data>::from_local_function_template(checker_templ),
            NONE,
        );
        rt::scoped!(Self, checker = Self::new(&mut rt::scoped(function_6::new_copy(f)).0));
        let object = MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            LocalContext::local(env),
        ));
        v8_object::Object::set_aligned_pointer_in_internal_field(
            Local::<v8_object::Object>::arrow(&raw const object),
            V8_WRAPPER_OBJECT_INDEX,
            &raw mut checker as *mut rt::c_void,
            TEST_TYPE_TAG_A,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
                Local::<Value>::from_local_object(object)
            )),
            c"(*env) ->Global() ->Set(env.local(), v8_str(\"receiver\"), object) .FromJust()"
        );
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(
            c"function func(arg) { return receiver.api_func(arg); }%PrepareFunctionForOptimization(func);func('');"
                .as_ptr(),
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        Self::reset(&raw mut checker);
        compile_run_str(c"%OptimizeFunctionOnNextCall(func);const fastr = func('');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_fast(&raw const checker), c"checker.DidCallFast()");
        Self::reset(&raw mut checker);
        // Call func with two-byte string to take slow path
        compile_run_str(c"const slowr = func('\\u{1F4A9}');".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(Self::did_call_slow(&raw const checker), c"checker.DidCallSlow()");
        compile_run_str(c"if (!Object.is(fastr, slowr)) { throw new Error(`${slowr} is not ${fastr}`); }".as_ptr());
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    }

    #[inline]
    pub unsafe fn fast_callback(receiver: Local<v8_object::Object>, string: *const FastOneByteString) {
        let receiver_ptr = get_internal_field::<
            SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6>,
        >(Local::<v8_object::Object>::deref(&raw const receiver), TEST_TYPE_TAG_A);
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::FastCalled);
        function_6::call(&raw const (*receiver_ptr).func);
    }

    pub unsafe fn fast_callback_plain_void(p0: usize, p1: *const FastOneByteString) {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn slow_callback_void(info: *const FunctionCallbackInfo<Value>) {
        let receiver_ptr =
            get_internal_field::<SeqOneByteStringChecker<(), { Int64Representation::Number as u8 }, function_6>>(
                Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<Value>::this_(info)),
                TEST_TYPE_TAG_A,
            );
        ApiCheckerResultFlags::bitor_assign(&raw mut (*receiver_ptr).result, ApiCheckerResult::SlowCalled);
        check!(
            Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
            c"info[0]->IsString()"
        );
        // do nothing
    }
}

pub static C_FUNCTION_U32: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_USIZE_BIGINT: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_I32: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_VOID: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_BOOL: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_USIZE_NUMBER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_F64: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_ISIZE_BIGINT: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_F32: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_VOID_PTR: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_ISIZE_NUMBER: rt::Global<CFunction> = rt::Global::zeroed();

pub static C_FUNCTION_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_VOID_PTR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_ISIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_USIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_ISIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_USIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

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
    CreateParams::assign_move(orig, moved);
    // Use copy assignment.
    CreateParams::assign(orig, copied);
}
