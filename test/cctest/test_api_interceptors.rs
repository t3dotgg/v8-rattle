// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-interceptors.cc

use std::ptr;
use crate::imports::{strcmp, strncmp};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::{ExceptionContext, ExceptionPropagationMessage, TryCatch};
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{CFunction, FastApiCallbackOptions, Int64Representation};
use crate::include::v8_function_callback::{FunctionCallbackInfo, GetIsolate, PropertyCallbackInfo};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::{
    DONT_DELETE, DONT_ENUM, NONE, Object, Private, PropertyAttribute, PropertyDescriptor, READ_ONLY, SideEffectType,
};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::PageAllocatorPermission;
use crate::include::v8_primitive::{Boolean, Integer, Name, String, Symbol, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, PropertyHandlerFlags, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_ptr_wrap_iter_4;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::span::span;
use crate::lib::string::{add_str, add_string, string, strstr};
use crate::lib::tuple::IGNORE_STATIC;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_3, check_not_null, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strings::snprintf;
use crate::src::common::globals::{ACQUIRE_LOAD, MAX_UINT32};
use crate::src::debug::debug_interface::{EvaluateGlobalMode, evaluate_global};
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::{contexts, property_details};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_global_proxy_heap_object;
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::property_details::ABSENT;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::JSPrototype;
use crate::src::runtime::runtime::optimization_status;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::utils::allocation::get_platform_page_allocator;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, CcTest, LocalContext, RegisterThreadedTest, compile_run_context, compile_run_str, expect_boolean,
    expect_false, expect_int32, expect_string, expect_true, expect_undefined, v8_compile_str, v8_num, v8_run_bool,
    v8_run_int32, v8_run_int32value, v8_str, v8_uint,
};
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_string;
use crate::test_::cctest::heap::heap_utils::invoke_major_gc;
use crate::test_::cctest::test_api::{check_return_value, get_data, make_data};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use rt::{Place as _, Ptr, Text as _};

pub const API_INTERCEPTOR_TAG: u16 = 1;

pub unsafe fn returns42(info: Ptr<FunctionCallbackInfo<Value>>) { Ptr::to(&mut info.get_return_value()).set_i32(42); }

pub unsafe fn returns42_plain(p0: *const FunctionCallbackInfo<Value>) { returns42(Ptr::new(p0)) }

pub unsafe fn return239_callback(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    ApiTestFuzzer::fuzz();
    check_return_value(
        info,
        rt::fn_address(return239_callback_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>)),
    );
    Ptr::to(&mut info.get_return_value()).set_local(v8_str(c"bad value".p()));
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(239.0));
}

pub unsafe fn return239_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    return239_callback(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn empty_interceptor_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    empty_interceptor_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn empty_interceptor_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    empty_interceptor_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn empty_interceptor_query(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    empty_interceptor_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn empty_interceptor_deleter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    empty_interceptor_deleter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn empty_interceptor_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {}

pub unsafe fn empty_interceptor_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    empty_interceptor_enumerator(Ptr::new(p0))
}

pub unsafe fn empty_interceptor_definer_with_side_effect(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let result = compile_run_str(c"interceptor_definer_side_effect()".p());
    if !(*result.arrow()).is_null() {
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn empty_interceptor_definer_with_side_effect_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    empty_interceptor_definer_with_side_effect(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn simple_getter_impl(name_str: Local<String>, info: Ptr<FunctionCallbackInfo<Value>>) {
    let self_ = info.this_();
    Ptr::to(&mut info.get_return_value()).set_local(
        Ptr::to(&mut self_.get(
            info.get_isolate().get_current_context(),
            Local::from_local(String::concat(info.get_isolate(), v8_str(c"accessor_".p()), name_str)),
        ))
        .to_local_checked(),
    );
}

pub unsafe fn simple_setter_impl(name_str: Local<String>, info: Ptr<FunctionCallbackInfo<Value>>) {
    let self_ = info.this_();
    let value = info.index(0);
    Ptr::to(&mut self_.set(
        info.get_isolate().get_current_context(),
        Local::from_local(String::concat(info.get_isolate(), v8_str(c"accessor_".p()), name_str)),
        value,
    ))
    .from_just_move();
}

pub unsafe fn simple_getter_callback(args: Ptr<FunctionCallbackInfo<Value>>) {
    let name_str = args.data_v2().as_value().as_string();
    simple_getter_impl(name_str, args);
}

pub unsafe fn simple_getter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    simple_getter_callback(Ptr::new(p0))
}

pub unsafe fn simple_setter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let name_str = info.data_v2().as_value().as_string();
    simple_setter_impl(name_str, info);
}

pub unsafe fn simple_setter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    simple_setter_callback(Ptr::new(p0))
}

pub unsafe fn symbol_getter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let name = info.data_v2().as_value().as_name();
    check!(name.is_symbol(), c"name->IsSymbol()");
    let isolate = info.get_isolate();
    let sym = name.as_symbol();
    if sym.description(isolate).is_undefined() {
        return;
    }
    simple_getter_impl(sym.description(isolate).as_string(), info);
}

pub unsafe fn symbol_getter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    symbol_getter_callback(Ptr::new(p0))
}

pub unsafe fn symbol_setter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let name = info.data_v2().as_value().as_name();
    check!(name.is_symbol(), c"name->IsSymbol()");
    let isolate = info.get_isolate();
    let sym = name.as_symbol();
    if sym.description(isolate).is_undefined() {
        return;
    }
    simple_setter_impl(sym.description(isolate).as_string(), info);
}

pub unsafe fn symbol_setter_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    symbol_setter_callback(Ptr::new(p0))
}

pub unsafe fn interceptor_getter(generic_name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if generic_name.is_symbol() {
        return Intercepted::No;
    }
    let name = generic_name.as_string();
    rt::object!(utf8 = Utf8Value::construct(info.get_isolate(), Local::from_local(name)));
    let name_str = (*utf8).deref_mut();
    let mut prefix: [i8; 13] = const { rt::chars(b"interceptor_") };
    let mut i: i32 = 0;
    while *name_str.offset(i as isize) != 0 && *prefix.p().cast::<i8>().offset(i as isize) != 0 {
        if *name_str.offset(i as isize) != *prefix.p().cast::<i8>().offset(i as isize) {
            return Intercepted::No;
        }
        i = i.wrapping_add(1);
    }
    let self_ = info.holder().as__2();
    Ptr::to(&mut info.get_return_value()).set_local(
        Ptr::to(&mut self_.get_private(
            info.get_isolate().get_current_context(),
            Private::for_api(info.get_isolate(), v8_str(name_str.offset(i as isize))),
        ))
        .to_local_checked(),
    );
    Intercepted::Yes
}

pub unsafe fn interceptor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn interceptor_setter(
    generic_name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    if generic_name.is_symbol() {
        return Intercepted::No;
    }
    let name = generic_name.as_string();
    // Intercept accesses that set certain integer values, for which the name does
    // not start with 'accessor_'.
    rt::object!(utf8 = Utf8Value::construct(info.get_isolate(), Local::from_local(name)));
    let name_str = (*utf8).deref_mut();
    let mut prefix: [i8; 10] = const { rt::chars(b"accessor_") };
    let mut i: i32 = 0;
    while *name_str.offset(i as isize) != 0 && *prefix.p().cast::<i8>().offset(i as isize) != 0 {
        if *name_str.offset(i as isize) != *prefix.p().cast::<i8>().offset(i as isize) {
            break;
        }
        i = i.wrapping_add(1);
    }
    if *prefix.p().cast::<i8>().offset(i as isize) == 0 {
        return Intercepted::No;
    }
    let context = info.get_isolate().get_current_context();
    if value.is_int32() && Ptr::to(&mut value.int32_value(context)).from_just_move() < 10000 {
        let self_ = info.holder().as__2();
        let symbol = Private::for_api(info.get_isolate(), name);
        Ptr::to(&mut self_.set_private(context, symbol, value)).from_just_move();
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    interceptor_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn generic_interceptor_getter(
    generic_name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    let str_: Local<String> = if generic_name.is_symbol() {
        let name = generic_name.as_symbol().description(isolate);
        if name.is_undefined() {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_sym_".p()), name.as_string())
    } else {
        let name = generic_name.as_string();
        rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(name)));
        let name_str = (*utf8).deref_mut();
        if *name_str as u8 != b'$' {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_str_".p()), name)
    };
    let self_ = info.holder();
    Ptr::to(&mut info.get_return_value())
        .set_local(Ptr::to(&mut self_.get(isolate.get_current_context(), Local::from_local(str_))).to_local_checked());
    Intercepted::Yes
}

pub unsafe fn generic_interceptor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    generic_interceptor_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn generic_interceptor_query(
    generic_name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    let str_: Local<String> = if generic_name.is_symbol() {
        let name = generic_name.as_symbol().description(isolate);
        if name.is_undefined() {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_sym_".p()), name.as_string())
    } else {
        let name = generic_name.as_string();
        rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(name)));
        let name_str = (*utf8).deref_mut();
        if *name_str as u8 != b'$' {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_str_".p()), name)
    };
    let self_ = info.holder();
    let mut attributes: PropertyAttribute = 0;
    let mut exists = false;
    if self_
        .get_property_attributes_with_out_attributes(
            isolate.get_current_context(),
            Local::from_local(str_),
            attributes.p(),
        )
        .to(exists.p())
    {
        if !exists {
            return Intercepted::No;
        }
        Ptr::to(&mut info.get_return_value()).set_i32(attributes as i32);
    }
    Intercepted::Yes
}

pub unsafe fn generic_interceptor_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    generic_interceptor_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn generic_interceptor_setter(
    generic_name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    let str_: Local<String> = if generic_name.is_symbol() {
        let name = generic_name.as_symbol().description(isolate);
        if name.is_undefined() {
            return Intercepted::No;
        }
        String::concat(info.get_isolate(), v8_str(c"_sym_".p()), name.as_string())
    } else {
        let name = generic_name.as_string();
        rt::object!(utf8 = Utf8Value::construct(info.get_isolate(), Local::from_local(name)));
        let name_str = (*utf8).deref_mut();
        if *name_str as u8 != b'$' {
            return Intercepted::No;
        }
        String::concat(info.get_isolate(), v8_str(c"_str_".p()), name)
    };
    let self_ = info.holder();
    Ptr::to(&mut self_.set(info.get_isolate().get_current_context(), Local::from_local(str_), value)).from_just_move();
    Intercepted::Yes
}

pub unsafe fn generic_interceptor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    generic_interceptor_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn add_accessor(
    isolate: Ptr<Isolate>,
    templ: Local<FunctionTemplate>,
    name: Local<Name>,
    getter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let getter_templ = FunctionTemplate::make(
        isolate,
        getter,
        Local::from_local_name(name),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let setter_templ = FunctionTemplate::make(
        isolate,
        setter,
        Local::from_local_name(name),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    templ.prototype_template().set_accessor_property(name, getter_templ, setter_templ, NONE);
}

pub unsafe fn add_string_only_interceptor(
    templ: Local<FunctionTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
) {
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        getter,
        setter,
        None,
        None,
        None,
        Local::<Data>::from_local_value(Local::new()),
        property_handler_flags::ONLY_INTERCEPT_STRINGS,
    )));
}

pub unsafe fn add_interceptor(
    templ: Local<FunctionTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
) {
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        getter,
        setter,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
}

pub unsafe fn dummy_indexed_property_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_indexed_property_getter_plain as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_indexed_property_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_named_property_getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_named_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_named_property_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn dummy_indexed_property_definer(
    index: u32,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_indexed_property_definer_plain
                as unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_definer_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    dummy_indexed_property_definer(p0, Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn dummy_named_property_definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    dummy_named_property_definer(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn dummy_named_property_definer(
    property: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_named_property_definer_plain
                as unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_setter(
    index: u32,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_indexed_property_setter_plain as unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_indexed_property_setter(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn dummy_named_property_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_named_property_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn dummy_named_property_setter(
    property: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_named_property_setter_plain as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_descriptor(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_indexed_property_descriptor_plain as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_indexed_property_descriptor(p0, Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_named_property_descriptor(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_descriptor(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_named_property_descriptor_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_indexed_property_query_plain as unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    dummy_indexed_property_query(p0, Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    dummy_named_property_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_query(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_named_property_query_plain as unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_deleter(index: u32, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_indexed_property_deleter_plain as unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_indexed_property_deleter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_named_property_deleter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn dummy_named_property_deleter(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            dummy_named_property_deleter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    check_return_value(
        info,
        rt::fn_address(dummy_indexed_property_enumerator_plain as unsafe fn(*const PropertyCallbackInfo<Array>)),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
}

pub unsafe fn dummy_indexed_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    dummy_indexed_property_enumerator(Ptr::new(p0))
}

pub unsafe fn dummy_named_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    check_return_value(
        info,
        rt::fn_address(dummy_named_property_enumerator_plain as unsafe fn(*const PropertyCallbackInfo<Array>)),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
}

pub unsafe fn dummy_named_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    dummy_named_property_enumerator(Ptr::new(p0))
}

pub static ECHO_NAMED_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn echo_named_property(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Ptr::to(&mut v8_str(c"data".p()).equals(
            info.get_isolate().get_current_context(),
            info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value()
        ))
        .from_just_move(),
        c"v8_str(\"data\") ->Equals(info.GetIsolate()->GetCurrentContext(), info.DataV2().As<v8::Value>()) .FromJust()"
    );
    *ECHO_NAMED_CALL_COUNT.p().m() = (*ECHO_NAMED_CALL_COUNT.p()).wrapping_add(1);
    Ptr::to(&mut info.get_return_value()).set_local(name);
    Intercepted::Yes
}

pub unsafe fn echo_named_property_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    echo_named_property(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn interceptor_has_own_property_getter(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn interceptor_has_own_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_has_own_property_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn interceptor_has_own_property_getter_gc(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    invoke_major_gc(CcTest::heap());
    Intercepted::No
}

pub unsafe fn interceptor_has_own_property_getter_gc_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_has_own_property_getter_gc(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn query_callback(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    let query_counter_int = get_data::<i32, _, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    *query_counter_int.m() = (*query_counter_int).wrapping_add(1);
    let context = info.get_isolate().get_current_context();
    if Ptr::to(&mut v8_str(c"prop_rw".p()).equals(context, Local::from_local_name(property))).from_just_move() {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
        return Intercepted::Yes;
    }
    if Ptr::to(&mut v8_str(c"prop_ro".p()).equals(context, Local::from_local_name(property))).from_just_move() {
        Ptr::to(&mut info.get_return_value()).set_i32(READ_ONLY as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

/// Examples that show when the query callback is triggered.
pub unsafe fn test_query_interceptor_with_interceptor_is_proto(interceptor_is_proto: bool, masking: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let interceptor_is_object = !interceptor_is_proto;
    let mut query_counter: i32 = 0;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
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
    let mut config = NamedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    config.query = Some(query_callback_plain);
    config.data = Local::<Data>::from_local_external(make_data(isolate, query_counter.p().cast()));
    if !masking {
        config.flags = property_handler_flags::NON_MASKING;
    }
    templ.instance_template().set_handler(config.p());
    let interceptor =
        Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
            .to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"interceptor".p())),
        Local::from_local_object(interceptor),
    ))
    .from_just_move();
    v8_run_bool(c"Object.defineProperties(interceptor.__proto__, {  proto_prop_rw: {configurable:true, writable:true, enumerable:true},  proto_prop_ro: {configurable:true, writable:false, enumerable:true},});".p());
    if interceptor_is_proto {
        v8_run_bool(c"var obj = Object.create(interceptor);".p());
    } else {
        v8_run_bool(c"var obj = interceptor;".p());
    }
    //
    // Perform operations on properties not intercepted by the interceptor.
    //

    query_counter = 0;
    check!(
        v8_run_bool(c"Object.getOwnPropertyDescriptor(obj, 'x') === undefined;".p()),
        c"v8_run_bool(\"Object.getOwnPropertyDescriptor(obj, 'x') === undefined;\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'not_enum', {value: 17});".p());
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'enum', {value: 17, enumerable: true, writable: true});".p());
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        v8_run_bool(c"obj.propertyIsEnumerable('enum');".p()),
        c"v8_run_bool(\"obj.propertyIsEnumerable('enum');\")"
    );
    if interceptor_is_object {
        if masking {
            check_eq!(1, query_counter, c"1 == query_counter");
        }
        if !masking {
            check_eq!(0, query_counter, c"0 == query_counter");
        }
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        !v8_run_bool(c"obj.propertyIsEnumerable('not_enum');".p()),
        c"!v8_run_bool(\"obj.propertyIsEnumerable('not_enum');\")"
    );
    if interceptor_is_object {
        if masking {
            check_eq!(1, query_counter, c"1 == query_counter");
        }
        if !masking {
            check_eq!(0, query_counter, c"0 == query_counter");
        }
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(v8_run_bool(c"obj.hasOwnProperty('enum');".p()), c"v8_run_bool(\"obj.hasOwnProperty('enum');\")");
    check!(v8_run_bool(c"obj.hasOwnProperty('not_enum');".p()), c"v8_run_bool(\"obj.hasOwnProperty('not_enum');\")");
    if interceptor_is_object && masking {
        check_eq!(2, query_counter, c"2 == query_counter");
    } else {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(!v8_run_bool(c"obj.hasOwnProperty('x');".p()), c"!v8_run_bool(\"obj.hasOwnProperty('x');\")");
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        !v8_run_bool(c"obj.propertyIsEnumerable('undef');".p()),
        c"!v8_run_bool(\"obj.propertyIsEnumerable('undef');\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'enum', {value: 42});".p());
    if interceptor_is_object {
        if masking {
            check_eq!(1, query_counter, c"1 == query_counter");
        }
        if !masking {
            check_eq!(0, query_counter, c"0 == query_counter");
        }
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(!v8_run_bool(c"'x' in obj;".p()), c"!v8_run_bool(\"'x' in obj;\")");
    check_eq!(1, query_counter, c"1 == query_counter");
    //
    // Perform operations on properties intercepted by the interceptor.
    //

    // Attempt to store to interceptor's RW property should trigger query
    // and since there are no setter, the property should be added to the
    // object itself.
    query_counter = 0;
    check_eq!(
        interceptor_is_object,
        v8_run_bool(c"obj.hasOwnProperty('prop_rw');".p()),
        c"interceptor_is_object == v8_run_bool(\"obj.hasOwnProperty('prop_rw');\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"obj.prop_rw = 44;".p());
    // First call happens during property lookup and second call happens
    // (as there are no setter callback) as a part of define_own_property on
    // the obj.
    if interceptor_is_object {
        check_eq!(2, query_counter, c"2 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    query_counter = 0;
    // Either the property already existed on the object or it was added
    // by the last store.
    check!(v8_run_bool(c"obj.hasOwnProperty('prop_rw');".p()), c"v8_run_bool(\"obj.hasOwnProperty('prop_rw');\")");
    if interceptor_is_object && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    } else {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    // Attempt to store to interceptor's RO property should trigger query
    // and since it's RO the store shouldn't happen.

    query_counter = 0;
    v8_run_bool(c"obj.prop_ro = 44;".p());
    check_eq!(1, query_counter, c"1 == query_counter");
    query_counter = 0;
    check_eq!(
        interceptor_is_object,
        v8_run_bool(c"obj.hasOwnProperty('prop_ro');".p()),
        c"interceptor_is_object == v8_run_bool(\"obj.hasOwnProperty('prop_ro');\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    //
    // Perform operations on properties existing in the interceptor's prototype.
    //

    query_counter = 0;
    check!(
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_rw');".p()),
        c"!v8_run_bool(\"obj.hasOwnProperty('proto_prop_rw');\")"
    );
    if interceptor_is_object && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_ro');".p()),
        c"!v8_run_bool(\"obj.hasOwnProperty('proto_prop_ro');\")"
    );
    if interceptor_is_object && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    // Attempt to store to interceptor's prototype's RW property should trigger
    // query and since it's RW the store should happen.
    query_counter = 0;
    v8_run_bool(c"obj.proto_prop_rw = 44;".p());
    // First call happens during property lookup and second call happens
    // (as there are no setter callback) as a part of define_own_property on
    // the obj.
    if interceptor_is_object && masking {
        check_eq!(2, query_counter, c"2 == query_counter");
    }
    if interceptor_is_proto && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    // Property on the prototype chain hides it from non-masking interceptor.
    if !masking {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        v8_run_bool(c"obj.hasOwnProperty('proto_prop_rw');".p()),
        c"v8_run_bool(\"obj.hasOwnProperty('proto_prop_rw');\")"
    );
    if interceptor_is_object && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    // Attempt to store to interceptor's prototype's RO property should not
    // trigger query because its existence "blocks" the store from happening.
    query_counter = 0;
    v8_run_bool(c"obj.proto_prop_ro = 44;".p());
    if interceptor_is_object {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    if interceptor_is_proto {
        // On the way to the interceptor's prototype there's an interceptor which
        // might be queried.
        if masking {
            check_eq!(1, query_counter, c"1 == query_counter");
        }
        if !masking {
            check_eq!(0, query_counter, c"0 == query_counter");
        }
    }
    query_counter = 0;
    check!(
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_ro');".p()),
        c"!v8_run_bool(\"obj.hasOwnProperty('proto_prop_ro');\")"
    );
    if interceptor_is_object && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_object && !masking {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
}

pub unsafe fn test_query_interceptor() {
    test_query_interceptor_with_interceptor_is_proto(
        /* interceptor_is_prototype */ false, /* masking */ true,
    );
}

pub static REGISTER_QUERY_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_query_interceptor() {
    REGISTER_QUERY_INTERCEPTOR.p().construct(Some(test_query_interceptor), c"QueryInterceptor".p());
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor() {
    REGISTER_TEST_QUERY_INTERCEPTOR.p().construct(
        Some(test_query_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"QueryInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_INTERCEPTOR.p());
}

pub unsafe fn test_query_interceptor_non_masking() {
    test_query_interceptor_with_interceptor_is_proto(
        /* interceptor_is_prototype */ false, /* masking */ false,
    );
}

pub static REGISTER_QUERY_INTERCEPTOR_NON_MASKING: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_query_interceptor_non_masking() {
    REGISTER_QUERY_INTERCEPTOR_NON_MASKING
        .p()
        .construct(Some(test_query_interceptor_non_masking), c"QueryInterceptorNonMasking".p());
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR_NON_MASKING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor_non_masking() {
    REGISTER_TEST_QUERY_INTERCEPTOR_NON_MASKING.p().construct(
        Some(test_query_interceptor_non_masking),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"QueryInterceptorNonMasking".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_INTERCEPTOR_NON_MASKING.p());
}

pub unsafe fn test_query_interceptor_prototype() {
    test_query_interceptor_with_interceptor_is_proto(/* interceptor_is_prototype */ true, /* masking */ true);
}

pub static REGISTER_QUERY_INTERCEPTOR_PROTOTYPE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_query_interceptor_prototype() {
    REGISTER_QUERY_INTERCEPTOR_PROTOTYPE
        .p()
        .construct(Some(test_query_interceptor_prototype), c"QueryInterceptorPrototype".p());
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor_prototype() {
    REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE.p().construct(
        Some(test_query_interceptor_prototype),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"QueryInterceptorPrototype".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE.p());
}

pub unsafe fn test_query_interceptor_prototype_non_masking() {
    test_query_interceptor_with_interceptor_is_proto(
        /* interceptor_is_prototype */ true, /* masking */ false,
    );
}

pub static REGISTER_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_query_interceptor_prototype_non_masking() {
    REGISTER_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING
        .p()
        .construct(Some(test_query_interceptor_prototype_non_masking), c"QueryInterceptorPrototypeNonMasking".p());
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor_prototype_non_masking() {
    REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING.p().construct(
        Some(test_query_interceptor_prototype_non_masking),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"QueryInterceptorPrototypeNonMasking".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING.p());
}

pub static GET_WAS_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static SET_WAS_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static SET_WAS_CALLED_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    getter_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn getter_callback(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    *GET_WAS_CALLED.p().m() = true;
    Intercepted::No
}

pub unsafe fn setter_callback_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn setter_callback(
    property: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    *SET_WAS_CALLED.p().m() = true;
    *SET_WAS_CALLED_COUNTER.p().m() = (*SET_WAS_CALLED_COUNTER.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn intercepting_setter_callback_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    intercepting_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn intercepting_setter_callback(
    property: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    Intercepted::Yes
}

/// Check that get callback is called in defineProperty with accessor descriptor.
pub unsafe fn test_definer_callback_accessor_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(getter_callback_plain),
        Some(setter_callback_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    *GET_WAS_CALLED.p().m() = false;
    *SET_WAS_CALLED.p().m() = false;
    Ptr::to(
        &mut v8_compile_str(c"Object.defineProperty(obj, 'x', {set: function() {return 17;}});".p()).run(env.local()),
    )
    .to_local_checked();
    check!(*GET_WAS_CALLED.p(), c"get_was_called");
    check!(!*SET_WAS_CALLED.p(), c"!set_was_called");
}

pub static REGISTER_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_definer_callback_accessor_interceptor() {
    REGISTER_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR
        .p()
        .construct(Some(test_definer_callback_accessor_interceptor), c"DefinerCallbackAccessorInterceptor".p());
}

pub static REGISTER_TEST_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_definer_callback_accessor_interceptor() {
    REGISTER_TEST_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR.p().construct(
        Some(test_definer_callback_accessor_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"DefinerCallbackAccessorInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR.p());
}

/// Check that set callback is called for function declarations.
pub unsafe fn test_setter_callback_function_declaration_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        Some(setter_callback_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    *SET_WAS_CALLED_COUNTER.p().m() = 0;
    // Declare function.
    let mut code = v8_str(c"function x() {return 42;}; x();".p());
    check_eq!(42, Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked().int32_value(ctx)).from_just_move(), c"42 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(1, *SET_WAS_CALLED_COUNTER.p(), c"1 == set_was_called_counter");
    // Redeclare function.
    code = v8_str(c"function x() {return 43;}; x();".p());
    check_eq!(43, Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked().int32_value(ctx)).from_just_move(), c"43 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(2, *SET_WAS_CALLED_COUNTER.p(), c"2 == set_was_called_counter");
    // Redefine function.
    code = v8_str(c"x = function() {return 44;}; x();".p());
    check_eq!(44, Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked().int32_value(ctx)).from_just_move(), c"44 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(3, *SET_WAS_CALLED_COUNTER.p(), c"3 == set_was_called_counter");
}

pub static REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_setter_callback_function_declaration_interceptor() {
    REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR.p().construct(
        Some(test_setter_callback_function_declaration_interceptor),
        c"SetterCallbackFunctionDeclarationInterceptor".p(),
    );
}

pub static REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_setter_callback_function_declaration_interceptor() {
    REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR.p().construct(
        Some(test_setter_callback_function_declaration_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SetterCallbackFunctionDeclarationInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR.p());
}

pub static DESCRIPTOR_WAS_CALLED: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn property_descriptor_callback(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    // Intercept the callback and create some descriptor.
    *DESCRIPTOR_WAS_CALLED.p().m() = (*DESCRIPTOR_WAS_CALLED.p()).wrapping_add(1);
    let code = c"var desc = {value: 5};desc;".p();
    let descriptor =
        Ptr::to(&mut v8_compile_str(code).run(info.get_isolate().get_current_context())).to_local_checked();
    Ptr::to(&mut info.get_return_value()).set_local(descriptor);
    Intercepted::Yes
}

pub unsafe fn property_descriptor_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    property_descriptor_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Check that the descriptor callback is called on the global object.
pub unsafe fn test_descriptor_callback_on_global_object() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        Some(property_descriptor_callback_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    *DESCRIPTOR_WAS_CALLED.p().m() = 0;
    // Declare function.
    let code = v8_str(c"var x = 42; var desc = Object.getOwnPropertyDescriptor(this, 'x'); desc.value;".p());
    check_eq!(5, Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked().int32_value(ctx)).from_just_move(), c"5 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(1, *DESCRIPTOR_WAS_CALLED.p(), c"1 == descriptor_was_called");
}

pub static REGISTER_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_descriptor_callback_on_global_object() {
    REGISTER_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT
        .p()
        .construct(Some(test_descriptor_callback_on_global_object), c"DescriptorCallbackOnGlobalObject".p());
}

pub static REGISTER_TEST_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_descriptor_callback_on_global_object() {
    REGISTER_TEST_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT.p().construct(
        Some(test_descriptor_callback_on_global_object),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"DescriptorCallbackOnGlobalObject".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT.p());
}

pub unsafe fn query_callback_set_dont_delete_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_callback_set_dont_delete(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn query_callback_set_dont_delete(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    Ptr::to(&mut info.get_return_value()).set_i32(DONT_DELETE as i32);
    Intercepted::Yes
}

/// Regression for a Node.js test that fails in debug mode.
pub unsafe fn test_interceptor_function_redeclare_with_query_callback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        Some(query_callback_set_dont_delete_plain),
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    // Declare and redeclare function.
    let code = v8_str(c"function x() {return 42;};function x() {return 43;};".p());
    Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked();
}

pub static REGISTER_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_function_redeclare_with_query_callback() {
    REGISTER_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK.p().construct(
        Some(test_interceptor_function_redeclare_with_query_callback),
        c"InterceptorFunctionRedeclareWithQueryCallback".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_function_redeclare_with_query_callback() {
    REGISTER_TEST_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK.p().construct(
        Some(test_interceptor_function_redeclare_with_query_callback),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorFunctionRedeclareWithQueryCallback".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK.p());
}

/// A lexical declaration must throw when the interceptor reports the property
/// as non-configurable (DontDelete), per has_restricted_global_property checks in
/// https://tc39.es/ecma262/#sec-globaldeclarationinstantiation.
pub unsafe fn test_lexical_decl_throws_for_restricted_global_via_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        Some(query_callback_set_dont_delete_plain),
        None,
        None,
        Local::<Data>::from_local_value(Local::new()),
        property_handler_flags::HAS_DONT_DELETE_PROPERTY,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    let code = v8_str(c"let x;".p());
    check!(
        Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx).is_empty(),
        c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
}

pub static REGISTER_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_lexical_decl_throws_for_restricted_global_via_interceptor() {
    REGISTER_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR.p().construct(
        Some(test_lexical_decl_throws_for_restricted_global_via_interceptor),
        c"LexicalDeclThrowsForRestrictedGlobalViaInterceptor".p(),
    );
}

pub static REGISTER_TEST_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_lexical_decl_throws_for_restricted_global_via_interceptor() {
    REGISTER_TEST_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR.p().construct(
        Some(test_lexical_decl_throws_for_restricted_global_via_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"LexicalDeclThrowsForRestrictedGlobalViaInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR.p());
}

/// Without HAS_DONT_DELETE_PROPERTY, the interceptor is not consulted for
/// has_restricted_global_property and lexical declarations succeed.
pub unsafe fn test_lexical_decl_succeeds_without_restricted_global_flag() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        Some(query_callback_set_dont_delete_plain),
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    let code = v8_str(c"let x;".p());
    check!(
        !Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx).is_empty(),
        c"!v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
}

pub static REGISTER_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_lexical_decl_succeeds_without_restricted_global_flag() {
    REGISTER_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG.p().construct(
        Some(test_lexical_decl_succeeds_without_restricted_global_flag),
        c"LexicalDeclSucceedsWithoutRestrictedGlobalFlag".p(),
    );
}

pub static REGISTER_TEST_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_lexical_decl_succeeds_without_restricted_global_flag() {
    REGISTER_TEST_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG.p().construct(
        Some(test_lexical_decl_succeeds_without_restricted_global_flag),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"LexicalDeclSucceedsWithoutRestrictedGlobalFlag".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG.p());
}

/// Regression test for chromium bug 656648.
/// Do not crash on non-masking, intercepting setter callbacks.
pub unsafe fn test_non_masking_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        Some(intercepting_setter_callback_plain),
        None,
        None,
        None,
        Local::<Data>::from_local_value(Local::new()),
        property_handler_flags::NON_MASKING,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    let code = v8_str(c"function x() {return 43;};".p());
    Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked();
}

pub static REGISTER_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor() {
    REGISTER_NON_MASKING_INTERCEPTOR.p().construct(Some(test_non_masking_interceptor), c"NonMaskingInterceptor".p());
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR.p());
}

/// Check that function re-declarations throw if they are read-only.
pub unsafe fn test_setter_callback_function_declaration_interceptor_throw() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        Some(setter_callback_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    *SET_WAS_CALLED.p().m() = false;
    let mut code = v8_str(
        c"function x() {return 42;};Object.defineProperty(this, 'x', {configurable: false, writable: false});x();".p(),
    );
    check_eq!(42, Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx)).to_local_checked().int32_value(ctx)).from_just_move(), c"42 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check!(*SET_WAS_CALLED.p(), c"set_was_called");
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    *SET_WAS_CALLED.p().m() = false;
    // Redeclare function that is read-only.
    code = v8_str(c"function x() {return 43;};".p());
    check!(
        Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx).is_empty(),
        c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    check!(!*SET_WAS_CALLED.p(), c"!set_was_called");
}

pub static REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_setter_callback_function_declaration_interceptor_throw() {
    REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW.p().construct(
        Some(test_setter_callback_function_declaration_interceptor_throw),
        c"SetterCallbackFunctionDeclarationInterceptorThrow".p(),
    );
}

pub static REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_setter_callback_function_declaration_interceptor_throw() {
    REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW.p().construct(
        Some(test_setter_callback_function_declaration_interceptor_throw),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SetterCallbackFunctionDeclarationInterceptorThrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW.p());
}

pub static GET_WAS_CALLED_IN_ORDER: rt::Global<bool> = rt::Global::new(false);

pub static DEFINE_WAS_CALLED_IN_ORDER: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn getter_callback_order_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    getter_callback_order(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn getter_callback_order(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    *GET_WAS_CALLED_IN_ORDER.p().m() = true;
    check!(!*DEFINE_WAS_CALLED_IN_ORDER.p(), c"!define_was_called_in_order");
    Ptr::to(&mut info.get_return_value()).set_local(property);
    Intercepted::Yes
}

pub unsafe fn definer_callback_order_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    definer_callback_order(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn definer_callback_order(
    property: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    // Get called before define_property because we query the descriptor first.
    check!(*GET_WAS_CALLED_IN_ORDER.p(), c"get_was_called_in_order");
    *DEFINE_WAS_CALLED_IN_ORDER.p().m() = true;
    Intercepted::No
}

/// Check that getter callback is called before definer callback.
pub unsafe fn test_definer_callback_get_and_define() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        Some(getter_callback_order_plain),
        Some(setter_callback_plain),
        None,
        None,
        None,
        Some(definer_callback_order_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    check!(!*GET_WAS_CALLED_IN_ORDER.p(), c"!get_was_called_in_order");
    check!(!*DEFINE_WAS_CALLED_IN_ORDER.p(), c"!define_was_called_in_order");
    Ptr::to(
        &mut v8_compile_str(c"Object.defineProperty(obj, 'x', {set: function() {return 17;}});".p()).run(env.local()),
    )
    .to_local_checked();
    check!(*GET_WAS_CALLED_IN_ORDER.p(), c"get_was_called_in_order");
    check!(*DEFINE_WAS_CALLED_IN_ORDER.p(), c"define_was_called_in_order");
}

pub static REGISTER_DEFINER_CALLBACK_GET_AND_DEFINE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_definer_callback_get_and_define() {
    REGISTER_DEFINER_CALLBACK_GET_AND_DEFINE
        .p()
        .construct(Some(test_definer_callback_get_and_define), c"DefinerCallbackGetAndDefine".p());
}

pub static REGISTER_TEST_DEFINER_CALLBACK_GET_AND_DEFINE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_definer_callback_get_and_define() {
    REGISTER_TEST_DEFINER_CALLBACK_GET_AND_DEFINE.p().construct(
        Some(test_definer_callback_get_and_define),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"DefinerCallbackGetAndDefine".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEFINER_CALLBACK_GET_AND_DEFINE.p());
}

/// Workaround for no-snapshot builds: only intercept once Context::New() is
/// done, otherwise we'll intercept
/// bootstrapping like defining array on the global object.
pub static CONTEXT_IS_DONE: rt::Global<bool> = rt::Global::new(false);

pub static GETTER_CALLBACK_WAS_CALLED: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn return_undefined_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    return_undefined_getter_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn return_undefined_getter_callback(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    if *CONTEXT_IS_DONE.p() {
        *GETTER_CALLBACK_WAS_CALLED.p().m() = true;
        Ptr::to(&mut info.get_return_value()).set_undefined();
        return Intercepted::Yes;
    }
    Intercepted::No
}

/// Check that an interceptor is not invoked during ES6 style definitions inside
/// an object literal.
pub unsafe fn test_in_object_literal_definition_with_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    // Set up a context in which all global object definitions are intercepted.
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = templ.instance_template();
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(return_undefined_getter_callback_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    *CONTEXT_IS_DONE.p().m() = true;
    // The interceptor returns undefined for any global object,
    // so setting a property on an object should throw.
    let mut code = v8_str(c"var o = {}; o.x = 5".p());
    {
        *GETTER_CALLBACK_WAS_CALLED.p().m() = false;
        rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
        check!(
            Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx).is_empty(),
            c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(*GETTER_CALLBACK_WAS_CALLED.p(), c"getter_callback_was_called");
    }
    // Defining a property in the object literal should not throw
    // because the interceptor is not invoked.
    *GETTER_CALLBACK_WAS_CALLED.p().m() = false;
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    code = v8_str(c"var l = {x: 5};".p());
    check!(
        Ptr::to(&mut Ptr::to(&mut Script::compile(ctx, code, Ptr::null())).to_local_checked().run(ctx))
            .to_local_checked()
            .is_undefined(),
        c"v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->IsUndefined()"
    );
    check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    check!(!*GETTER_CALLBACK_WAS_CALLED.p(), c"!getter_callback_was_called");
}

pub static REGISTER_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_in_object_literal_definition_with_interceptor() {
    REGISTER_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR.p().construct(
        Some(test_in_object_literal_definition_with_interceptor),
        c"InObjectLiteralDefinitionWithInterceptor".p(),
    );
}

pub static REGISTER_TEST_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_in_object_literal_definition_with_interceptor() {
    REGISTER_TEST_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR.p().construct(
        Some(test_in_object_literal_definition_with_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InObjectLiteralDefinitionWithInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR.p());
}

pub unsafe fn test_interceptor_has_own_property() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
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
    let instance_templ = fun_templ.instance_template();
    instance_templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_has_own_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let function = Ptr::to(&mut fun_templ.get_function(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"constructor".p())),
        Local::from_local_function(function),
    ))
    .from_just_move();
    let mut value = compile_run_str(c"var o = new constructor();o.hasOwnProperty('ostehaps');".p());
    check!(!value.boolean_value(isolate), c"!value->BooleanValue(isolate)");
    value = compile_run_str(c"o.ostehaps = 42;o.hasOwnProperty('ostehaps');".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    value = compile_run_str(c"var p = new constructor();p.hasOwnProperty('ostehaps');".p());
    check!(!value.boolean_value(isolate), c"!value->BooleanValue(isolate)");
}

pub static REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_own_property() {
    REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY
        .p()
        .construct(Some(test_interceptor_has_own_property), c"InterceptorHasOwnProperty".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_own_property() {
    REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY.p().construct(
        Some(test_interceptor_has_own_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasOwnProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY.p());
}

pub unsafe fn test_interceptor_has_own_property_causing_gc() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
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
    let instance_templ = fun_templ.instance_template();
    instance_templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_has_own_property_getter_gc_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let function = Ptr::to(&mut fun_templ.get_function(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"constructor".p())),
        Local::from_local_function(function),
    ))
    .from_just_move();
    // Let's first make some stuff so we can be sure to get a good GC.
    compile_run_str(c"function makestr(size) {  switch (size) {    case 1: return 'f';    case 2: return 'fo';    case 3: return 'foo';  }  return makestr(size >> 1) + makestr((size + 1) >> 1);}var x = makestr(12345);x = makestr(31415);x = makestr(23456);".p());
    let value =
        compile_run_str(c"var o = new constructor();o.__proto__ = new String(x);o.hasOwnProperty('ostehaps');".p());
    check!(!value.boolean_value(isolate), c"!value->BooleanValue(isolate)");
}

pub static REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_own_property_causing_gc() {
    REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC
        .p()
        .construct(Some(test_interceptor_has_own_property_causing_gc), c"InterceptorHasOwnPropertyCausingGC".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_own_property_causing_gc() {
    REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC.p().construct(
        Some(test_interceptor_has_own_property_causing_gc),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasOwnPropertyCausingGC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC.p());
}

pub unsafe fn check_interceptor_ic_fn(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    flags: PropertyHandlerFlags,
    source: Ptr<i8>,
    expected: optional_2<i32>,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    // deleter
    // enumerator
    // descriptor
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
        getter,
        setter,
        query,
        None,
        None,
        definer,
        None,
        Local::from_local(v8_str(c"data".p())),
        flags,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let value = compile_run_str(source);
    if expected.to_bool() {
        check_eq!(
            *expected.deref_mut(),
            Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
            c"*expected == value->Int32Value(context.local()).FromJust()"
        );
    } else {
        check!(value.base.is_empty(), c"value.IsEmpty()");
    }
}

pub unsafe fn check_interceptor_ic(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    source: Ptr<i8>,
    expected: optional_2<i32>,
) {
    check_interceptor_ic_fn(getter, None, query, None, property_handler_flags::NONE, source, expected);
}

pub unsafe fn check_interceptor_load_ic(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    source: Ptr<i8>,
    expected: i32,
) {
    check_interceptor_ic_fn(
        getter,
        None,
        None,
        None,
        property_handler_flags::NONE,
        source,
        optional_2::from_value_2(expected),
    );
}

pub unsafe fn interceptor_load_ic_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    let context = isolate.get_current_context();
    check!(
        Ptr::to(
            &mut v8_str(c"data".p())
                .equals(context, info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value())
        )
        .from_just_move(),
        c"v8_str(\"data\") ->Equals(context, info.DataV2().As<v8::Value>()) .FromJust()"
    );
    check!(
        Ptr::to(&mut v8_str(c"x".p()).equals(context, Local::from_local_name(name))).from_just_move(),
        c"v8_str(\"x\")->Equals(context, name).FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(Integer::make(isolate, 42));
    Intercepted::Yes
}

pub unsafe fn interceptor_load_ic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_ic_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// This test should hit the load IC for the interceptor case.
pub unsafe fn test_interceptor_load_ic() {
    check_interceptor_load_ic(
        Some(interceptor_load_ic_getter_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x;}".p(),
        42,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic() {
    REGISTER_INTERCEPTOR_LOAD_IC.p().construct(Some(test_interceptor_load_ic), c"InterceptorLoadIC".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC.p().construct(
        Some(test_interceptor_load_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC.p());
}

// Below go several tests which verify that JITing for various
// configurations of interceptor and explicit fields works fine
// (those cases are special cased to get better performance).

pub unsafe fn interceptor_load_xic_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let isolate = info.get_isolate();
    if Ptr::to(&mut v8_str(c"x".p()).equals(isolate.get_current_context(), Local::from_local_name(name)))
        .from_just_move()
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_i32(42);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_load_xic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_xic_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn interceptor_load_xic_getter_with_side_effects(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    // TODO(ishell): figure out what is the test supposed to do regarding
    // producing side effects but claiming that the interceptor hasn't
    // intercepted the operation. Is it about restarting the lookup iterator?
    ApiTestFuzzer::fuzz();
    compile_run_str(c"interceptor_getter_side_effect()".p());
    let isolate = info.get_isolate();
    if Ptr::to(&mut v8_str(c"x".p()).equals(isolate.get_current_context(), Local::from_local_name(name)))
        .from_just_move()
    {
        Ptr::to(&mut info.get_return_value()).set_i32(42);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_load_xic_getter_with_side_effects_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    interceptor_load_xic_getter_with_side_effects(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_interceptor_load_ic_with_field_on_holder() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;o.y = 239;for (var i = 0; i < 1000; i++) {  result = o.y;}".p(),
        239,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_field_on_holder() {
    REGISTER_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER
        .p()
        .construct(Some(test_interceptor_load_ic_with_field_on_holder), c"InterceptorLoadICWithFieldOnHolder".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_field_on_holder() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER.p().construct(
        Some(test_interceptor_load_ic_with_field_on_holder),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICWithFieldOnHolder".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER.p());
}

pub unsafe fn test_interceptor_load_ic_with_substituted_proto() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;o.__proto__ = { 'y': 239 };for (var i = 0; i < 1000; i++) {  result = o.y + o.x;}".p(),
        239 + 42,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_substituted_proto() {
    REGISTER_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO
        .p()
        .construct(Some(test_interceptor_load_ic_with_substituted_proto), c"InterceptorLoadICWithSubstitutedProto".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_substituted_proto() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO.p().construct(
        Some(test_interceptor_load_ic_with_substituted_proto),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICWithSubstitutedProto".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO.p());
}

pub unsafe fn test_interceptor_load_ic_with_property_on_proto() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;o.__proto__.y = 239;for (var i = 0; i < 1000; i++) {  result = o.y + o.x;}".p(),
        239 + 42,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_property_on_proto() {
    REGISTER_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO
        .p()
        .construct(Some(test_interceptor_load_ic_with_property_on_proto), c"InterceptorLoadICWithPropertyOnProto".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_property_on_proto() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO.p().construct(
        Some(test_interceptor_load_ic_with_property_on_proto),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICWithPropertyOnProto".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO.p());
}

pub unsafe fn test_interceptor_load_ic_undefined() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  result = (o.y == undefined) ? 239 : 42;}".p(),
        239,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_UNDEFINED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_undefined() {
    REGISTER_INTERCEPTOR_LOAD_IC_UNDEFINED
        .p()
        .construct(Some(test_interceptor_load_ic_undefined), c"InterceptorLoadICUndefined".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_UNDEFINED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_undefined() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_UNDEFINED.p().construct(
        Some(test_interceptor_load_ic_undefined),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICUndefined".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_UNDEFINED.p());
}

pub unsafe fn test_interceptor_load_ic_with_override() {
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"fst = new Object();  fst.__proto__ = o;snd = new Object();  snd.__proto__ = fst;var result1 = 0;for (var i = 0; i < 1000;  i++) {  result1 = snd.x;}fst.x = 239;var result = 0;for (var i = 0; i < 1000; i++) {  result = snd.x;}result + result1".p(), 239 + 42);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_override() {
    REGISTER_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE
        .p()
        .construct(Some(test_interceptor_load_ic_with_override), c"InterceptorLoadICWithOverride".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_override() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE.p().construct(
        Some(test_interceptor_load_ic_with_override),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICWithOverride".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE.p());
}

/// Test the case when we stored field into
/// a stub, but interceptor produced value on its own.
pub unsafe fn test_interceptor_load_ic_field_not_needed() {
    // Now it should be ICed and keep a reference to x defined on proto
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"proto = new Object();o.__proto__ = proto;proto.x = 239;for (var i = 0; i < 1000; i++) {  o.x;}var result = 0;for (var i = 0; i < 1000; i++) {  result += o.x;}result;".p(), 42 * 1000);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_field_not_needed() {
    REGISTER_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED
        .p()
        .construct(Some(test_interceptor_load_ic_field_not_needed), c"InterceptorLoadICFieldNotNeeded".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_field_not_needed() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED.p().construct(
        Some(test_interceptor_load_ic_field_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICFieldNotNeeded".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED.p());
}

/// Test the case when we stored field into
/// a stub, but it got invalidated later on.
pub unsafe fn test_interceptor_load_ic_invalidated_field() {
    // Now it should be ICed and keep a reference to y defined on proto2
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = 239;for (var i = 0; i < 1000; i++) {  o.y;}proto1.y = 42;var result = 0;for (var i = 0; i < 1000; i++) {  result += o.y;}result;".p(), 42 * 1000);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_field() {
    REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD
        .p()
        .construct(Some(test_interceptor_load_ic_invalidated_field), c"InterceptorLoadICInvalidatedField".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_field() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD.p().construct(
        Some(test_interceptor_load_ic_invalidated_field),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICInvalidatedField".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD.p());
}

pub static INTERCEPTOR_LOAD_NOT_HANDLED_CALLS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_load_not_handled(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    *INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p().m() = (*INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn interceptor_load_not_handled_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_not_handled(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Test how post-interceptor lookups are done in the non-cacheable
/// case: the interceptor should not be invoked during this lookup.
pub unsafe fn test_interceptor_load_ic_post_interceptor() {
    *INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p().m() = 0;
    check_interceptor_load_ic(Some(interceptor_load_not_handled_plain), c"receiver = new Object();receiver.__proto__ = o;proto = new Object();/* Make proto a slow-case object. */for (var i = 0; i < 1000; i++) {  proto[\"xxxxxxxx\" + i] = [];}proto.x = 17;o.__proto__ = proto;var result = 0;for (var i = 0; i < 1000; i++) {  result += receiver.x;}result;".p(), 17 * 1000);
    check_eq!(1000, *INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p(), c"1000 == interceptor_load_not_handled_calls");
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_post_interceptor() {
    REGISTER_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR
        .p()
        .construct(Some(test_interceptor_load_ic_post_interceptor), c"InterceptorLoadICPostInterceptor".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_post_interceptor() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_ic_post_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICPostInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR.p());
}

/// Test the case when we stored field into
/// a stub, but it got invalidated later on due to override on
/// global object which is between interceptor and fields' holders.
pub unsafe fn test_interceptor_load_ic_invalidated_field_via_global() {
    // set a global to be a proto of o.
    // Now it should be ICed and keep a reference to y defined on
    // field_holder.
    // Assign on a global.
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"o.__proto__ = this;this.__proto__.y = 239;for (var i = 0; i < 10; i++) {  if (o.y != 239) throw 'oops: ' + o.y;}this.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result;".p(), 42 * 10);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_field_via_global() {
    REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL.p().construct(
        Some(test_interceptor_load_ic_invalidated_field_via_global),
        c"InterceptorLoadICInvalidatedFieldViaGlobal".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_field_via_global() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL.p().construct(
        Some(test_interceptor_load_ic_invalidated_field_via_global),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICInvalidatedFieldViaGlobal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL.p());
}

pub unsafe fn set_on_holder(name: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {
    Ptr::to(&mut info.holder().create_data_property(info.get_isolate().get_current_context(), name, value))
        .from_just_move();
}

pub unsafe fn set_on_holder_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    set_on_holder(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn test_interceptor_load_ic_with_callback_on_holder() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    templ.set_native_data_property(
        Local::from_local(v8_str(c"y".p())),
        Some(return239_callback_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Check the case when receiver and interceptor's holder
    // are the same objects.
    let mut value = compile_run_str(c"var result = 0;for (var i = 0; i < 7; i++) {  result = o.y;}".p());
    check_eq!(
        239,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 == value->Int32Value(context.local()).FromJust()"
    );
    // Check the case when interceptor's holder is in proto chain
    // of receiver.
    value = compile_run_str(c"r = { __proto__: o };var result = 0;for (var i = 0; i < 7; i++) {  result = r.y;}".p());
    check_eq!(
        239,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_callback_on_holder() {
    REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER.p().construct(
        Some(test_interceptor_load_ic_with_callback_on_holder),
        c"InterceptorLoadICWithCallbackOnHolder".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_callback_on_holder() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER.p().construct(
        Some(test_interceptor_load_ic_with_callback_on_holder),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICWithCallbackOnHolder".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER.p());
}

pub unsafe fn test_interceptor_load_ic_with_callback_on_proto() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let templ_p = ObjectTemplate::make(isolate, Local::new());
    templ_p.set_native_data_property(
        Local::from_local(v8_str(c"y".p())),
        Some(return239_callback_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"p".p())),
        Local::from_local_object(Ptr::to(&mut templ_p.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Check the case when receiver and interceptor's holder
    // are the same objects.
    let mut value =
        compile_run_str(c"o.__proto__ = p;var result = 0;for (var i = 0; i < 7; i++) {  result = o.x + o.y;}".p());
    check_eq!(
        239 + 42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
    // Check the case when interceptor's holder is in proto chain
    // of receiver.
    value =
        compile_run_str(c"r = { __proto__: o };var result = 0;for (var i = 0; i < 7; i++) {  result = r.x + r.y;}".p());
    check_eq!(
        239 + 42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_callback_on_proto() {
    REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO
        .p()
        .construct(Some(test_interceptor_load_ic_with_callback_on_proto), c"InterceptorLoadICWithCallbackOnProto".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_callback_on_proto() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO.p().construct(
        Some(test_interceptor_load_ic_with_callback_on_proto),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICWithCallbackOnProto".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO.p());
}

pub unsafe fn test_interceptor_load_ic_for_callback_with_override() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    templ.set_native_data_property(
        Local::from_local(v8_str(c"y".p())),
        Some(return239_callback_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let value = compile_run_str(c"fst = new Object();  fst.__proto__ = o;snd = new Object();  snd.__proto__ = fst;var result1 = 0;for (var i = 0; i < 7;  i++) {  result1 = snd.x;}fst.x = 239;var result = 0;for (var i = 0; i < 7; i++) {  result = snd.x;}result + result1".p());
    check_eq!(
        239 + 42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_for_callback_with_override() {
    REGISTER_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE.p().construct(
        Some(test_interceptor_load_ic_for_callback_with_override),
        c"InterceptorLoadICForCallbackWithOverride".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_for_callback_with_override() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE.p().construct(
        Some(test_interceptor_load_ic_for_callback_with_override),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICForCallbackWithOverride".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE.p());
}

/// Test the case when we stored callback into
/// a stub, but interceptor produced value on its own.
pub unsafe fn test_interceptor_load_ic_callback_not_needed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let templ_p = ObjectTemplate::make(isolate, Local::new());
    templ_p.set_native_data_property(
        Local::from_local(v8_str(c"y".p())),
        Some(return239_callback_plain),
        None,
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"p".p())),
        Local::from_local_object(Ptr::to(&mut templ_p.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Now it should be ICed and keep a reference to x defined on p
    let value = compile_run_str(c"o.__proto__ = p;for (var i = 0; i < 7; i++) {  o.x;}var result = 0;for (var i = 0; i < 7; i++) {  result += o.x;}result".p());
    check_eq!(
        42 * 7,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_callback_not_needed() {
    REGISTER_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED
        .p()
        .construct(Some(test_interceptor_load_ic_callback_not_needed), c"InterceptorLoadICCallbackNotNeeded".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_callback_not_needed() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED.p().construct(
        Some(test_interceptor_load_ic_callback_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICCallbackNotNeeded".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED.p());
}

/// Test the case when we stored callback into
/// a stub, but it got invalidated later on.
pub unsafe fn test_interceptor_load_ic_invalidated_callback() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let templ_p = ObjectTemplate::make(isolate, Local::new());
    templ_p.set_native_data_property(
        Local::from_local(v8_str(c"y".p())),
        Some(return239_callback_plain),
        Some(set_on_holder_plain),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"p".p())),
        Local::from_local_object(Ptr::to(&mut templ_p.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Now it should be ICed and keep a reference to y defined on p
    let value = compile_run_str(c"inbetween = new Object();o.__proto__ = inbetween;inbetween.__proto__ = p;for (var i = 0; i < 10; i++) {  o.y;}inbetween.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result".p());
    check_eq!(
        42 * 10,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 * 10 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_callback() {
    REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK
        .p()
        .construct(Some(test_interceptor_load_ic_invalidated_callback), c"InterceptorLoadICInvalidatedCallback".p());
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_callback() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK.p().construct(
        Some(test_interceptor_load_ic_invalidated_callback),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICInvalidatedCallback".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK.p());
}

/// Test the case when we stored callback into
/// a stub, but it got invalidated later on due to override on
/// global object which is between interceptor and callbacks' holders.
pub unsafe fn test_interceptor_load_ic_invalidated_callback_via_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let templ_p = ObjectTemplate::make(isolate, Local::new());
    templ_p.set_native_data_property(
        Local::from_local(v8_str(c"y".p())),
        Some(return239_callback_plain),
        Some(set_on_holder_plain),
        Local::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"p".p())),
        Local::from_local_object(Ptr::to(&mut templ_p.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Now it should be ICed and keep a reference to y defined on p
    let value = compile_run_str(c"o.__proto__ = this;this.__proto__ = p;for (var i = 0; i < 10; i++) {  if (o.y != 239) throw 'oops: ' + o.y;}this.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result".p());
    check_eq!(
        42 * 10,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 * 10 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_callback_via_global() {
    REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL.p().construct(
        Some(test_interceptor_load_ic_invalidated_callback_via_global),
        c"InterceptorLoadICInvalidatedCallbackViaGlobal".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_callback_via_global() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL.p().construct(
        Some(test_interceptor_load_ic_invalidated_callback_via_global),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICInvalidatedCallbackViaGlobal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL.p());
}

/// Test load of a non-existing global when a global object has an interceptor.
pub unsafe fn interceptor_load_global_ic_global_with_interceptor(masking: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::make(isolate, Local::new());
    let mut config = NamedPropertyHandlerConfiguration::new(
        Some(empty_interceptor_getter_plain),
        Some(empty_interceptor_setter_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    if !masking {
        config.flags = property_handler_flags::NON_MASKING;
    }
    templ_global.set_handler(config.p());
    rt::object!(context = LocalContext::construct(Ptr::null(), templ_global, Local::new()));
    let global_proxy = Utils::open_direct_handle::<_, JSReceiver, Handle_2<JSReceiver>>(context.arrow().global());
    check!(is_js_global_proxy_heap_object(global_proxy.deref().base), c"IsJSGlobalProxy(*global_proxy)");
    let global = <DirectHandle<JSGlobalObject>>::with_object(
        cast::<JSGlobalObject, JSPrototype, _, Tagged<JSGlobalObject>>(global_proxy.map().prototype()),
        CcTest::i_isolate(),
    );
    check!(global.map().has_named_interceptor(), c"global->map()->has_named_interceptor()");
    let mut value = compile_run_str(c"var f = function() {   try {    x1;  } catch(e) {  }  return typeof x1 === 'undefined';};for (var i = 0; i < 10; i++) {  f();};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    value = compile_run_str(c"var f = function() {   try {    x2;    return false;  } catch(e) {    return true;  }};for (var i = 0; i < 10; i++) {  f();};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    value = compile_run_str(c"var f = function() {   try {    typeof(x3);    return true;  } catch(e) {    return false;  }};for (var i = 0; i < 10; i++) {  f();};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
}

pub unsafe fn test_interceptor_load_global_ic_global_with_non_masking_interceptor() {
    let masking = false;
    interceptor_load_global_ic_global_with_interceptor(masking);
}

pub static REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_global_ic_global_with_non_masking_interceptor() {
    REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_global_ic_global_with_non_masking_interceptor),
        c"InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_global_ic_global_with_non_masking_interceptor() {
    REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_global_ic_global_with_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p());
}

pub unsafe fn test_interceptor_load_global_ic_global_with_masking_interceptor() {
    let masking = true;
    interceptor_load_global_ic_global_with_interceptor(masking);
}

pub static REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_global_ic_global_with_masking_interceptor() {
    REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_global_ic_global_with_masking_interceptor),
        c"InterceptorLoadGlobalICGlobalWithMaskingInterceptor".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_global_ic_global_with_masking_interceptor() {
    REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_global_ic_global_with_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadGlobalICGlobalWithMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p());
}

/// Test load of a non-existing global through prototype chain when a global
/// object has an interceptor.
pub unsafe fn interceptor_load_ic_global_with_interceptor(masking: bool) {
    V8_FLAGS.allow_natives_syntax.set(true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::make(isolate, Local::new());
    let mut config = NamedPropertyHandlerConfiguration::new(
        Some(generic_interceptor_getter_plain),
        Some(generic_interceptor_setter_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    if !masking {
        config.flags = property_handler_flags::NON_MASKING;
    }
    templ_global.set_handler(config.p());
    rt::object!(context = LocalContext::construct(Ptr::null(), templ_global, Local::new()));
    let global_proxy = Utils::open_direct_handle::<_, JSReceiver, Handle_2<JSReceiver>>(context.arrow().global());
    check!(is_js_global_proxy_heap_object(global_proxy.deref().base), c"IsJSGlobalProxy(*global_proxy)");
    let global = <DirectHandle<JSGlobalObject>>::with_object(
        cast::<JSGlobalObject, JSPrototype, _, Tagged<JSGlobalObject>>(global_proxy.map().prototype()),
        CcTest::i_isolate(),
    );
    check!(global.map().has_named_interceptor(), c"global->map()->has_named_interceptor()");
    expect_int32(c"(function() {  var f = function(obj) {     return obj.$foo;  };  this._str_$foo = 42;  var obj = { __proto__: this };  for (var i = 0; i < 1500; i++) obj['p' + i] = 0;  /* Ensure that |obj| is in dictionary mode. */  if (%HasFastProperties(obj)) return -1;  for (var i = 0; i < 3; i++) {    f(obj);  };  return f(obj);})();".p(), 42);
}

pub unsafe fn test_interceptor_load_ic_global_with_non_masking_interceptor() {
    let masking = false;
    interceptor_load_ic_global_with_interceptor(masking);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_global_with_non_masking_interceptor() {
    REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_ic_global_with_non_masking_interceptor),
        c"InterceptorLoadICGlobalWithNonMaskingInterceptor".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_global_with_non_masking_interceptor() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_ic_global_with_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICGlobalWithNonMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p());
}

pub unsafe fn test_interceptor_load_ic_global_with_masking_interceptor() {
    let masking = true;
    interceptor_load_ic_global_with_interceptor(masking);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_global_with_masking_interceptor() {
    REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_ic_global_with_masking_interceptor),
        c"InterceptorLoadICGlobalWithMaskingInterceptor".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_global_with_masking_interceptor() {
    REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p().construct(
        Some(test_interceptor_load_ic_global_with_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorLoadICGlobalWithMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p());
}

pub unsafe fn interceptor_load_ic_getter0(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Ptr::to(&mut v8_str(c"x".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(name)))
            .from_just_move(),
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_i32(0);
    Intercepted::Yes
}

pub unsafe fn interceptor_load_ic_getter0_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_ic_getter0(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_interceptor_returning_zero() {
    check_interceptor_load_ic(Some(interceptor_load_ic_getter0_plain), c"o.x == undefined ? 1 : 0".p(), 0);
}

pub static REGISTER_INTERCEPTOR_RETURNING_ZERO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_returning_zero() {
    REGISTER_INTERCEPTOR_RETURNING_ZERO
        .p()
        .construct(Some(test_interceptor_returning_zero), c"InterceptorReturningZero".p());
}

pub static REGISTER_TEST_INTERCEPTOR_RETURNING_ZERO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_returning_zero() {
    REGISTER_TEST_INTERCEPTOR_RETURNING_ZERO.p().construct(
        Some(test_interceptor_returning_zero),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorReturningZero".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_RETURNING_ZERO.p());
}

pub unsafe fn has_ic_query<TKey: Copy, const ATTRIBUTE: u32>(
    name: TKey,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    if ATTRIBUTE != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_i32(ATTRIBUTE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn has_ic_query_plain_u32_absent(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<_, { ABSENT }>(p0, Ptr::new(p1)) as u32
}

pub unsafe fn has_ic_query_plain_u32_none(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<_, { property_details::NONE }>(p0, Ptr::new(p1)) as u32
}

pub unsafe fn has_ic_query_plain_name_absent(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<Local<Name>, { ABSENT }>(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn has_ic_query_plain_name_none(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<Local<Name>, { property_details::NONE }>(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn has_ic_query_toggle<TKey: Copy>(name: TKey, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted
where
    TKey: IsAbsent,
{
    *<TKey as IsAbsent>::value().p().m() = !*<TKey as IsAbsent>::value().p();
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    if !*<TKey as IsAbsent>::value().p() {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn has_ic_query_toggle_plain_u32(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_toggle(p0, Ptr::new(p1)) as u32
}

pub unsafe fn has_ic_query_toggle_plain_name(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_toggle::<Local<Name>>(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub trait IsAbsent: Sized {
    unsafe fn value() -> &'static rt::Global<bool>;
}

pub static IS_ABSENT_U32: rt::Global<bool> = rt::Global::new(false);

pub static IS_ABSENT_NAME: rt::Global<bool> = rt::Global::new(false);

rt::forward!(u32 as IsAbsent: value() -> &'static rt::Global<bool> = &IS_ABSENT_U32);
rt::forward!(Local<Name> as IsAbsent: value() -> &'static rt::Global<bool> = &IS_ABSENT_NAME);

pub unsafe fn has_ic_query_side_effect<const ATTRIBUTE: u32>(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    if ATTRIBUTE != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
    }
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    compile_run_str(c"interceptor_query_side_effect()".p());
    if ATTRIBUTE != ABSENT {
        Ptr::to(&mut info.get_return_value()).set_i32(ATTRIBUTE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn has_ic_query_side_effect_plain_absent(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_side_effect::<{ ABSENT }>(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn has_ic_query_side_effect_plain_none(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_side_effect::<{ property_details::NONE }>(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub static NAMED_QUERY_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn named_query_callback(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    *NAMED_QUERY_COUNTER.p().m() = (*NAMED_QUERY_COUNTER.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn named_query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    named_query_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_interceptor_has_ic() {
    *NAMED_QUERY_COUNTER.p().m() = 0;
    check_interceptor_ic(
        None,
        Some(named_query_callback_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  'x' in o;}".p(),
        optional_2::from_value(0),
    );
    check_eq!(1000, *NAMED_QUERY_COUNTER.p(), c"1000 == named_query_counter");
}

pub static REGISTER_INTERCEPTOR_HAS_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic() {
    REGISTER_INTERCEPTOR_HAS_IC.p().construct(Some(test_interceptor_has_ic), c"InterceptorHasIC".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic() {
    REGISTER_TEST_INTERCEPTOR_HAS_IC.p().construct(
        Some(test_interceptor_has_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC.p());
}

pub unsafe fn test_interceptor_has_ic_query_absent() {
    check_interceptor_ic(
        None,
        Some(has_ic_query_plain_name_absent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".p(),
        optional_2::from_value(0),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_absent() {
    REGISTER_INTERCEPTOR_HAS_IC_QUERY_ABSENT
        .p()
        .construct(Some(test_interceptor_has_ic_query_absent), c"InterceptorHasICQueryAbsent".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_absent() {
    REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p().construct(
        Some(test_interceptor_has_ic_query_absent),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasICQueryAbsent".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p());
}

pub unsafe fn test_interceptor_has_ic_query_none() {
    check_interceptor_ic(
        None,
        Some(has_ic_query_plain_name_none),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".p(),
        optional_2::from_value(1000),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_none() {
    REGISTER_INTERCEPTOR_HAS_IC_QUERY_NONE
        .p()
        .construct(Some(test_interceptor_has_ic_query_none), c"InterceptorHasICQueryNone".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_none() {
    REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_NONE.p().construct(
        Some(test_interceptor_has_ic_query_none),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasICQueryNone".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_NONE.p());
}

pub unsafe fn test_interceptor_has_ic_getter() {
    check_interceptor_ic(
        Some(interceptor_load_ic_getter_plain),
        None,
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".p(),
        optional_2::from_value(1000),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_getter() {
    REGISTER_INTERCEPTOR_HAS_IC_GETTER
        .p()
        .construct(Some(test_interceptor_has_ic_getter), c"InterceptorHasICGetter".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_getter() {
    REGISTER_TEST_INTERCEPTOR_HAS_IC_GETTER.p().construct(
        Some(test_interceptor_has_ic_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasICGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_GETTER.p());
}

pub unsafe fn test_interceptor_has_ic_query_getter() {
    check_interceptor_ic(
        Some(interceptor_load_ic_getter_plain),
        Some(has_ic_query_plain_name_absent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".p(),
        optional_2::from_value(0),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_getter() {
    REGISTER_INTERCEPTOR_HAS_IC_QUERY_GETTER
        .p()
        .construct(Some(test_interceptor_has_ic_query_getter), c"InterceptorHasICQueryGetter".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_getter() {
    REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_GETTER.p().construct(
        Some(test_interceptor_has_ic_query_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasICQueryGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_GETTER.p());
}

pub unsafe fn test_interceptor_has_ic_query_toggle() {
    check_interceptor_ic(
        Some(interceptor_load_ic_getter_plain),
        Some(has_ic_query_toggle_plain_name),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".p(),
        optional_2::from_value(500),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_toggle() {
    REGISTER_INTERCEPTOR_HAS_IC_QUERY_TOGGLE
        .p()
        .construct(Some(test_interceptor_has_ic_query_toggle), c"InterceptorHasICQueryToggle".p());
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_toggle() {
    REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p().construct(
        Some(test_interceptor_has_ic_query_toggle),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorHasICQueryToggle".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p());
}

pub unsafe fn test_interceptor_store_ic_with_side_effectful_callbacks1() {
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_side_effect_plain_none), c"let r;let inside_side_effect = false;let interceptor_query_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.x = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.x = i;}".p(), optional_2::from_value(19));
}

pub static REGISTER_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_store_ic_with_side_effectful_callbacks1() {
    REGISTER_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p().construct(
        Some(test_interceptor_store_ic_with_side_effectful_callbacks1),
        c"InterceptorStoreICWithSideEffectfulCallbacks1".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_store_ic_with_side_effectful_callbacks1() {
    REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p().construct(
        Some(test_interceptor_store_ic_with_side_effectful_callbacks1),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorStoreICWithSideEffectfulCallbacks1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p());
}

pub unsafe fn test_crash_interceptor_store_ic_with_side_effectful_callbacks1() {
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_side_effect_plain_absent), c"let r;let inside_side_effect = false;let interceptor_query_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.x = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.x = i;}".p(), optional_2::from_value(19));
}

pub static REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_crash_interceptor_store_ic_with_side_effectful_callbacks1() {
    REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p().construct(
        Some(test_crash_interceptor_store_ic_with_side_effectful_callbacks1),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Crash_InterceptorStoreICWithSideEffectfulCallbacks1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p());
}

pub unsafe fn test_crash_interceptor_store_ic_with_side_effectful_callbacks2() {
    check_interceptor_ic(Some(interceptor_load_xic_getter_with_side_effects_plain), /* query callback is not provided */ None, c"let r;let inside_side_effect = false;let interceptor_getter_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.y = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.y = i;}".p(), optional_2::from_value(19));
}

pub static REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS2: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_crash_interceptor_store_ic_with_side_effectful_callbacks2() {
    REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS2.p().construct(
        Some(test_crash_interceptor_store_ic_with_side_effectful_callbacks2),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Crash_InterceptorStoreICWithSideEffectfulCallbacks2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS2.p());
}

pub unsafe fn test_interceptor_define_ic_with_side_effectful_callbacks() {
    // Accept the request.
    check_interceptor_ic_fn(Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain), Some(empty_interceptor_query_plain), Some(empty_interceptor_definer_with_side_effect_plain), property_handler_flags::NON_MASKING, c"let inside_side_effect = false;let interceptor_definer_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    o.y = 153;    inside_side_effect = false;  }  return true;};class Base {  constructor(arg) {    return arg;  }}class ClassWithField extends Base {  y = (() => {    return 42;  })();  constructor(arg) {    super(arg);  }}new ClassWithField(o);o.y".p(), optional_2::from_value(153));
}

pub static REGISTER_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_define_ic_with_side_effectful_callbacks() {
    REGISTER_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p().construct(
        Some(test_interceptor_define_ic_with_side_effectful_callbacks),
        c"InterceptorDefineICWithSideEffectfulCallbacks".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_define_ic_with_side_effectful_callbacks() {
    REGISTER_TEST_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p().construct(
        Some(test_interceptor_define_ic_with_side_effectful_callbacks),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorDefineICWithSideEffectfulCallbacks".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p());
}

pub unsafe fn test_crash_interceptor_define_ic_with_side_effectful_callbacks() {
    // Decline the request.
    check_interceptor_ic_fn(Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain), Some(empty_interceptor_query_plain), Some(empty_interceptor_definer_with_side_effect_plain), property_handler_flags::NON_MASKING, c"let inside_side_effect = false;let interceptor_definer_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    o.y = 153;    inside_side_effect = false;  }  return null;};class Base {  constructor(arg) {    return arg;  }}class ClassWithField extends Base {  y = (() => {    return 42;  })();  constructor(arg) {    super(arg);  }}new ClassWithField(o);o.y".p(), optional_2::from_value(42));
}

pub static REGISTER_TEST_CRASH_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_crash_interceptor_define_ic_with_side_effectful_callbacks() {
    REGISTER_TEST_CRASH_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p().construct(
        Some(test_crash_interceptor_define_ic_with_side_effectful_callbacks),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Crash_InterceptorDefineICWithSideEffectfulCallbacks".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p());
}

pub unsafe fn interceptor_store_ic_setter(
    key: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let context = info.get_isolate().get_current_context();
    check!(
        Ptr::to(&mut v8_str(c"x".p()).equals(context, Local::from_local_name(key))).from_just_move(),
        c"v8_str(\"x\")->Equals(context, key).FromJust()"
    );
    check_eq!(
        42,
        Ptr::to(&mut value.int32_value(context)).from_just_move(),
        c"42 == value->Int32Value(context).FromJust()"
    );
    Intercepted::Yes
}

pub unsafe fn interceptor_store_ic_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    interceptor_store_ic_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

/// This test should hit the store IC for the interceptor case.
pub unsafe fn test_interceptor_store_ic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_ic_getter_plain),
        Some(interceptor_store_ic_setter_plain),
        None,
        None,
        None,
        Local::from_local(v8_str(c"data".p())),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"for (var i = 0; i < 1000; i++) {  o.x = 42;}".p());
}

pub static REGISTER_INTERCEPTOR_STORE_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_store_ic() {
    REGISTER_INTERCEPTOR_STORE_IC.p().construct(Some(test_interceptor_store_ic), c"InterceptorStoreIC".p());
}

pub static REGISTER_TEST_INTERCEPTOR_STORE_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_store_ic() {
    REGISTER_TEST_INTERCEPTOR_STORE_IC.p().construct(
        Some(test_interceptor_store_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorStoreIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_STORE_IC.p());
}

pub unsafe fn test_interceptor_store_ic_with_no_setter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let value = compile_run_str(c"for (var i = 0; i < 1000; i++) {  o.y = 239;}42 + o.y".p());
    check_eq!(
        239 + 42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_STORE_IC_WITH_NO_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_store_ic_with_no_setter() {
    REGISTER_INTERCEPTOR_STORE_IC_WITH_NO_SETTER
        .p()
        .construct(Some(test_interceptor_store_ic_with_no_setter), c"InterceptorStoreICWithNoSetter".p());
}

pub static REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_NO_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_store_ic_with_no_setter() {
    REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_NO_SETTER.p().construct(
        Some(test_interceptor_store_ic_with_no_setter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorStoreICWithNoSetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_NO_SETTER.p());
}

pub unsafe fn test_empty_interceptor_does_not_shadow_read_only_property() {
    // Interceptor should not shadow readonly property 'x' on the prototype, and
    // attempt to store to 'x' must throw.
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_plain_name_absent), c"'use strict';let p = {};Object.defineProperty(p, 'x',                       {value: 153, writable: false});o.__proto__ = p;let result = 0;let r;for (var i = 0; i < 20; i++) {  r = { __proto__: o };  try {    r.x = i;  } catch (e) {    result++;  }}result".p(), optional_2::from_value(20));
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_read_only_property() {
    REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY.p().construct(
        Some(test_empty_interceptor_does_not_shadow_read_only_property),
        c"EmptyInterceptorDoesNotShadowReadOnlyProperty".p(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_read_only_property() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY.p().construct(
        Some(test_empty_interceptor_does_not_shadow_read_only_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorDoesNotShadowReadOnlyProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY.p());
}

pub unsafe fn test_interceptor_shadows_read_only_property() {
    // Interceptor claims that it has a writable property 'x', so the existence
    // of the readonly property 'x' on the prototype should not cause exceptions.
    check_interceptor_ic(Some(interceptor_load_xic_getter_plain), /* query callback */ None, c"'use strict';let p = {};Object.defineProperty(p, 'x',                       {value: 153, writable: false});o.__proto__ = p;let result = 0;let r;for (var i = 0; i < 20; i++) {  r = { __proto__: o };  try {    r.x = i;    result++;  } catch (e) {}}result".p(), optional_2::from_value(20));
}

pub static REGISTER_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_shadows_read_only_property() {
    REGISTER_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY
        .p()
        .construct(Some(test_interceptor_shadows_read_only_property), c"InterceptorShadowsReadOnlyProperty".p());
}

pub static REGISTER_TEST_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_shadows_read_only_property() {
    REGISTER_TEST_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY.p().construct(
        Some(test_interceptor_shadows_read_only_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorShadowsReadOnlyProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY.p());
}

pub unsafe fn test_empty_interceptor_does_not_shadow_accessors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    child.inherit(parent);
    add_accessor(
        isolate,
        parent,
        Local::from_local(v8_str(c"age".p())),
        Some(simple_getter_callback_plain),
        Some(simple_setter_callback_plain),
    );
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var child = new Child;child.age = 10;".p());
    expect_boolean(c"child.hasOwnProperty('age')".p(), false);
    expect_int32(c"child.age".p(), 10);
    expect_int32(c"child.accessor_age".p(), 10);
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_accessors() {
    REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS.p().construct(
        Some(test_empty_interceptor_does_not_shadow_accessors),
        c"EmptyInterceptorDoesNotShadowAccessors".p(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_accessors() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS.p().construct(
        Some(test_empty_interceptor_does_not_shadow_accessors),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorDoesNotShadowAccessors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS.p());
}

pub unsafe fn test_empty_interceptor_vs_store_global_ics() {
    // In sloppy mode storing to global must succeed.
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_plain_name_absent), c"globalThis.__proto__ = o;let result = 0;for (var i = 0; i < 20; i++) {  try {    x = i;    result++;  } catch (e) {}}result + x".p(), optional_2::from_value(20 + 19));
    // In strict mode storing to global must throw.
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_plain_name_absent), c"'use strict';globalThis.__proto__ = o;let result = 0;for (var i = 0; i < 20; i++) {  try {    x = i;  } catch (e) {    result++;  }}result + (typeof(x) === 'undefined' ? 100 : 0)".p(), optional_2::from_value(120));
}

pub static REGISTER_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_vs_store_global_ics() {
    REGISTER_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS
        .p()
        .construct(Some(test_empty_interceptor_vs_store_global_ics), c"EmptyInterceptorVsStoreGlobalICs".p());
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_vs_store_global_ics() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS.p().construct(
        Some(test_empty_interceptor_vs_store_global_ics),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorVsStoreGlobalICs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS.p());
}

pub unsafe fn check_global_interceptor_ic(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    flags: PropertyHandlerFlags,
    source: Ptr<i8>,
    expected: optional_2<i32>,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::make(isolate, Local::new());
    // deleter
    // enumerator
    // definer
    // descriptor
    let config = NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
        getter,
        setter,
        query,
        None,
        None,
        None,
        None,
        Local::new(),
        flags,
    );
    templ_global.set_handler(config.p());
    rt::object!(context = LocalContext::construct(Ptr::null(), templ_global, Local::new()));
    let global_proxy = Utils::open_direct_handle::<_, JSReceiver, Handle_2<JSReceiver>>(context.arrow().global());
    check!(is_js_global_proxy_heap_object(global_proxy.deref().base), c"IsJSGlobalProxy(*global_proxy)");
    let global = <DirectHandle<JSGlobalObject>>::with_object(
        cast::<JSGlobalObject, JSPrototype, _, Tagged<JSGlobalObject>>(global_proxy.map().prototype()),
        CcTest::i_isolate(),
    );
    check!(global.map().has_named_interceptor(), c"global->map()->has_named_interceptor()");
    let value = compile_run_str(source);
    if expected.to_bool() {
        check_eq!(
            *expected.deref_mut(),
            Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
            c"*expected == value->Int32Value(context.local()).FromJust()"
        );
    } else {
        check!(value.base.is_empty(), c"value.IsEmpty()");
    }
}

pub unsafe fn store_global_ic_with_global_interceptor(masking: bool) {
    let mut flags = property_handler_flags::NONE;
    if !masking {
        flags = property_handler_flags::NON_MASKING;
    }
    // In sloppy mode storing to global must succeed.
    //
    //
    //
    //
    //
    check_global_interceptor_ic(Some(generic_interceptor_getter_plain), Some(generic_interceptor_setter_plain), Some(generic_interceptor_query_plain), flags, c"\n        // Make interceptor behave like it has a read-only property \"$y\".\n        Object.defineProperty(globalThis, '_str_$y',\n                              {value: 153, writable: false});\n\n        let result = 0;\n\n        result += (typeof($x) === 'undefined' ? 0 : 10000);\n        result += ($y === 153                 ? 0 : 10000);\n\n        for (var i = 0; i < 20; i++) {\n          try {\n            $x = i;  // not intercepted, absent variable\n            result++;\n          } catch (e) {\n          }\n        }\n        for (var i = 0; i < 20; i++) {\n          try {\n            $y = i;  // intercepted, read only property\n            result++;\n          } catch (e) {\n          }\n        }\n\n        // Check contextual stores succeeded.\n        result += ($x === 19  ? 0 : 100);\n        result += ($y === 153 ? 0 : 1000);\n\n        result\n      ".p(), optional_2::from_value(40));
    // In strict mode storing to global must throw.
    //
    //
    //
    //
    check_global_interceptor_ic(Some(generic_interceptor_getter_plain), Some(generic_interceptor_setter_plain), Some(generic_interceptor_query_plain), flags, c"\n        'use strict';\n\n        // Make interceptor behave like it has a read-only property \"$y\".\n        Object.defineProperty(globalThis, '_str_$y',\n                              {value: 153, writable: false});\n\n        let result = 0;\n\n        result += (typeof($x) === 'undefined' ? 0 : 10000);\n        result += ($y === 153                 ? 0 : 10000);\n\n        for (var i = 0; i < 20; i++) {\n          try {\n            $x = i;  // not intercepted, absent variable\n          } catch (e) {\n            result++;\n          }\n        }\n        for (var i = 0; i < 20; i++) {\n          try {\n            $y = i;  // intercepted, read only property\n          } catch (e) {\n            result++;\n          }\n        }\n\n        // Check contextual stores did not happen.\n        result += (typeof($x) === 'undefined' ? 0 : 100);\n        result += ($y === 153                 ? 0 : 1000);\n\n        result\n      ".p(), optional_2::from_value(40));
}

/// Checks correctness of global objects with interceptor vs contextual stores.
pub unsafe fn test_store_global_ic_with_global_non_masking_interceptor() {
    let masking = false;
    store_global_ic_with_global_interceptor(masking);
}

pub static REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_store_global_ic_with_global_non_masking_interceptor() {
    REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_store_global_ic_with_global_non_masking_interceptor),
        c"StoreGlobalICWithGlobalNonMaskingInterceptor".p(),
    );
}

pub static REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_store_global_ic_with_global_non_masking_interceptor() {
    REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR.p().construct(
        Some(test_store_global_ic_with_global_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"StoreGlobalICWithGlobalNonMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR.p());
}

pub unsafe fn test_store_global_ic_with_global_masking_interceptor() {
    let masking = true;
    store_global_ic_with_global_interceptor(masking);
}

pub static REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_store_global_ic_with_global_masking_interceptor() {
    REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR.p().construct(
        Some(test_store_global_ic_with_global_masking_interceptor),
        c"StoreGlobalICWithGlobalMaskingInterceptor".p(),
    );
}

pub static REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_store_global_ic_with_global_masking_interceptor() {
    REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR.p().construct(
        Some(test_store_global_ic_with_global_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"StoreGlobalICWithGlobalMaskingInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR.p());
}

pub unsafe fn test_legacy_interceptor_does_not_see_symbols() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    let age = Symbol::make(isolate, v8_str(c"age".p()));
    child.inherit(parent);
    add_accessor(
        isolate,
        parent,
        Local::from_local_symbol(age),
        Some(symbol_getter_callback_plain),
        Some(symbol_setter_callback_plain),
    );
    add_string_only_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"age".p())),
        Local::from_local_symbol(age),
    ))
    .from_just_move();
    compile_run_str(c"var child = new Child;child[age] = 10;".p());
    expect_int32(c"child[age]".p(), 10);
    expect_boolean(c"child.hasOwnProperty('age')".p(), false);
    expect_boolean(c"child.hasOwnProperty('accessor_age')".p(), true);
}

pub static REGISTER_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_legacy_interceptor_does_not_see_symbols() {
    REGISTER_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS
        .p()
        .construct(Some(test_legacy_interceptor_does_not_see_symbols), c"LegacyInterceptorDoesNotSeeSymbols".p());
}

pub static REGISTER_TEST_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_legacy_interceptor_does_not_see_symbols() {
    REGISTER_TEST_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS.p().construct(
        Some(test_legacy_interceptor_does_not_see_symbols),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"LegacyInterceptorDoesNotSeeSymbols".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS.p());
}

pub unsafe fn test_generic_interceptor_does_see_symbols() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    let age = Symbol::make(isolate, v8_str(c"age".p()));
    let anon = Symbol::make(isolate, Local::new());
    child.inherit(parent);
    add_accessor(
        isolate,
        parent,
        Local::from_local_symbol(age),
        Some(symbol_getter_callback_plain),
        Some(symbol_setter_callback_plain),
    );
    add_interceptor(child, Some(generic_interceptor_getter_plain), Some(generic_interceptor_setter_plain));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"age".p())),
        Local::from_local_symbol(age),
    ))
    .from_just_move();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"anon".p())),
        Local::from_local_symbol(anon),
    ))
    .from_just_move();
    compile_run_str(c"var child = new Child;child[age] = 10;".p());
    expect_int32(c"child[age]".p(), 10);
    expect_int32(c"child._sym_age".p(), 10);
    // Check that it also sees strings.
    compile_run_str(c"child.$foo = 47".p());
    expect_int32(c"child.$foo".p(), 47);
    expect_int32(c"child._str_$foo".p(), 47);
    // Check that the interceptor can punt (in this case, on anonymous symbols).
    compile_run_str(c"child[anon] = 31337".p());
    expect_int32(c"child[anon]".p(), 31337);
}

pub static REGISTER_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_generic_interceptor_does_see_symbols() {
    REGISTER_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS
        .p()
        .construct(Some(test_generic_interceptor_does_see_symbols), c"GenericInterceptorDoesSeeSymbols".p());
}

pub static REGISTER_TEST_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_generic_interceptor_does_see_symbols() {
    REGISTER_TEST_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS.p().construct(
        Some(test_generic_interceptor_does_see_symbols),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"GenericInterceptorDoesSeeSymbols".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS.p());
}

pub unsafe fn test_named_property_handler_getter() {
    *ECHO_NAMED_CALL_COUNT.p().m() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(echo_named_property_plain),
        None,
        None,
        None,
        None,
        Local::from_local(v8_str(c"data".p())),
        property_handler_flags::NONE,
    )));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    check_eq!(0, *ECHO_NAMED_CALL_COUNT.p(), c"0 == echo_named_call_count");
    Ptr::to(&mut v8_compile_str(c"obj.x".p()).run(env.local())).to_local_checked();
    check_eq!(1, *ECHO_NAMED_CALL_COUNT.p(), c"1 == echo_named_call_count");
    let code = c"var str = 'oddle'; obj[str] + obj.poddle;".p();
    let str_ = compile_run_str(code);
    rt::object!(value = Utf8Value::construct(isolate, str_));
    check_eq!(0, strcmp((*value).deref_mut().raw(), c"oddlepoddle".as_ptr()), c"0 == strcmp(*value, \"oddlepoddle\")");
    // Check default behavior
    check_eq!(10, Ptr::to(&mut Ptr::to(&mut v8_compile_str(c"obj.flob = 10;".p()).run(env.local())).to_local_checked().int32_value(env.local())).from_just_move(), c"10 == v8_compile(\"obj.flob = 10;\") ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()");
    check!(
        Ptr::to(&mut v8_compile_str(c"'myProperty' in obj".p()).run(env.local()))
            .to_local_checked()
            .boolean_value(isolate),
        c"v8_compile(\"'myProperty' in obj\") ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
    check!(
        Ptr::to(&mut v8_compile_str(c"delete obj.myProperty".p()).run(env.local()))
            .to_local_checked()
            .boolean_value(isolate),
        c"v8_compile(\"delete obj.myProperty\") ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
}

pub static REGISTER_NAMED_PROPERTY_HANDLER_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_property_handler_getter() {
    REGISTER_NAMED_PROPERTY_HANDLER_GETTER
        .p()
        .construct(Some(test_named_property_handler_getter), c"NamedPropertyHandlerGetter".p());
}

pub static REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_property_handler_getter() {
    REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER.p().construct(
        Some(test_named_property_handler_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NamedPropertyHandlerGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER.p());
}

pub unsafe fn not_intercepting_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn not_intercepting_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    not_intercepting_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn intercepting_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    Intercepted::Yes
}

pub unsafe fn intercepting_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    intercepting_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn check_descriptor_in_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(!desc.has_writable(), c"!desc.has_writable()");
    check!(!desc.has_value(), c"!desc.has_value()");
    check!(!desc.has_enumerable(), c"!desc.has_enumerable()");
    check!(desc.has_configurable(), c"desc.has_configurable()");
    check!(!desc.configurable(), c"!desc.configurable()");
    check!(desc.has_get(), c"desc.has_get()");
    check!(desc.get().is_function(), c"desc.get()->IsFunction()");
    check!(desc.has_set(), c"desc.has_set()");
    check!(desc.set().is_undefined(), c"desc.set()->IsUndefined()");
    Intercepted::Yes
}

pub unsafe fn check_descriptor_in_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_descriptor_in_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    // Intercept defineProperty()
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(not_intercepting_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42});obj.x;".p();
    check_eq!(
        42,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept defineProperty() for correct accessor descriptor
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_descriptor_in_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.defineProperty(obj, 'x', {get: function(){ return 42; }, set: undefined,configurable: 0});obj.x;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Do not intercept defineProperty()
    let templ2 = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ2.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(intercepting_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ2.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42});obj.x;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback() {
    REGISTER_PROPERTY_DEFINER_CALLBACK
        .p()
        .construct(Some(test_property_definer_callback), c"PropertyDefinerCallback".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK.p().construct(
        Some(test_property_definer_callback),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallback".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK.p());
}

pub unsafe fn not_intercepting_property_define_callback_indexed(
    index: u32,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn not_intercepting_property_define_callback_indexed_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    not_intercepting_property_define_callback_indexed(p0, Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn intercepting_property_define_callback_indexed(
    index: u32,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    Intercepted::Yes
}

pub unsafe fn intercepting_property_define_callback_indexed_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    intercepting_property_define_callback_indexed(p0, Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn check_descriptor_in_define_callback_indexed(
    index: u32,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(!desc.has_writable(), c"!desc.has_writable()");
    check!(!desc.has_value(), c"!desc.has_value()");
    check!(desc.has_enumerable(), c"desc.has_enumerable()");
    check!(desc.enumerable(), c"desc.enumerable()");
    check!(!desc.has_configurable(), c"!desc.has_configurable()");
    check!(desc.has_get(), c"desc.has_get()");
    check!(desc.get().is_function(), c"desc.get()->IsFunction()");
    check!(desc.has_set(), c"desc.has_set()");
    check!(desc.set().is_undefined(), c"desc.set()->IsUndefined()");
    Intercepted::Yes
}

pub unsafe fn check_descriptor_in_define_callback_indexed_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_descriptor_in_define_callback_indexed(p0, Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_indexed() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    // Intercept defineProperty()
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(not_intercepting_property_define_callback_indexed_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj[2] = 17; Object.defineProperty(obj, 2, {value: 42});obj[2];".p();
    check_eq!(
        42,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept defineProperty() for correct accessor descriptor
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_descriptor_in_define_callback_indexed_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj[2] = 17; Object.defineProperty(obj, 2, {get: function(){ return 42; }, set: undefined,enumerable: true});obj[2];".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Do not intercept defineProperty()
    let templ2 = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ2.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(intercepting_property_define_callback_indexed_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ2.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj[2] = 17; Object.defineProperty(obj, 2, {value: 42});obj[2];".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_INDEXED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_indexed() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_INDEXED
        .p()
        .construct(Some(test_property_definer_callback_indexed), c"PropertyDefinerCallbackIndexed".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_INDEXED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_indexed() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_INDEXED.p().construct(
        Some(test_property_definer_callback_indexed),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackIndexed".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_INDEXED.p());
}

/// Test that freeze() is intercepted.
pub unsafe fn test_property_definer_callback_for_freeze() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(intercepting_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.freeze(obj.x); Object.isFrozen(obj.x);".p();
    check!(
        Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().boolean_value(isolate),
        c"v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_for_freeze() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE
        .p()
        .construct(Some(test_property_definer_callback_for_freeze), c"PropertyDefinerCallbackForFreeze".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_for_freeze() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE.p().construct(
        Some(test_property_definer_callback_for_freeze),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackForFreeze".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE.p());
}

// Check that the descriptor passed to the callback is enumerable.

pub unsafe fn check_enumerable_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(desc.has_value(), c"desc.has_value()");
    check_eq!(
        42,
        Ptr::to(&mut desc.value().int32_value(info.get_isolate().get_current_context())).from_just_move(),
        c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()"
    );
    check!(desc.has_enumerable(), c"desc.has_enumerable()");
    check!(desc.enumerable(), c"desc.enumerable()");
    check!(!desc.has_writable(), c"!desc.has_writable()");
    Intercepted::Yes
}

pub unsafe fn check_enumerable_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_enumerable_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_enumerable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_enumerable_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, enumerable: true});obj.x;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_ENUMERABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_enumerable() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_ENUMERABLE
        .p()
        .construct(Some(test_property_definer_callback_enumerable), c"PropertyDefinerCallbackEnumerable".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_ENUMERABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_enumerable() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_ENUMERABLE.p().construct(
        Some(test_property_definer_callback_enumerable),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackEnumerable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_ENUMERABLE.p());
}

// Check that the descriptor passed to the callback is configurable.

pub unsafe fn check_configurable_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(desc.has_value(), c"desc.has_value()");
    check_eq!(
        42,
        Ptr::to(&mut desc.value().int32_value(info.get_isolate().get_current_context())).from_just_move(),
        c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()"
    );
    check!(desc.has_configurable(), c"desc.has_configurable()");
    check!(desc.configurable(), c"desc.configurable()");
    Intercepted::Yes
}

pub unsafe fn check_configurable_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_configurable_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_configurable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_configurable_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, configurable: true});obj.x;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_configurable() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE
        .p()
        .construct(Some(test_property_definer_callback_configurable), c"PropertyDefinerCallbackConfigurable".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_configurable() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE.p().construct(
        Some(test_property_definer_callback_configurable),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackConfigurable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE.p());
}

// Check that the descriptor passed to the callback is writable.

pub unsafe fn check_writable_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(desc.has_writable(), c"desc.has_writable()");
    check!(desc.writable(), c"desc.writable()");
    Intercepted::Yes
}

pub unsafe fn check_writable_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_writable_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_writable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_writable_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, writable: true});obj.x;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_WRITABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_writable() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_WRITABLE
        .p()
        .construct(Some(test_property_definer_callback_writable), c"PropertyDefinerCallbackWritable".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WRITABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_writable() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WRITABLE.p().construct(
        Some(test_property_definer_callback_writable),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackWritable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WRITABLE.p());
}

// Check that the descriptor passed to the callback has a getter.

pub unsafe fn check_getter_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(desc.has_get(), c"desc.has_get()");
    check!(!desc.has_set(), c"!desc.has_set()");
    Intercepted::Yes
}

pub unsafe fn check_getter_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_getter_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_with_getter() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_getter_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17;Object.defineProperty(obj, 'x', {get: function() {return 42;}});obj.x;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_with_getter() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_GETTER
        .p()
        .construct(Some(test_property_definer_callback_with_getter), c"PropertyDefinerCallbackWithGetter".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_with_getter() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_GETTER.p().construct(
        Some(test_property_definer_callback_with_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackWithGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_GETTER.p());
}

// Check that the descriptor passed to the callback has a setter.

pub unsafe fn check_setter_property_define_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check!(desc.has_set(), c"desc.has_set()");
    check!(!desc.has_get(), c"!desc.has_get()");
    Intercepted::Yes
}

pub unsafe fn check_setter_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_setter_property_define_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_with_setter() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_setter_property_define_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"Object.defineProperty(obj, 'x', {set: function() {return 42;}});obj.x = 17;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_with_setter() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_SETTER
        .p()
        .construct(Some(test_property_definer_callback_with_setter), c"PropertyDefinerCallbackWithSetter".p());
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_with_setter() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_SETTER.p().construct(
        Some(test_property_definer_callback_with_setter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackWithSetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_SETTER.p());
}

pub static DEFINER_CALLS: rt::Global<vector<string, allocator<string>>> = rt::Global::zeroed();

pub unsafe fn start_definer_calls() {
    rt::at_exit!(DEFINER_CALLS.p());
}

pub unsafe fn log_definer_calls_and_continue_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    rt::object!(utf8 = Utf8Value::construct(info.get_isolate(), Local::from_local_name(name)));
    DEFINER_CALLS
        .p()
        .push_back(Ptr::to(&mut rt::scoped(string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0));
    Intercepted::No
}

pub unsafe fn log_definer_calls_and_continue_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    log_definer_calls_and_continue_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn log_definer_calls_and_stop_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    rt::object!(utf8 = Utf8Value::construct(info.get_isolate(), Local::from_local_name(name)));
    DEFINER_CALLS
        .p()
        .push_back(Ptr::to(&mut rt::scoped(string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0));
    Intercepted::Yes
}

pub unsafe fn log_definer_calls_and_stop_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    log_definer_calls_and_stop_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnICInterceptorConfig {
    pub code: string,
    pub intercepted_defines: vector<string, allocator<string>>,
}

impl DefineNamedOwnICInterceptorConfig {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            code: string::new_copy(other.code.p()),
            intercepted_defines: vector::new_copy_vector(other.intercepted_defines.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.intercepted_defines.destroy_2();
        self.code.destroy();
    }
}

rt::forward!(DefineNamedOwnICInterceptorConfig as NewWithZone<Ptr<DefineNamedOwnICInterceptorConfig>, false, (), (), (), false>: new(other: Ptr<DefineNamedOwnICInterceptorConfig>) -> Self = Self::new_copy);

impl rt::Destroy for DefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnICInterceptorConfig) {
        DefineNamedOwnICInterceptorConfig::destroy(&*this)
    }
}

pub static CONFIGS: rt::Global<
    vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>,
> = rt::Global::zeroed();

pub unsafe fn start_configs() {
    *CONFIGS.p().m() = {
        rt::temp!(t, [string; 3]);
        rt::temp!(t_2, [string; 3]);
        rt::temp!(t_3, [string; 3]);
        rt::temp!(t_4, [string; 3]);
        rt::temp!(t_5, [DefineNamedOwnICInterceptorConfig; 4]);
        let a = t_5.p().cast::<DefineNamedOwnICInterceptorConfig>();
        let a_2 = string::with_value(c"\n          class ClassWithNormalField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'normalField',\n                { writable: true, configurable: true, value: 'initial'}\n              );\n              return 1;\n            })();\n            normalField = 'written';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          new ClassWithNormalField(obj);\n          stop ? (obj.field === undefined && obj.normalField === undefined)\n            : (obj.field === 1 && obj.normalField === 'written')".p(), rt::zeroed!(allocator<i8>));
        *t.p().m() = [
            string::with_value(c"normalField".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"field".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"normalField".p(), rt::zeroed!(allocator<i8>)),
        ];
        *a.m() = DefineNamedOwnICInterceptorConfig {
            code: a_2,
            intercepted_defines: vector::from_initializer_list_initializer_list(
                /* intercepted defines */ initializer_list::<string>::of(t.live().raw()),
            ),
        };
        let a_3 = string::with_value(c"\n            let setterCalled = false;\n            class ClassWithSetterField extends Base {\n              field = (() => {\n                Object.defineProperty(\n                  this,\n                  'setterField',\n                  { configurable: true, set(val) { setterCalled = true; } }\n                );\n                return 1;\n              })();\n              setterField = 'written';\n              constructor(arg) {\n                super(arg);\n              }\n            }\n            new ClassWithSetterField(obj);\n            !setterCalled &&\n              (stop ? (obj.field === undefined && obj.setterField === undefined)\n                : (obj.field === 1 && obj.setterField === 'written'))".p(), rt::zeroed!(allocator<i8>));
        *t_2.p().m() = [
            string::with_value(c"setterField".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"field".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"setterField".p(), rt::zeroed!(allocator<i8>)),
        ];
        *a.add(1).m() = DefineNamedOwnICInterceptorConfig {
            code: a_3,
            intercepted_defines: vector::from_initializer_list_initializer_list(
                /* intercepted defines */ initializer_list::<string>::of(t_2.live().raw()),
            ),
        };
        let a_4 = string::with_value(c"\n          class ClassWithReadOnlyField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'readOnlyField',\n                { writable: false, configurable: true, value: 'initial'}\n              );\n              return 1;\n            })();\n            readOnlyField = 'written';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          new ClassWithReadOnlyField(obj);\n          stop ? (obj.field === undefined && obj.readOnlyField === undefined)\n            : (obj.field === 1 && obj.readOnlyField === 'written')".p(), rt::zeroed!(allocator<i8>));
        *t_3.p().m() = [
            string::with_value(c"readOnlyField".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"field".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"readOnlyField".p(), rt::zeroed!(allocator<i8>)),
        ];
        *a.add(2).m() = DefineNamedOwnICInterceptorConfig {
            code: a_4,
            intercepted_defines: vector::from_initializer_list_initializer_list(
                /* intercepted defines */ initializer_list::<string>::of(t_3.live().raw()),
            ),
        };
        let a_5 = string::with_value(c"\n          class ClassWithNonConfigurableField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'nonConfigurableField',\n                { writable: false, configurable: false, value: 'initial'}\n              );\n              return 1;\n            })();\n            nonConfigurableField = 'configured';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          let nonConfigurableThrown = false;\n          try { new ClassWithNonConfigurableField(obj); }\n          catch { nonConfigurableThrown = true; }\n          stop ? (!nonConfigurableThrown && obj.field === undefined\n                  && obj.nonConfigurableField === undefined)\n              : (nonConfigurableThrown && obj.field === 1\n                && obj.nonConfigurableField === 'initial')".p(), rt::zeroed!(allocator<i8>));
        *t_4.p().m() = [
            string::with_value(c"nonConfigurableField".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"field".p(), rt::zeroed!(allocator<i8>)),
            string::with_value(c"nonConfigurableField".p(), rt::zeroed!(allocator<i8>)),
        ];
        *a.add(3).m() = DefineNamedOwnICInterceptorConfig {
            code: a_5,
            intercepted_defines: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                t_4.live().raw(),
            )),
        };
        vector::from_initializer_list_initializer_list(initializer_list::<DefineNamedOwnICInterceptorConfig>::of(
            t_5.live().raw(),
        ))
    };
    rt::at_exit!(CONFIGS.p());
}

pub unsafe fn check_property_definer_callback_in_define_named_own_ic(context: Local<Context>, stop: bool) {
    Ptr::to(
        &mut v8_compile_str(c"\n    class Base {\n      constructor(arg) {\n        return arg;\n      }\n    }".p())
            .run(context),
    )
    .to_local_checked();
    Ptr::to(&mut v8_compile_str(if stop { c"var stop = true;".p() } else { c"var stop = false;".p() }).run(context))
        .to_local_checked();
    for config in rt::each(CONFIGS.p().begin_mut().__i, CONFIGS.p().end_mut().__i) {
        rt::printf(
            c"stop = %s, running...\n%s\n".p(),
            rt::va!(if stop { c"true".p() } else { c"false".p() }, config.code.c_str()),
        );
        DEFINER_CALLS.p().clear_2();
        // Create the object with interceptors.
        let templ = FunctionTemplate::make(
            CcTest::isolate(),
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
        templ.instance_template().set_handler(Ptr::to(
            &mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
                None,
                None,
                None,
                None,
                None,
                if stop {
                    Some(log_definer_calls_and_stop_callback_plain)
                } else {
                    Some(log_definer_calls_and_continue_callback_plain)
                },
                None,
                Local::new(),
                property_handler_flags::NONE,
            ),
        ));
        let obj = Ptr::to(&mut Ptr::to(&mut templ.get_function(context)).to_local_checked().new_instance(context))
            .to_local_checked();
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(obj),
        ))
        .from_just_move();
        check!(
            Ptr::to(&mut v8_compile_str(config.code.c_str()).run(context)).to_local_checked().is_true(),
            c"v8_compile(config.code.c_str()) ->Run(context) .ToLocalChecked() ->IsTrue()"
        );
        let mut i: usize = 0;
        while i < DEFINER_CALLS.p().size() {
            rt::printf(c"define %s\n".p(), rt::va!(DEFINER_CALLS.p().index_mut(i).c_str()));
            i += 1;
        }
        check_eq!(
            config.intercepted_defines.size(),
            DEFINER_CALLS.p().size(),
            c"config.intercepted_defines.size() == definer_calls.size()"
        );
        for i in 0..config.intercepted_defines.size() {
            let _cmp = cmp_eq_impl_string_2(config.intercepted_defines.index_mut(i), DEFINER_CALLS.p().index_mut(i));
            rt::check!(_cmp, v8_fatal, c"config.intercepted_defines[i] == definer_calls[i]");
        }
    }
}

pub unsafe fn test_property_definer_callback_in_define_named_own_ic() {
    {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let _scope = rt::scoped(HandleScope::new(env.isolate()));
        check_property_definer_callback_in_define_named_own_ic(env.local(), true);
    }
    {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let _scope = rt::scoped(HandleScope::new(env.isolate()));
        check_property_definer_callback_in_define_named_own_ic(env.local(), false);
    }
    {
        V8_FLAGS.lazy_feedback_allocation.set(false);
        FlagList::enforce_flag_implications();
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let _scope = rt::scoped(HandleScope::new(env.isolate()));
        check_property_definer_callback_in_define_named_own_ic(env.local(), true);
    }
    V8_FLAGS.lazy_feedback_allocation.set(false);
    FlagList::enforce_flag_implications();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    check_property_definer_callback_in_define_named_own_ic(env.local(), false);
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_in_define_named_own_ic() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC.p().construct(
        Some(test_property_definer_callback_in_define_named_own_ic),
        c"PropertyDefinerCallbackInDefineNamedOwnIC".p(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_in_define_named_own_ic() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC.p().construct(
        Some(test_property_definer_callback_in_define_named_own_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackInDefineNamedOwnIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC.p());
}

pub static DESCRIPTOR_CALLBACK_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn check_descriptor_in_define_named_own_ic_callback(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    *DESCRIPTOR_CALLBACK_COUNT.p().m() = (*DESCRIPTOR_CALLBACK_COUNT.p()).wrapping_add(1);
    check!(desc.has_value(), c"desc.has_value()");
    check_eq!(
        42,
        Ptr::to(&mut desc.value().int32_value(info.get_isolate().get_current_context())).from_just_move(),
        c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()"
    );
    check!(desc.has_writable(), c"desc.has_writable()");
    check!(desc.writable(), c"desc.writable()");
    check!(desc.has_enumerable(), c"desc.has_enumerable()");
    check!(desc.enumerable(), c"desc.enumerable()");
    check!(desc.has_configurable(), c"desc.has_configurable()");
    check!(desc.configurable(), c"desc.configurable()");
    Intercepted::Yes
}

pub unsafe fn check_descriptor_in_define_named_own_ic_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_descriptor_in_define_named_own_ic_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_property_definer_callback_descriptor_in_define_named_own_ic() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        None,
        None,
        None,
        Some(check_descriptor_in_define_named_own_ic_callback_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    let obj = Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
        .to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    *DESCRIPTOR_CALLBACK_COUNT.p().m() = 0;
    compile_run_str(c"\n    class Base {\n      constructor(arg) {\n        return arg;\n      }\n    }\n    class Derived extends Base {\n      field = 42;\n    }\n    new Derived(obj);\n  ".p());
    check_eq!(1, *DESCRIPTOR_CALLBACK_COUNT.p(), c"1 == descriptor_callback_count");
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_descriptor_in_define_named_own_ic() {
    REGISTER_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC.p().construct(
        Some(test_property_definer_callback_descriptor_in_define_named_own_ic),
        c"PropertyDefinerCallbackDescriptorInDefineNamedOwnIC".p(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_descriptor_in_define_named_own_ic() {
    REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC.p().construct(
        Some(test_property_definer_callback_descriptor_in_define_named_own_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDefinerCallbackDescriptorInDefineNamedOwnIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC.p());
}

pub unsafe fn empty_property_descriptor_callback(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_property_descriptor_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    empty_property_descriptor_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn intercepting_property_descriptor_callback(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    // Intercept the operation and return some descriptor.
    let code = c"var desc = {value: 42};desc;".p();
    let descriptor =
        Ptr::to(&mut v8_compile_str(code).run(info.get_isolate().get_current_context())).to_local_checked();
    Ptr::to(&mut info.get_return_value()).set_local(descriptor);
    Intercepted::Yes
}

pub unsafe fn intercepting_property_descriptor_callback_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    intercepting_property_descriptor_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_property_descriptor_callback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    // Normal behavior of getOwnPropertyDescriptor() with empty callback.
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        Some(empty_property_descriptor_callback_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; var desc = Object.getOwnPropertyDescriptor(obj, 'x');desc.value;".p();
    check_eq!(
        17,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept getOwnPropertyDescriptor().
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        None,
        None,
        Some(intercepting_property_descriptor_callback_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let code = c"obj.x = 17; var desc = Object.getOwnPropertyDescriptor(obj, 'x');desc.value;".p();
    check_eq!(
        42,
        Ptr::to(&mut Ptr::to(&mut v8_compile_str(code).run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DESCRIPTOR_CALLBACK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_descriptor_callback() {
    REGISTER_PROPERTY_DESCRIPTOR_CALLBACK
        .p()
        .construct(Some(test_property_descriptor_callback), c"PropertyDescriptorCallback".p());
}

pub static REGISTER_TEST_PROPERTY_DESCRIPTOR_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_descriptor_callback() {
    REGISTER_TEST_PROPERTY_DESCRIPTOR_CALLBACK.p().construct(
        Some(test_property_descriptor_callback),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyDescriptorCallback".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DESCRIPTOR_CALLBACK.p());
}

pub static ECHO_INDEXED_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn echo_indexed_property(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Ptr::to(&mut v8_num(637.0).equals(
            info.get_isolate().get_current_context(),
            info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value()
        ))
        .from_just_move(),
        c"v8_num(637) ->Equals(info.GetIsolate()->GetCurrentContext(), info.DataV2().As<v8::Value>()) .FromJust()"
    );
    *ECHO_INDEXED_CALL_COUNT.p().m() = (*ECHO_INDEXED_CALL_COUNT.p()).wrapping_add(1);
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(index as f64));
    Intercepted::Yes
}

pub unsafe fn echo_indexed_property_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    echo_indexed_property(p0, Ptr::new(p1)) as u32
}

pub unsafe fn test_indexed_property_handler_getter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::new(
            Some(echo_indexed_property_plain),
            None,
            None,
            None,
            None,
            Local::from_local_number(v8_num(637.0)),
            property_handler_flags::NONE,
        ),
    ));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    let script = v8_compile_str(c"obj[900]".p());
    check_eq!(
        900,
        Ptr::to(&mut Ptr::to(&mut script.run(env.local())).to_local_checked().int32_value(env.local()))
            .from_just_move(),
        c"900 == script->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_INDEXED_PROPERTY_HANDLER_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_property_handler_getter() {
    REGISTER_INDEXED_PROPERTY_HANDLER_GETTER
        .p()
        .construct(Some(test_indexed_property_handler_getter), c"IndexedPropertyHandlerGetter".p());
}

pub static REGISTER_TEST_INDEXED_PROPERTY_HANDLER_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_property_handler_getter() {
    REGISTER_TEST_INDEXED_PROPERTY_HANDLER_GETTER.p().construct(
        Some(test_indexed_property_handler_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedPropertyHandlerGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_PROPERTY_HANDLER_GETTER.p());
}

pub unsafe fn test_property_handler_in_prototype() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    // Originally, the interceptor callbacks used to check receiver value passed
    // to the callbacks, but this functionality was removed, so now the test just
    // triggers interceptor callbacks which don't handle the requests.
    templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::new(
            Some(dummy_indexed_property_getter_plain),
            Some(dummy_indexed_property_setter_plain),
            Some(dummy_indexed_property_query_plain),
            Some(dummy_indexed_property_deleter_plain),
            Some(dummy_indexed_property_enumerator_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(dummy_named_property_getter_plain),
        Some(dummy_named_property_setter_plain),
        Some(dummy_named_property_query_plain),
        Some(dummy_named_property_deleter_plain),
        Some(dummy_named_property_enumerator_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    let bottom =
        Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
            .to_local_checked();
    let top = Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
        .to_local_checked();
    let middle =
        Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
            .to_local_checked();
    Ptr::to(&mut bottom.set_prototype(env.local(), Local::from_local_object(middle))).from_just_move();
    Ptr::to(&mut middle.set_prototype(env.local(), Local::from_local_object(top))).from_just_move();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(bottom),
    ))
    .from_just_move();
    // Indexed and named get.
    compile_run_str(c"obj[0]".p());
    compile_run_str(c"obj.x".p());
    // Indexed and named set.
    compile_run_str(c"obj[1] = 42".p());
    compile_run_str(c"obj.y = 42".p());
    // Indexed and named query.
    compile_run_str(c"0 in obj".p());
    compile_run_str(c"'x' in obj".p());
    // Indexed and named deleter.
    compile_run_str(c"delete obj[0]".p());
    compile_run_str(c"delete obj.x".p());
    // Enumerators.
    compile_run_str(c"for (var p in obj) ;".p());
}

pub static REGISTER_PROPERTY_HANDLER_IN_PROTOTYPE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_handler_in_prototype() {
    REGISTER_PROPERTY_HANDLER_IN_PROTOTYPE
        .p()
        .construct(Some(test_property_handler_in_prototype), c"PropertyHandlerInPrototype".p());
}

pub static REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_handler_in_prototype() {
    REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE.p().construct(
        Some(test_property_handler_in_prototype),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyHandlerInPrototype".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE.p());
}

pub unsafe fn test_property_handler_in_prototype_with_define() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    // Originally, the interceptor callbacks used to check receiver value passed
    // to the callbacks, but this functionality was removed, so now the test just
    // triggers interceptor callbacks which don't handle the requests.
    templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer(
            Some(dummy_indexed_property_getter_plain),
            Some(dummy_indexed_property_setter_plain),
            Some(dummy_indexed_property_descriptor_plain),
            Some(dummy_indexed_property_deleter_plain),
            Some(dummy_indexed_property_enumerator_plain),
            Some(dummy_indexed_property_definer_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        Some(dummy_named_property_getter_plain),
        Some(dummy_named_property_setter_plain),
        Some(dummy_named_property_descriptor_plain),
        Some(dummy_named_property_deleter_plain),
        Some(dummy_named_property_enumerator_plain),
        Some(dummy_named_property_definer_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    let bottom =
        Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
            .to_local_checked();
    let top = Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
        .to_local_checked();
    let middle =
        Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
            .to_local_checked();
    Ptr::to(&mut bottom.set_prototype(env.local(), Local::from_local_object(middle))).from_just_move();
    Ptr::to(&mut middle.set_prototype(env.local(), Local::from_local_object(top))).from_just_move();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(bottom),
    ))
    .from_just_move();
    // Indexed and named get.
    compile_run_str(c"obj[0]".p());
    compile_run_str(c"obj.x".p());
    // Indexed and named set.
    compile_run_str(c"obj[1] = 42".p());
    compile_run_str(c"obj.y = 42".p());
    // Indexed and named deleter.
    compile_run_str(c"delete obj[0]".p());
    compile_run_str(c"delete obj.x".p());
    // Enumerators.
    compile_run_str(c"for (var p in obj) ;".p());
    // Indexed and named definer.
    compile_run_str(c"Object.defineProperty(obj, 2, {});".p());
    compile_run_str(c"Object.defineProperty(obj, 'z', {});".p());
    // Indexed and named propertyDescriptor.
    compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 2);".p());
    compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 'z');".p());
}

pub static REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE_WITH_DEFINE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_handler_in_prototype_with_define() {
    REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE_WITH_DEFINE.p().construct(
        Some(test_property_handler_in_prototype_with_define),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PropertyHandlerInPrototypeWithDefine".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE_WITH_DEFINE.p());
}

pub static IS_BOOTSTRAPPING: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn pre_property_handler_get(key: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if !*IS_BOOTSTRAPPING.p()
        && Ptr::to(
            &mut v8_str(c"pre".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(key)),
        )
        .from_just_move()
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_local(v8_str(c"PrePropertyHandler: pre".p()));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn pre_property_handler_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pre_property_handler_get(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn pre_property_handler_query(key: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    if !*IS_BOOTSTRAPPING.p()
        && Ptr::to(
            &mut v8_str(c"pre".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(key)),
        )
        .from_just_move()
    {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn pre_property_handler_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    pre_property_handler_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_pre_property_handler() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let desc = FunctionTemplate::make(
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
    desc.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(pre_property_handler_get_plain),
        None,
        Some(pre_property_handler_query_plain),
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    *IS_BOOTSTRAPPING.p().m() = true;
    rt::object!(env = LocalContext::construct(Ptr::null(), desc.instance_template(), Local::new()));
    *IS_BOOTSTRAPPING.p().m() = false;
    compile_run_str(c"var pre = 'Object: pre'; var on = 'Object: on';".p());
    let result_pre = compile_run_str(c"pre".p());
    check!(
        Ptr::to(&mut v8_str(c"PrePropertyHandler: pre".p()).equals(env.local(), result_pre)).from_just_move(),
        c"v8_str(\"PrePropertyHandler: pre\") ->Equals(env.local(), result_pre) .FromJust()"
    );
    let result_on = compile_run_str(c"on".p());
    check!(
        Ptr::to(&mut v8_str(c"Object: on".p()).equals(env.local(), result_on)).from_just_move(),
        c"v8_str(\"Object: on\")->Equals(env.local(), result_on).FromJust()"
    );
    let result_post = compile_run_str(c"post".p());
    check!(result_post.base.is_empty(), c"result_post.IsEmpty()");
}

pub static REGISTER_PRE_PROPERTY_HANDLER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_pre_property_handler() {
    REGISTER_PRE_PROPERTY_HANDLER.p().construct(Some(test_pre_property_handler), c"PrePropertyHandler".p());
}

pub static REGISTER_TEST_PRE_PROPERTY_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_pre_property_handler() {
    REGISTER_TEST_PRE_PROPERTY_HANDLER.p().construct(
        Some(test_pre_property_handler),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PrePropertyHandler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PRE_PROPERTY_HANDLER.p());
}

pub unsafe fn test_empty_interceptor_break_transitions() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Constructor".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    // Ensure a and x share the descriptor array.
    compile_run_str(c"var o1 = new Constructor;o1.a = 1;Object.defineProperty(o1, 'x', {value: 10});".p());
    compile_run_str(c"var o2 = new Constructor;o2.a = 1;Object.defineProperty(o2, 'x', {value: 10});".p());
}

pub static REGISTER_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_break_transitions() {
    REGISTER_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS
        .p()
        .construct(Some(test_empty_interceptor_break_transitions), c"EmptyInterceptorBreakTransitions".p());
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_break_transitions() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS.p().construct(
        Some(test_empty_interceptor_break_transitions),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorBreakTransitions".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS.p());
}

pub unsafe fn test_empty_interceptor_does_not_shadow_js_accessors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    child.inherit(parent);
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var child = new Child;var parent = child.__proto__;Object.defineProperty(parent, 'age',   {get: function(){ return this.accessor_age; },    set: function(v){ this.accessor_age = v; },    enumerable: true, configurable: true});child.age = 10;".p());
    expect_boolean(c"child.hasOwnProperty('age')".p(), false);
    expect_int32(c"child.age".p(), 10);
    expect_int32(c"child.accessor_age".p(), 10);
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_js_accessors() {
    REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS.p().construct(
        Some(test_empty_interceptor_does_not_shadow_js_accessors),
        c"EmptyInterceptorDoesNotShadowJSAccessors".p(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_js_accessors() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS.p().construct(
        Some(test_empty_interceptor_does_not_shadow_js_accessors),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorDoesNotShadowJSAccessors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS.p());
}

pub unsafe fn test_empty_interceptor_does_not_shadow_api_accessors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let returns_42 = FunctionTemplate::make(
        isolate,
        Some(returns42_plain),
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
    parent.prototype_template().set_accessor_property(
        Local::from_local(v8_str(c"age".p())),
        returns_42,
        Local::new(),
        NONE,
    );
    let child = FunctionTemplate::make(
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
    child.inherit(parent);
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var child = new Child;var parent = child.__proto__;".p());
    expect_boolean(c"child.hasOwnProperty('age')".p(), false);
    expect_int32(c"child.age".p(), 42);
    // Check interceptor followup.
    expect_int32(c"var result;for (var i = 0; i < 4; ++i) {  result = child.age;}result".p(), 42);
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_api_accessors() {
    REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS.p().construct(
        Some(test_empty_interceptor_does_not_shadow_api_accessors),
        c"EmptyInterceptorDoesNotShadowApiAccessors".p(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_api_accessors() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS.p().construct(
        Some(test_empty_interceptor_does_not_shadow_api_accessors),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorDoesNotShadowApiAccessors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS.p());
}

pub unsafe fn test_empty_interceptor_does_not_affect_js_properties() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    child.inherit(parent);
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var child = new Child;var parent = child.__proto__;parent.name = 'Alice';".p());
    expect_boolean(c"child.hasOwnProperty('name')".p(), false);
    expect_string(c"child.name".p(), c"Alice".p());
    compile_run_str(c"child.name = 'Bob';".p());
    expect_string(c"child.name".p(), c"Bob".p());
    expect_boolean(c"child.hasOwnProperty('name')".p(), true);
    expect_string(c"parent.name".p(), c"Alice".p());
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_affect_js_properties() {
    REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES.p().construct(
        Some(test_empty_interceptor_does_not_affect_js_properties),
        c"EmptyInterceptorDoesNotAffectJSProperties".p(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_affect_js_properties() {
    REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES.p().construct(
        Some(test_empty_interceptor_does_not_affect_js_properties),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EmptyInterceptorDoesNotAffectJSProperties".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES.p());
}

pub unsafe fn test_switch_from_interceptor_to_accessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    add_accessor(
        isolate,
        templ,
        Local::from_local(v8_str(c"age".p())),
        Some(simple_getter_callback_plain),
        Some(simple_setter_callback_plain),
    );
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"var obj = new Obj;function setAge(i){ obj.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);".p(),
    );
    // All i < 10000 go to the interceptor.
    expect_int32(c"obj.interceptor_age".p(), 9999);
    // The last i goes to the accessor.
    expect_int32(c"obj.accessor_age".p(), 10000);
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_accessor() {
    REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR
        .p()
        .construct(Some(test_switch_from_interceptor_to_accessor), c"SwitchFromInterceptorToAccessor".p());
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_accessor() {
    REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR.p().construct(
        Some(test_switch_from_interceptor_to_accessor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromInterceptorToAccessor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR.p());
}

pub unsafe fn test_switch_from_accessor_to_interceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    add_accessor(
        isolate,
        templ,
        Local::from_local(v8_str(c"age".p())),
        Some(simple_getter_callback_plain),
        Some(simple_setter_callback_plain),
    );
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"var obj = new Obj;function setAge(i){ obj.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);".p(),
    );
    // All i >= 10000 go to the accessor.
    expect_int32(c"obj.accessor_age".p(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"obj.interceptor_age".p(), 9999);
}

pub static REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_accessor_to_interceptor() {
    REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR
        .p()
        .construct(Some(test_switch_from_accessor_to_interceptor), c"SwitchFromAccessorToInterceptor".p());
}

pub static REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_accessor_to_interceptor() {
    REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR.p().construct(
        Some(test_switch_from_accessor_to_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromAccessorToInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR.p());
}

pub unsafe fn test_switch_from_interceptor_to_accessor_with_inheritance() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    child.inherit(parent);
    add_accessor(
        isolate,
        parent,
        Local::from_local(v8_str(c"age".p())),
        Some(simple_getter_callback_plain),
        Some(simple_setter_callback_plain),
    );
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);".p(),
    );
    // All i < 10000 go to the interceptor.
    expect_int32(c"child.interceptor_age".p(), 9999);
    // The last i goes to the accessor.
    expect_int32(c"child.accessor_age".p(), 10000);
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_accessor_with_inheritance() {
    REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE.p().construct(
        Some(test_switch_from_interceptor_to_accessor_with_inheritance),
        c"SwitchFromInterceptorToAccessorWithInheritance".p(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_accessor_with_inheritance() {
    REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE.p().construct(
        Some(test_switch_from_interceptor_to_accessor_with_inheritance),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromInterceptorToAccessorWithInheritance".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE.p());
}

pub unsafe fn test_switch_from_accessor_to_interceptor_with_inheritance() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    child.inherit(parent);
    add_accessor(
        isolate,
        parent,
        Local::from_local(v8_str(c"age".p())),
        Some(simple_getter_callback_plain),
        Some(simple_setter_callback_plain),
    );
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);".p(),
    );
    // All i >= 10000 go to the accessor.
    expect_int32(c"child.accessor_age".p(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"child.interceptor_age".p(), 9999);
}

pub static REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_switch_from_accessor_to_interceptor_with_inheritance() {
    REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE.p().construct(
        Some(test_switch_from_accessor_to_interceptor_with_inheritance),
        c"SwitchFromAccessorToInterceptorWithInheritance".p(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_accessor_to_interceptor_with_inheritance() {
    REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE.p().construct(
        Some(test_switch_from_accessor_to_interceptor_with_inheritance),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromAccessorToInterceptorWithInheritance".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE.p());
}

pub unsafe fn test_switch_from_interceptor_to_js_accessor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var obj = new Obj;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });for(var i = 0; i <= 10000; i++) setAge(i);".p());
    // All i < 10000 go to the interceptor.
    expect_int32(c"obj.interceptor_age".p(), 9999);
    // The last i goes to the JavaScript accessor.
    expect_int32(c"obj.accessor_age".p(), 10000);
    // The installed JavaScript getter is still intact.
    // This last part is a regression test for issue 1651 and relies on the fact
    // that both interceptor and accessor are being installed on the same object.
    expect_int32(c"obj.age".p(), 10000);
    expect_boolean(c"obj.hasOwnProperty('age')".p(), true);
    expect_undefined(c"Object.getOwnPropertyDescriptor(obj, 'age').value".p());
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_js_accessor() {
    REGISTER_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR
        .p()
        .construct(Some(test_switch_from_interceptor_to_js_accessor), c"SwitchFromInterceptorToJSAccessor".p());
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_js_accessor() {
    REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR.p().construct(
        Some(test_switch_from_interceptor_to_js_accessor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromInterceptorToJSAccessor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR.p());
}

pub unsafe fn test_switch_from_js_accessor_to_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var obj = new Obj;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });for(var i = 20000; i >= 9999; i--) setAge(i);".p());
    // All i >= 10000 go to the accessor.
    expect_int32(c"obj.accessor_age".p(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"obj.interceptor_age".p(), 9999);
    // The installed JavaScript getter is still intact.
    // This last part is a regression test for issue 1651 and relies on the fact
    // that both interceptor and accessor are being installed on the same object.
    expect_int32(c"obj.age".p(), 10000);
    expect_boolean(c"obj.hasOwnProperty('age')".p(), true);
    expect_undefined(c"Object.getOwnPropertyDescriptor(obj, 'age').value".p());
}

pub static REGISTER_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_js_accessor_to_interceptor() {
    REGISTER_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR
        .p()
        .construct(Some(test_switch_from_js_accessor_to_interceptor), c"SwitchFromJSAccessorToInterceptor".p());
}

pub static REGISTER_TEST_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_js_accessor_to_interceptor() {
    REGISTER_TEST_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR.p().construct(
        Some(test_switch_from_js_accessor_to_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromJSAccessorToInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR.p());
}

pub unsafe fn test_switch_from_interceptor_to_property() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let parent = FunctionTemplate::make(
        CcTest::isolate(),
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
    let child = FunctionTemplate::make(
        CcTest::isolate(),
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
    child.inherit(parent);
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);".p(),
    );
    // All i < 10000 go to the interceptor.
    expect_int32(c"child.interceptor_age".p(), 9999);
    // The last i goes to child's own property.
    expect_int32(c"child.age".p(), 10000);
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_property() {
    REGISTER_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY
        .p()
        .construct(Some(test_switch_from_interceptor_to_property), c"SwitchFromInterceptorToProperty".p());
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_property() {
    REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY.p().construct(
        Some(test_switch_from_interceptor_to_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromInterceptorToProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY.p());
}

pub unsafe fn test_switch_from_property_to_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let parent = FunctionTemplate::make(
        CcTest::isolate(),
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
    let child = FunctionTemplate::make(
        CcTest::isolate(),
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
    child.inherit(parent);
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Child".p())),
        Local::from_local_function(Ptr::to(&mut child.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);".p(),
    );
    // All i >= 10000 go to child's own property.
    expect_int32(c"child.age".p(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"child.interceptor_age".p(), 9999);
}

pub static REGISTER_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_property_to_interceptor() {
    REGISTER_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR
        .p()
        .construct(Some(test_switch_from_property_to_interceptor), c"SwitchFromPropertyToInterceptor".p());
}

pub static REGISTER_TEST_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_property_to_interceptor() {
    REGISTER_TEST_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR.p().construct(
        Some(test_switch_from_property_to_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"SwitchFromPropertyToInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR.p());
}

pub static INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn interceptor_for_hidden_properties(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    *INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED.p().m() = true;
    Intercepted::No
}

pub unsafe fn interceptor_for_hidden_properties_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_for_hidden_properties(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn test_no_side_effect_property_handler() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(empty_interceptor_getter_plain),
        Some(empty_interceptor_setter_plain),
        Some(empty_interceptor_query_plain),
        Some(empty_interceptor_deleter_plain),
        Some(empty_interceptor_enumerator_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    let object = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(object),
    ))
    .from_just_move();
    check!(evaluate_global(isolate, v8_str(c"obj.x".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    check!(evaluate_global(isolate, v8_str(c"obj.x = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj.x = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    check!(evaluate_global(isolate, v8_str(c"'x' in obj".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"'x' in obj\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    check!(evaluate_global(isolate, v8_str(c"delete obj.x".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"delete obj.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    // Wrap the variable declaration since declaring globals is a side effect.
    check!(evaluate_global(isolate, v8_str(c"(function() { for (var p in obj) ; })()".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"(function() { for (var p in obj) ; })()\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    // Side-effect-free version.
    let templ2 = ObjectTemplate::make(isolate, Local::new());
    templ2.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(empty_interceptor_getter_plain),
        Some(empty_interceptor_setter_plain),
        Some(empty_interceptor_query_plain),
        Some(empty_interceptor_deleter_plain),
        Some(empty_interceptor_enumerator_plain),
        Local::<Data>::from_local_value(Local::new()),
        property_handler_flags::HAS_NO_SIDE_EFFECT,
    )));
    let object2 = Ptr::to(&mut templ2.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj2".p())),
        Local::from_local_object(object2),
    ))
    .from_just_move();
    Ptr::to(&mut evaluate_global(
        isolate,
        v8_str(c"obj2.x".p()),
        EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
        false,
    ))
    .to_local_checked();
    check!(evaluate_global(isolate, v8_str(c"obj2.x = 1".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj2.x = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    Ptr::to(&mut evaluate_global(
        isolate,
        v8_str(c"'x' in obj2".p()),
        EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
        false,
    ))
    .to_local_checked();
    check!(evaluate_global(isolate, v8_str(c"delete obj2.x".p()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"delete obj2.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    Ptr::to(&mut evaluate_global(
        isolate,
        v8_str(c"(function() { for (var p in obj2) ; })()".p()),
        EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
        false,
    ))
    .to_local_checked();
}

pub static REGISTER_NO_SIDE_EFFECT_PROPERTY_HANDLER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_no_side_effect_property_handler() {
    REGISTER_NO_SIDE_EFFECT_PROPERTY_HANDLER
        .p()
        .construct(Some(test_no_side_effect_property_handler), c"NoSideEffectPropertyHandler".p());
}

pub static REGISTER_TEST_NO_SIDE_EFFECT_PROPERTY_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_side_effect_property_handler() {
    REGISTER_TEST_NO_SIDE_EFFECT_PROPERTY_HANDLER.p().construct(
        Some(test_no_side_effect_property_handler),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NoSideEffectPropertyHandler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_SIDE_EFFECT_PROPERTY_HANDLER.p());
}

pub unsafe fn test_hidden_properties_with_interceptors() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    *INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED.p().m() = false;
    let key = Private::make(isolate, v8_str(c"api-test::hidden-key".p()));
    // Associate an interceptor with an object and start setting hidden values.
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
    let instance_templ = fun_templ.instance_template();
    instance_templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_for_hidden_properties_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let function = Ptr::to(&mut fun_templ.get_function(context.local())).to_local_checked();
    let obj = Ptr::to(&mut function.new_instance(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut obj.set_private(context.local(), key, Local::from_local_integer(Integer::make(isolate, 2302))))
            .from_just_move(),
        c"obj->SetPrivate(context.local(), key, v8::Integer::New(isolate, 2302)) .FromJust()"
    );
    check_eq!(
        2302,
        Ptr::to(
            &mut Ptr::to(&mut obj.get_private(context.local(), key)).to_local_checked().int32_value(context.local())
        )
        .from_just_move(),
        c"2302 == obj->GetPrivate(context.local(), key) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()"
    );
    check!(!*INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED.p(), c"!interceptor_for_hidden_properties_called");
}

pub static REGISTER_HIDDEN_PROPERTIES_WITH_INTERCEPTORS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_hidden_properties_with_interceptors() {
    REGISTER_HIDDEN_PROPERTIES_WITH_INTERCEPTORS
        .p()
        .construct(Some(test_hidden_properties_with_interceptors), c"HiddenPropertiesWithInterceptors".p());
}

pub static REGISTER_TEST_HIDDEN_PROPERTIES_WITH_INTERCEPTORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_hidden_properties_with_interceptors() {
    REGISTER_TEST_HIDDEN_PROPERTIES_WITH_INTERCEPTORS.p().construct(
        Some(test_hidden_properties_with_interceptors),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"HiddenPropertiesWithInterceptors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HIDDEN_PROPERTIES_WITH_INTERCEPTORS.p());
}

pub unsafe fn x_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    x_property_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn x_property_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value().is_undefined(),
        c"info.DataV2().As<v8::Value>()->IsUndefined()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(property);
    Intercepted::Yes
}

pub unsafe fn test_named_interceptor_property_read() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(x_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let script = v8_compile_str(c"obj.x".p());
    for _ in 0..10i32 {
        let result = Ptr::to(&mut script.run(context.local())).to_local_checked();
        check!(
            Ptr::to(&mut result.equals(context.local(), Local::from_local(v8_str(c"x".p())))).from_just_move(),
            c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
        );
    }
}

pub static REGISTER_NAMED_INTERCEPTOR_PROPERTY_READ: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_property_read() {
    REGISTER_NAMED_INTERCEPTOR_PROPERTY_READ
        .p()
        .construct(Some(test_named_interceptor_property_read), c"NamedInterceptorPropertyRead".p());
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_PROPERTY_READ: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_property_read() {
    REGISTER_TEST_NAMED_INTERCEPTOR_PROPERTY_READ.p().construct(
        Some(test_named_interceptor_property_read),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NamedInterceptorPropertyRead".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_PROPERTY_READ.p());
}

pub unsafe fn test_named_interceptor_dictionary_ic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(x_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    // Create an object with a named interceptor.
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"interceptor_obj".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let script = v8_compile_str(c"interceptor_obj.x".p());
    for _ in 0..10i32 {
        let result = Ptr::to(&mut script.run(context.local())).to_local_checked();
        check!(
            Ptr::to(&mut result.equals(context.local(), Local::from_local(v8_str(c"x".p())))).from_just_move(),
            c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
        );
    }
    // Create a slow case object and a function accessing a property in
    // that slow case object (with dictionary probing in generated
    // code). Then force object with a named interceptor into slow-case,
    // pass it to the function, and check that the interceptor is called
    // instead of accessing the local property.
    let result = compile_run_str(c"function get_x(o) { return o.x; };var obj = { x : 42, y : 0 };delete obj.y;for (var i = 0; i < 10; i++) get_x(obj);interceptor_obj.x = 42;interceptor_obj.y = 10;delete interceptor_obj.y;for (var i = 0; i < 10; i++) get_x(interceptor_obj);".p());
    check!(
        Ptr::to(&mut result.equals(context.local(), Local::from_local(v8_str(c"x".p())))).from_just_move(),
        c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
    );
}

pub static REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_dictionary_ic() {
    REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC
        .p()
        .construct(Some(test_named_interceptor_dictionary_ic), c"NamedInterceptorDictionaryIC".p());
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_dictionary_ic() {
    REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC.p().construct(
        Some(test_named_interceptor_dictionary_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NamedInterceptorDictionaryIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC.p());
}

pub unsafe fn test_named_interceptor_dictionary_ic_multiple_context() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context1 = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    context1.enter();
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(x_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    // Create an object with a named interceptor.
    let object = Ptr::to(&mut templ.new_instance(context1)).to_local_checked();
    Ptr::to(&mut context1.global().set(
        context1,
        Local::from_local(v8_str(c"interceptor_obj".p())),
        Local::from_local_object(object),
    ))
    .from_just_move();
    // Force the object into the slow case.
    compile_run_str(c"interceptor_obj.y = 0;delete interceptor_obj.y;".p());
    context1.exit();
    {
        // Introduce the object into a different context.
        // Repeat named loads to exercise ICs.
        rt::object!(context2 = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        Ptr::to(&mut context2.arrow().global().set(
            context2.local(),
            Local::from_local(v8_str(c"interceptor_obj".p())),
            Local::from_local_object(object),
        ))
        .from_just_move();
        let result = compile_run_str(c"function get_x(o) { return o.x; }interceptor_obj.x = 42;for (var i=0; i != 10; i++) {  get_x(interceptor_obj);}get_x(interceptor_obj)".p());
        // Check that the interceptor was actually invoked.
        check!(
            Ptr::to(&mut result.equals(context2.local(), Local::from_local(v8_str(c"x".p())))).from_just_move(),
            c"result->Equals(context2.local(), v8_str(\"x\")).FromJust()"
        );
    }
    // Return to the original context and force some object to the slow case
    // to cause the NormalizedMapCache to verify.
    context1.enter();
    compile_run_str(c"var obj = { x : 0 }; delete obj.x;".p());
    context1.exit();
}

pub static REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_dictionary_ic_multiple_context() {
    REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT.p().construct(
        Some(test_named_interceptor_dictionary_ic_multiple_context),
        c"NamedInterceptorDictionaryICMultipleContext".p(),
    );
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_dictionary_ic_multiple_context() {
    REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT.p().construct(
        Some(test_named_interceptor_dictionary_ic_multiple_context),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NamedInterceptorDictionaryICMultipleContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT.p());
}

pub unsafe fn set_x_on_prototype_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    set_x_on_prototype_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn set_x_on_prototype_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    // Set x on the prototype object and do not handle the get request.
    let proto = info.holder().get_prototype();
    Ptr::to(&mut proto.as_().set(
        info.get_isolate().get_current_context(),
        Local::from_local(v8_str(c"x".p())),
        Local::from_local_integer(Integer::make(info.get_isolate(), 23)),
    ))
    .from_just_move();
    Intercepted::No
}

/// This is a regression test for http://crbug.com/20104. Map
/// transitions should not interfere with post interceptor lookup.
pub unsafe fn test_named_interceptor_map_transition_read() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function_template = FunctionTemplate::make(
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
    let instance_template = function_template.instance_template();
    instance_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(set_x_on_prototype_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"F".p())),
        Local::from_local_function(Ptr::to(&mut function_template.get_function(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Create an instance of F and introduce a map transition for x.
    compile_run_str(c"var o = new F(); o.x = 23;".p());
    // Create an instance of F and invoke the getter. The result should be 23.
    let result = compile_run_str(c"o = new F(); o.x".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context.local())).from_just_move(),
        c"23 == result->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_NAMED_INTERCEPTOR_MAP_TRANSITION_READ: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_map_transition_read() {
    REGISTER_NAMED_INTERCEPTOR_MAP_TRANSITION_READ
        .p()
        .construct(Some(test_named_interceptor_map_transition_read), c"NamedInterceptorMapTransitionRead".p());
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_MAP_TRANSITION_READ: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_map_transition_read() {
    REGISTER_TEST_NAMED_INTERCEPTOR_MAP_TRANSITION_READ.p().construct(
        Some(test_named_interceptor_map_transition_read),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NamedInterceptorMapTransitionRead".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_MAP_TRANSITION_READ.p());
}

pub unsafe fn indexed_property_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if index == 37 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_local(v8_num(625.0));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_property_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn indexed_property_setter(
    index: u32,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    if index == 39 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_property_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    indexed_property_setter(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_indexed_interceptor_with_indexed_accessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(indexed_property_getter_plain),
        Some(indexed_property_setter_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let getter_script = v8_compile_str(c"obj.__defineGetter__(\"3\", function(){return 5;});obj[3];".p());
    let setter_script =
        v8_compile_str(c"obj.__defineSetter__(\"17\", function(val){this.foo = val;});obj[17] = 23;obj.foo;".p());
    let interceptor_setter_script =
        v8_compile_str(c"obj.__defineSetter__(\"39\", function(val){this.foo = \"hit\";});obj[39] = 47;obj.foo;".p()); // This setter should not run, due to the interceptor.
    let interceptor_getter_script = v8_compile_str(c"obj[37];".p());
    let mut result = Ptr::to(&mut getter_script.run(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut v8_num(5.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(5)->Equals(context.local(), result).FromJust()"
    );
    result = Ptr::to(&mut setter_script.run(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut v8_num(23.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(23)->Equals(context.local(), result).FromJust()"
    );
    result = Ptr::to(&mut interceptor_setter_script.run(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut v8_num(23.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(23)->Equals(context.local(), result).FromJust()"
    );
    result = Ptr::to(&mut interceptor_getter_script.run(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut v8_num(625.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(625)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_indexed_accessor() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR
        .p()
        .construct(Some(test_indexed_interceptor_with_indexed_accessor), c"IndexedInterceptorWithIndexedAccessor".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_indexed_accessor() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR.p().construct(
        Some(test_indexed_interceptor_with_indexed_accessor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithIndexedAccessor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR.p());
}

pub unsafe fn unboxed_double_indexed_property_getter(
    index: u32,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    if index < 25 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_local(v8_num(index as f64));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn unboxed_double_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    unboxed_double_indexed_property_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn unboxed_double_indexed_property_setter(
    index: u32,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    if index < 25 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn unboxed_double_indexed_property_setter_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    unboxed_double_indexed_property_setter(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn unboxed_double_indexed_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    // Force the list of returned keys to be stored in a FastDoubleArray.
    let indexed_property_names_script = v8_compile_str(
        c"keys = new Array(); keys[125000] = 1;for(i = 0; i < 80000; i++) { keys[i] = i; };keys.length = 25; keys;".p(),
    );
    let result =
        Ptr::to(&mut indexed_property_names_script.run(info.get_isolate().get_current_context())).to_local_checked();
    Ptr::to(&mut info.get_return_value()).set_local(result.as_array_());
}

pub unsafe fn unboxed_double_indexed_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    unboxed_double_indexed_property_enumerator(Ptr::new(p0))
}

/// Make sure that the interceptor code in the runtime properly handles
/// merging property name lists for double-array-backed arrays.
pub unsafe fn test_indexed_interceptor_unboxed_double_with_indexed_accessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(unboxed_double_indexed_property_getter_plain),
        Some(unboxed_double_indexed_property_setter_plain),
        None,
        None,
        Some(unboxed_double_indexed_property_enumerator_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // When obj is created, force it to be Stored in a FastDoubleArray.
    let create_unboxed_double_script = v8_compile_str(c"obj[125000] = 1; for(i = 0; i < 80000; i+=2) { obj[i] = i; } key_count = 0; for (x in obj) {key_count++;};obj;".p());
    let mut result = Ptr::to(&mut create_unboxed_double_script.run(context.local())).to_local_checked();
    check!(Ptr::to(&mut Ptr::to(&mut result.to_object(context.local())).to_local_checked().has_real_indexed_property(context.local(), 2000)).from_just_move(), c"result->ToObject(context.local()) .ToLocalChecked() ->HasRealIndexedProperty(context.local(), 2000) .FromJust()");
    let key_count_check = v8_compile_str(c"key_count;".p());
    result = Ptr::to(&mut key_count_check.run(context.local())).to_local_checked();
    check!(
        Ptr::to(&mut v8_num(40013.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(40013)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_unboxed_double_with_indexed_accessor() {
    REGISTER_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR.p().construct(
        Some(test_indexed_interceptor_unboxed_double_with_indexed_accessor),
        c"IndexedInterceptorUnboxedDoubleWithIndexedAccessor".p(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_unboxed_double_with_indexed_accessor() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR.p().construct(
        Some(test_indexed_interceptor_unboxed_double_with_indexed_accessor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorUnboxedDoubleWithIndexedAccessor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR.p());
}

pub unsafe fn identity_indexed_property_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    Ptr::to(&mut info.get_return_value()).set_u32(index);
    Intercepted::Yes
}

pub unsafe fn identity_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    identity_indexed_property_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn test_indexed_interceptor_with_get_own_property_descriptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Check fast object case.
    let fast_case_code = c"Object.getOwnPropertyDescriptor(obj, 0).value.toString()".p();
    expect_string(fast_case_code, c"0".p());
    // Check slow case.
    let slow_case_code = c"obj.x = 1; delete obj.x;Object.getOwnPropertyDescriptor(obj, 1).value.toString()".p();
    expect_string(slow_case_code, c"1".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_get_own_property_descriptor() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR.p().construct(
        Some(test_indexed_interceptor_with_get_own_property_descriptor),
        c"IndexedInterceptorWithGetOwnPropertyDescriptor".p(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_get_own_property_descriptor() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR.p().construct(
        Some(test_indexed_interceptor_with_get_own_property_descriptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithGetOwnPropertyDescriptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR.p());
}

pub unsafe fn test_indexed_interceptor_with_no_setter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let code = c"try {  obj[0] = 239;  for (var i = 0; i < 100; i++) {    var v = obj[0];    if (v != 0) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_NO_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_no_setter() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_NO_SETTER
        .p()
        .construct(Some(test_indexed_interceptor_with_no_setter), c"IndexedInterceptorWithNoSetter".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NO_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_no_setter() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NO_SETTER.p().construct(
        Some(test_indexed_interceptor_with_no_setter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithNoSetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NO_SETTER.p());
}

pub unsafe fn access_always_blocked(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn access_always_blocked_plain(p0: usize, p1: usize, p2: usize) -> bool {
    access_always_blocked(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn test_indexed_interceptor_with_accessor_check() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    templ.set_access_check_callback(Some(access_always_blocked_plain), Local::new());
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"var result = 'PASSED';for (var i = 0; i < 100; i++) {  try {    var v = obj[0];    result = 'Wrong value ' + v + ' at iteration ' + i;    break;  } catch (e) {    /* pass */  }}result".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_accessor_check() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK
        .p()
        .construct(Some(test_indexed_interceptor_with_accessor_check), c"IndexedInterceptorWithAccessorCheck".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_accessor_check() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK.p().construct(
        Some(test_indexed_interceptor_with_accessor_check),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithAccessorCheck".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK.p());
}

pub unsafe fn test_indexed_interceptor_with_different_indices() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"try {  for (var i = 0; i < 100; i++) {    var v = obj[i];    if (v != i) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_different_indices() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES.p().construct(
        Some(test_indexed_interceptor_with_different_indices),
        c"IndexedInterceptorWithDifferentIndices".p(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_different_indices() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES.p().construct(
        Some(test_indexed_interceptor_with_different_indices),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithDifferentIndices".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES.p());
}

pub unsafe fn test_indexed_interceptor_with_negative_indices() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"try {  for (var i = 0; i < 100; i++) {    var expected = i;    var key = i;    if (i == 25) {       key = -1;       expected = undefined;    }    if (i == 50) {       /* probe minimal Smi number on 32-bit platforms */       key = -(1 << 30);       expected = undefined;    }    if (i == 75) {       /* probe minimal Smi number on 64-bit platforms */       key = 1 << 31;       expected = undefined;    }    var v = obj[key];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_negative_indices() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES
        .p()
        .construct(Some(test_indexed_interceptor_with_negative_indices), c"IndexedInterceptorWithNegativeIndices".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_negative_indices() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES.p().construct(
        Some(test_indexed_interceptor_with_negative_indices),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithNegativeIndices".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES.p());
}

pub unsafe fn test_indexed_interceptor_with_not_smi_lookup() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"try {  for (var i = 0; i < 100; i++) {    var expected = i;    var key = i;    if (i == 50) {       key = 'foobar';       expected = undefined;    }    var v = obj[key];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_not_smi_lookup() {
    REGISTER_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP
        .p()
        .construct(Some(test_indexed_interceptor_with_not_smi_lookup), c"IndexedInterceptorWithNotSmiLookup".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_not_smi_lookup() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP.p().construct(
        Some(test_indexed_interceptor_with_not_smi_lookup),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorWithNotSmiLookup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP.p());
}

pub unsafe fn test_indexed_interceptor_going_megamorphic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"var original = obj;try {  for (var i = 0; i < 100; i++) {    var expected = i;    if (i == 50) {       obj = {50: 'foobar'};       expected = 'foobar';    }    var v = obj[i];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;    if (i == 50) obj = original;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_going_megamorphic() {
    REGISTER_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC
        .p()
        .construct(Some(test_indexed_interceptor_going_megamorphic), c"IndexedInterceptorGoingMegamorphic".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_going_megamorphic() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC.p().construct(
        Some(test_indexed_interceptor_going_megamorphic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorGoingMegamorphic".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC.p());
}

pub unsafe fn test_indexed_interceptor_receiver_turning_smi() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"var original = obj;try {  for (var i = 0; i < 100; i++) {    var expected = i;    if (i == 5) {       obj = 239;       expected = undefined;    }    var v = obj[i];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;    if (i == 5) obj = original;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_receiver_turning_smi() {
    REGISTER_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI
        .p()
        .construct(Some(test_indexed_interceptor_receiver_turning_smi), c"IndexedInterceptorReceiverTurningSmi".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_receiver_turning_smi() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI.p().construct(
        Some(test_indexed_interceptor_receiver_turning_smi),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorReceiverTurningSmi".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI.p());
}

pub unsafe fn test_indexed_interceptor_on_proto() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(identity_indexed_property_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let code = c"var o = {__proto__: obj};try {  for (var i = 0; i < 100; i++) {    var v = o[i];    if (v != i) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".p();
    expect_string(code, c"PASSED".p());
}

pub static REGISTER_INDEXED_INTERCEPTOR_ON_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_on_proto() {
    REGISTER_INDEXED_INTERCEPTOR_ON_PROTO
        .p()
        .construct(Some(test_indexed_interceptor_on_proto), c"IndexedInterceptorOnProto".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_ON_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_on_proto() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_ON_PROTO.p().construct(
        Some(test_indexed_interceptor_on_proto),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorOnProto".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_ON_PROTO.p());
}

pub unsafe fn check_indexed_interceptor_has_ic(
    getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    source: Ptr<i8>,
    expected: i32,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        getter,
        None,
        query,
        None,
        None,
        Local::from_local(v8_str(c"data".p())),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let value = compile_run_str(source);
    check_eq!(
        expected,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"expected == value->Int32Value(context.local()).FromJust()"
    );
}

pub static INDEXED_QUERY_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn indexed_query_callback(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    *INDEXED_QUERY_COUNTER.p().m() = (*INDEXED_QUERY_COUNTER.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn indexed_query_callback_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    indexed_query_callback(p0, Ptr::new(p1)) as u32
}

pub unsafe fn index_has_ic_query_absent(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    let isolate = CcTest::isolate();
    check_eq!(isolate, info.get_isolate(), c"isolate == info.GetIsolate()");
    // TODO(ishell): the PropertyAttributes::ABSENT is not exposed in the Api,
    // so it can't be officially returned. We should fix the tests instead.
    Ptr::to(&mut info.get_return_value()).set_i32(ABSENT as i32);
    Intercepted::No
}

pub unsafe fn index_has_ic_query_absent_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    index_has_ic_query_absent(p0, Ptr::new(p1)) as u32
}

pub unsafe fn test_indexed_interceptor_has_ic() {
    *INDEXED_QUERY_COUNTER.p().m() = 0;
    check_indexed_interceptor_has_ic(
        None,
        Some(indexed_query_callback_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  i in o;}".p(),
        0,
    );
    check_eq!(1000, *INDEXED_QUERY_COUNTER.p(), c"1000 == indexed_query_counter");
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic() {
    REGISTER_INDEXED_INTERCEPTOR_HAS_IC
        .p()
        .construct(Some(test_indexed_interceptor_has_ic), c"IndexedInterceptorHasIC".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC.p().construct(
        Some(test_indexed_interceptor_has_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorHasIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_absent() {
    // has_ic_query<uint32_t, v8::internal::ABSENT>,
    check_indexed_interceptor_has_ic(
        None,
        Some(index_has_ic_query_absent_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".p(),
        0,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_absent() {
    REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT
        .p()
        .construct(Some(test_indexed_interceptor_has_ic_query_absent), c"IndexedInterceptorHasICQueryAbsent".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_absent() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p().construct(
        Some(test_indexed_interceptor_has_ic_query_absent),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorHasICQueryAbsent".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_none() {
    check_indexed_interceptor_has_ic(
        None,
        Some(has_ic_query_plain_u32_none),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".p(),
        1000,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_none() {
    REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE
        .p()
        .construct(Some(test_indexed_interceptor_has_ic_query_none), c"IndexedInterceptorHasICQueryNone".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_none() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE.p().construct(
        Some(test_indexed_interceptor_has_ic_query_none),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorHasICQueryNone".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_getter() {
    check_indexed_interceptor_has_ic(
        Some(identity_indexed_property_getter_plain),
        None,
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".p(),
        1000,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_getter() {
    REGISTER_INDEXED_INTERCEPTOR_HAS_IC_GETTER
        .p()
        .construct(Some(test_indexed_interceptor_has_ic_getter), c"IndexedInterceptorHasICGetter".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_getter() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_GETTER.p().construct(
        Some(test_indexed_interceptor_has_ic_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorHasICGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_GETTER.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_getter() {
    check_indexed_interceptor_has_ic(
        Some(identity_indexed_property_getter_plain),
        Some(has_ic_query_plain_u32_absent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".p(),
        0,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_getter() {
    REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER
        .p()
        .construct(Some(test_indexed_interceptor_has_ic_query_getter), c"IndexedInterceptorHasICQueryGetter".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_getter() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER.p().construct(
        Some(test_indexed_interceptor_has_ic_query_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorHasICQueryGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_toggle() {
    check_indexed_interceptor_has_ic(
        Some(identity_indexed_property_getter_plain),
        Some(has_ic_query_toggle_plain_u32),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".p(),
        500,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_toggle() {
    REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE
        .p()
        .construct(Some(test_indexed_interceptor_has_ic_query_toggle), c"IndexedInterceptorHasICQueryToggle".p());
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_toggle() {
    REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p().construct(
        Some(test_indexed_interceptor_has_ic_query_toggle),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"IndexedInterceptorHasICQueryToggle".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p());
}

pub unsafe fn no_block_getter_x(name: Local<Name>, p2: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn no_block_getter_x_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    no_block_getter_x(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn no_block_getter_i(index: u32, p2: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted { Intercepted::No }

pub unsafe fn no_block_getter_i_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    no_block_getter_i(p0, Ptr::new(p1)) as u32
}

pub unsafe fn p_deleter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    if !Ptr::to(&mut name.equals(info.get_isolate().get_current_context(), Local::from_local(v8_str(c"foo".p()))))
        .from_just_move()
    {
        return Intercepted::No;
    }
    // Intercepted, but property deletion failed.
    Ptr::to(&mut info.get_return_value()).set_bool(false);
    Intercepted::Yes
}

pub unsafe fn p_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    p_deleter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn i_deleter(index: u32, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    if index != 2 {
        return Intercepted::No;
    }
    // Intercepted, but property deletion failed.
    Ptr::to(&mut info.get_return_value()).set_bool(false);
    Intercepted::Yes
}

pub unsafe fn i_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    i_deleter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn test_deleter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        Some(p_deleter_plain),
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    obj.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(no_block_getter_i_plain),
        None,
        None,
        Some(i_deleter_plain),
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"k".p())),
        Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"k.foo = 'foo';k.bar = 'bar';k[2] = 2;k[4] = 4;".p());
    check!(
        Ptr::to(&mut v8_compile_str(c"delete k.foo".p()).run(context.local())).to_local_checked().is_false(),
        c"v8_compile(\"delete k.foo\") ->Run(context.local()) .ToLocalChecked() ->IsFalse()"
    );
    check!(
        Ptr::to(&mut v8_compile_str(c"delete k.bar".p()).run(context.local())).to_local_checked().is_true(),
        c"v8_compile(\"delete k.bar\") ->Run(context.local()) .ToLocalChecked() ->IsTrue()"
    );
    check!(Ptr::to(&mut Ptr::to(&mut v8_compile_str(c"k.foo".p()).run(context.local())).to_local_checked().equals(context.local(), Local::from_local(v8_str(c"foo".p())))).from_just_move(), c"v8_compile(\"k.foo\") ->Run(context.local()) .ToLocalChecked() ->Equals(context.local(), v8_str(\"foo\")) .FromJust()");
    check!(
        Ptr::to(&mut v8_compile_str(c"k.bar".p()).run(context.local())).to_local_checked().is_undefined(),
        c"v8_compile(\"k.bar\") ->Run(context.local()) .ToLocalChecked() ->IsUndefined()"
    );
    check!(
        Ptr::to(&mut v8_compile_str(c"delete k[2]".p()).run(context.local())).to_local_checked().is_false(),
        c"v8_compile(\"delete k[2]\") ->Run(context.local()) .ToLocalChecked() ->IsFalse()"
    );
    check!(
        Ptr::to(&mut v8_compile_str(c"delete k[4]".p()).run(context.local())).to_local_checked().is_true(),
        c"v8_compile(\"delete k[4]\") ->Run(context.local()) .ToLocalChecked() ->IsTrue()"
    );
    check!(Ptr::to(&mut Ptr::to(&mut v8_compile_str(c"k[2]".p()).run(context.local())).to_local_checked().equals(context.local(), Local::from_local_number(v8_num(2.0)))).from_just_move(), c"v8_compile(\"k[2]\") ->Run(context.local()) .ToLocalChecked() ->Equals(context.local(), v8_num(2)) .FromJust()");
    check!(
        Ptr::to(&mut v8_compile_str(c"k[4]".p()).run(context.local())).to_local_checked().is_undefined(),
        c"v8_compile(\"k[4]\")->Run(context.local()).ToLocalChecked()->IsUndefined()"
    );
}

pub static REGISTER_DELETER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_deleter() { REGISTER_DELETER.p().construct(Some(test_deleter), c"Deleter".p()); }

pub static REGISTER_TEST_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deleter() {
    REGISTER_TEST_DELETER.p().construct(
        Some(test_deleter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Deleter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETER.p());
}

pub unsafe fn get_k(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let context = info.get_isolate().get_current_context();
    if Ptr::to(&mut name.equals(context, Local::from_local(v8_str(c"foo".p())))).from_just_move()
        || Ptr::to(&mut name.equals(context, Local::from_local(v8_str(c"bar".p())))).from_just_move()
        || Ptr::to(&mut name.equals(context, Local::from_local(v8_str(c"baz".p())))).from_just_move()
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_undefined();
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn get_k_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    get_k(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn indexed_get_k(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if index == 0 || index == 1 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set_undefined();
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_get_k_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_get_k(p0, Ptr::new(p1)) as u32
}

pub unsafe fn named_enum(info: Ptr<PropertyCallbackInfo<Array>>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(info.get_isolate(), 3);
    let context = info.get_isolate().get_current_context();
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 0)),
            Local::from_local(v8_str(c"foo".p()))
        ))
        .from_just_move(),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"foo\")) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 1)),
            Local::from_local(v8_str(c"bar".p()))
        ))
        .from_just_move(),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"bar\")) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 2)),
            Local::from_local(v8_str(c"baz".p()))
        ))
        .from_just_move(),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_str(\"baz\")) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn named_enum_plain(p0: *const PropertyCallbackInfo<Array>) { named_enum(Ptr::new(p0)) }

pub unsafe fn indexed_enum(info: Ptr<PropertyCallbackInfo<Array>>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(info.get_isolate(), 2);
    let context = info.get_isolate().get_current_context();
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 0)),
            Local::from_local(v8_str(c"0".p()))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"0\")) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 1)),
            Local::from_local(v8_str(c"1".p()))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"1\")) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn indexed_enum_plain(p0: *const PropertyCallbackInfo<Array>) { indexed_enum(Ptr::new(p0)) }

pub unsafe fn test_enumerators() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(get_k_plain),
        None,
        None,
        None,
        Some(named_enum_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    obj.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(indexed_get_k_plain),
        None,
        None,
        None,
        Some(indexed_enum_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"k".p())),
        Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let result = compile_run_str(c"k[10] = 0;k.a = 0;k[5] = 0;k.b = 0;k[4294967294] = 0;k.c = 0;k[4294967295] = 0;k.d = 0;k[140000] = 0;k.e = 0;k[30000000000] = 0;k.f = 0;var result = [];for (var prop in k) {  result.push(prop);}result".p()).as_array_();
    // Check that we get all the property names returned including the
    // ones from the enumerators in the right order: indexed properties
    // in numerical order, indexed interceptor properties, named
    // properties in insertion order, named interceptor properties.
    // This order is not mandated by the spec, so this test is just
    // documenting our behavior.
    check_eq!(17, result.length(), c"17u == result->Length()");
    // Indexed properties.
    check!(Ptr::to(&mut v8_str(c"5".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 0)))).to_local_checked())).from_just_move(), c"v8_str(\"5\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 0)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"10".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 1)))).to_local_checked())).from_just_move(), c"v8_str(\"10\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 1)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"140000".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 2)))).to_local_checked())).from_just_move(), c"v8_str(\"140000\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 2)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"4294967294".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 3)))).to_local_checked())).from_just_move(), c"v8_str(\"4294967294\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 3)) .ToLocalChecked()) .FromJust()");
    // Indexed Interceptor properties
    check!(Ptr::to(&mut v8_str(c"0".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 4)))).to_local_checked())).from_just_move(), c"v8_str(\"0\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 4)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"1".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 5)))).to_local_checked())).from_just_move(), c"v8_str(\"1\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 5)) .ToLocalChecked()) .FromJust()");
    // Named properties in insertion order.
    check!(Ptr::to(&mut v8_str(c"a".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 6)))).to_local_checked())).from_just_move(), c"v8_str(\"a\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 6)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"b".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 7)))).to_local_checked())).from_just_move(), c"v8_str(\"b\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 7)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"c".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 8)))).to_local_checked())).from_just_move(), c"v8_str(\"c\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 8)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"4294967295".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 9)))).to_local_checked())).from_just_move(), c"v8_str(\"4294967295\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 9)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"d".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 10)))).to_local_checked())).from_just_move(), c"v8_str(\"d\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 10)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"e".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 11)))).to_local_checked())).from_just_move(), c"v8_str(\"e\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 11)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"30000000000".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 12)))).to_local_checked())).from_just_move(), c"v8_str(\"30000000000\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 12)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"f".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 13)))).to_local_checked())).from_just_move(), c"v8_str(\"f\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 13)) .ToLocalChecked()) .FromJust()");
    // Named interceptor properties.
    check!(Ptr::to(&mut v8_str(c"foo".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 14)))).to_local_checked())).from_just_move(), c"v8_str(\"foo\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 14)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"bar".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 15)))).to_local_checked())).from_just_move(), c"v8_str(\"bar\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 15)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut v8_str(c"baz".p()).equals(context.local(), Ptr::to(&mut result.get(context.local(), Local::from_local_integer(Integer::make(isolate, 16)))).to_local_checked())).from_just_move(), c"v8_str(\"baz\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 16)) .ToLocalChecked()) .FromJust()");
}

pub static REGISTER_ENUMERATORS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_enumerators() {
    REGISTER_ENUMERATORS.p().construct(Some(test_enumerators), c"Enumerators".p());
}

pub static REGISTER_TEST_ENUMERATORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators() {
    REGISTER_TEST_ENUMERATORS.p().construct(
        Some(test_enumerators),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Enumerators".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS.p());
}

pub static CALL_IC_FUNCTION_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function_global() {
    rt::at_exit!(CALL_IC_FUNCTION_GLOBAL.p());
}

pub static CALL_IC_FUNCTION2_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function2_global() {
    rt::at_exit!(CALL_IC_FUNCTION2_GLOBAL.p());
}

pub static CALL_IC_FUNCTION3_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function3_global() {
    rt::at_exit!(CALL_IC_FUNCTION3_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Ptr::to(&mut v8_str(c"x".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(name)))
            .from_just_move(),
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set(CALL_IC_FUNCTION_GLOBAL.p());
    Intercepted::Yes
}

pub unsafe fn interceptor_call_ic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// This test should hit the call IC for the interceptor case.
pub unsafe fn test_interceptor_call_ic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_call_ic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let call_ic_function =
        Ptr::to(&mut v8_compile_str(c"function f(x) { return x + 1; }; f".p()).run(context.local())).to_local_checked();
    CALL_IC_FUNCTION_GLOBAL.p().reset_with_isolate(isolate, call_ic_function.p());
    let value = compile_run_str(c"var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(41);}".p());
    check_eq!(
        42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
    CALL_IC_FUNCTION_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_CALL_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic() {
    REGISTER_INTERCEPTOR_CALL_IC.p().construct(Some(test_interceptor_call_ic), c"InterceptorCallIC".p());
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC.p().construct(
        Some(test_interceptor_call_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC.p());
}

/// This test checks that if interceptor doesn't provide
/// a value, we can fetch regular value.
pub unsafe fn test_interceptor_call_ic_sees_others() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let value = compile_run_str(
        c"o.x = function f(x) { return x + 1; };var result = 0;for (var i = 0; i < 7; i++) {  result = o.x(41);}".p(),
    );
    check_eq!(
        42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_SEES_OTHERS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_sees_others() {
    REGISTER_INTERCEPTOR_CALL_IC_SEES_OTHERS
        .p()
        .construct(Some(test_interceptor_call_ic_sees_others), c"InterceptorCallICSeesOthers".p());
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_SEES_OTHERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_sees_others() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_SEES_OTHERS.p().construct(
        Some(test_interceptor_call_ic_sees_others),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICSeesOthers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_SEES_OTHERS.p());
}

pub static CALL_IC_FUNCTION4_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function4_global() {
    rt::at_exit!(CALL_IC_FUNCTION4_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter4(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Ptr::to(&mut v8_str(c"x".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(name)))
            .from_just_move(),
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set(CALL_IC_FUNCTION4_GLOBAL.p());
    Intercepted::Yes
}

pub unsafe fn interceptor_call_ic_getter4_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter4(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// This test checks that if interceptor provides a function,
/// even if we cached shadowed variant, interceptor's function
/// is invoked
pub unsafe fn test_interceptor_call_ic_cacheable_not_needed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_call_ic_getter4_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let call_ic_function4 =
        Ptr::to(&mut v8_compile_str(c"function f(x) { return x - 1; }; f".p()).run(context.local())).to_local_checked();
    CALL_IC_FUNCTION4_GLOBAL.p().reset_with_isolate(isolate, call_ic_function4.p());
    let value = compile_run_str(c"Object.getPrototypeOf(o).x = function(x) { return x + 1; };var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".p());
    check_eq!(
        41,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"41 == value->Int32Value(context.local()).FromJust()"
    );
    CALL_IC_FUNCTION4_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_cacheable_not_needed() {
    REGISTER_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED
        .p()
        .construct(Some(test_interceptor_call_ic_cacheable_not_needed), c"InterceptorCallICCacheableNotNeeded".p());
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_cacheable_not_needed() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED.p().construct(
        Some(test_interceptor_call_ic_cacheable_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICCacheableNotNeeded".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED.p());
}

/// Test the case when we stored cacheable lookup into
/// a stub, but it got invalidated later on
pub unsafe fn test_interceptor_call_ic_invalidated_cacheable() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Invoke it many times to compile a stub
    let value = compile_run_str(c"proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = function(x) { return x + 1; };for (var i = 0; i < 7; i++) {  o.y(42);}proto1.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".p());
    check_eq!(
        41 * 7,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"41 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_invalidated_cacheable() {
    REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE
        .p()
        .construct(Some(test_interceptor_call_ic_invalidated_cacheable), c"InterceptorCallICInvalidatedCacheable".p());
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_invalidated_cacheable() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE.p().construct(
        Some(test_interceptor_call_ic_invalidated_cacheable),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICInvalidatedCacheable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE.p());
}

/// This test checks that if interceptor doesn't provide a function,
/// cached constant function is used
pub unsafe fn test_interceptor_call_ic_constant_function_used() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.x = inc;var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".p());
    check_eq!(
        43,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"43 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_constant_function_used() {
    REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED
        .p()
        .construct(Some(test_interceptor_call_ic_constant_function_used), c"InterceptorCallICConstantFunctionUsed".p());
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_constant_function_used() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED.p().construct(
        Some(test_interceptor_call_ic_constant_function_used),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICConstantFunctionUsed".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED.p());
}

pub static CALL_IC_FUNCTION5_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function5_global() {
    rt::at_exit!(CALL_IC_FUNCTION5_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter5(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let isolate = info.get_isolate();
    if Ptr::to(&mut v8_str(c"x".p()).equals(isolate.get_current_context(), Local::from_local_name(name)))
        .from_just_move()
    {
        Ptr::to(&mut info.get_return_value()).set(CALL_IC_FUNCTION5_GLOBAL.p());
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_call_ic_getter5_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter5(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// This test checks that if interceptor provides a function,
/// even if we cached constant function, interceptor's function
/// is invoked
pub unsafe fn test_interceptor_call_ic_constant_function_not_needed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_call_ic_getter5_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let call_ic_function5 =
        Ptr::to(&mut v8_compile_str(c"function f(x) { return x - 1; }; f".p()).run(context.local())).to_local_checked();
    CALL_IC_FUNCTION5_GLOBAL.p().reset_with_isolate(isolate, call_ic_function5.p());
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.x = inc;var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".p());
    check_eq!(
        41,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"41 == value->Int32Value(context.local()).FromJust()"
    );
    CALL_IC_FUNCTION5_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_constant_function_not_needed() {
    REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED.p().construct(
        Some(test_interceptor_call_ic_constant_function_not_needed),
        c"InterceptorCallICConstantFunctionNotNeeded".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_constant_function_not_needed() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED.p().construct(
        Some(test_interceptor_call_ic_constant_function_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICConstantFunctionNotNeeded".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED.p());
}

pub static CALL_IC_FUNCTION6_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function6_global() {
    rt::at_exit!(CALL_IC_FUNCTION6_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter6(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let isolate = info.get_isolate();
    if Ptr::to(&mut v8_str(c"x".p()).equals(isolate.get_current_context(), Local::from_local_name(name)))
        .from_just_move()
    {
        Ptr::to(&mut info.get_return_value()).set(CALL_IC_FUNCTION6_GLOBAL.p());
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_call_ic_getter6_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter6(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Same test as above, except the code is wrapped in a function
/// to test the optimized compiler.
pub unsafe fn test_interceptor_call_ic_constant_function_not_needed_wrapped() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_call_ic_getter6_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let call_ic_function6 =
        Ptr::to(&mut v8_compile_str(c"function f(x) { return x - 1; }; f".p()).run(context.local())).to_local_checked();
    CALL_IC_FUNCTION6_GLOBAL.p().reset_with_isolate(isolate, call_ic_function6.p());
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.x = inc;function test() {  var result = 0;  for (var i = 0; i < 1000; i++) {    result = o.x(42);  }  return result;};%PrepareFunctionForOptimization(test);test();test();test();%OptimizeFunctionOnNextCall(test);test()".p());
    check_eq!(
        41,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"41 == value->Int32Value(context.local()).FromJust()"
    );
    CALL_IC_FUNCTION6_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_constant_function_not_needed_wrapped() {
    REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED.p().construct(
        Some(test_interceptor_call_ic_constant_function_not_needed_wrapped),
        c"InterceptorCallICConstantFunctionNotNeededWrapped".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_constant_function_not_needed_wrapped() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED.p().construct(
        Some(test_interceptor_call_ic_constant_function_not_needed_wrapped),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICConstantFunctionNotNeededWrapped".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED.p());
}

/// Test the case when we stored constant function into
/// a stub, but it got invalidated later on
pub unsafe fn test_interceptor_call_ic_invalidated_constant_function() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Invoke it many times to compile a stub
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = inc;for (var i = 0; i < 7; i++) {  o.y(42);}proto1.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".p());
    check_eq!(
        41 * 7,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"41 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_invalidated_constant_function() {
    REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION.p().construct(
        Some(test_interceptor_call_ic_invalidated_constant_function),
        c"InterceptorCallICInvalidatedConstantFunction".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_invalidated_constant_function() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION.p().construct(
        Some(test_interceptor_call_ic_invalidated_constant_function),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICInvalidatedConstantFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION.p());
}

/// Test the case when we stored constant function into
/// a stub, but it got invalidated later on due to override on
/// global object which is between interceptor and constant function' holders.
pub unsafe fn test_interceptor_call_ic_invalidated_constant_function_via_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Invoke it many times to compile a stub
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.__proto__ = this;this.__proto__.y = inc;for (var i = 0; i < 7; i++) {  if (o.y(42) != 43) throw 'oops: ' + o.y(42);}this.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".p());
    check_eq!(
        41 * 7,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"41 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_invalidated_constant_function_via_global() {
    REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL.p().construct(
        Some(test_interceptor_call_ic_invalidated_constant_function_via_global),
        c"InterceptorCallICInvalidatedConstantFunctionViaGlobal".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_invalidated_constant_function_via_global() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL.p().construct(
        Some(test_interceptor_call_ic_invalidated_constant_function_via_global),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICInvalidatedConstantFunctionViaGlobal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL.p());
}

/// Test the case when actual function to call sits on global object.
pub unsafe fn test_interceptor_call_ic_cached_from_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Now it should be ICed and keep a reference to parseFloat.
    let value = compile_run_str(c"try {  o.__proto__ = this;  for (var i = 0; i < 10; i++) {    var v = o.parseFloat('239');    if (v != 239) throw v;  }  var result = 0;  for (var i = 0; i < 10; i++) {    result += o.parseFloat('239');  }  result} catch(e) {  e};".p());
    check_eq!(
        239 * 10,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"239 * 10 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_cached_from_global() {
    REGISTER_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL
        .p()
        .construct(Some(test_interceptor_call_ic_cached_from_global), c"InterceptorCallICCachedFromGlobal".p());
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_cached_from_global() {
    REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL.p().construct(
        Some(test_interceptor_call_ic_cached_from_global),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorCallICCachedFromGlobal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL.p());
}

pub static KEYED_CALL_IC_FUNCTION_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_keyed_call_ic_function_global() {
    rt::at_exit!(KEYED_CALL_IC_FUNCTION_GLOBAL.p());
}

pub unsafe fn interceptor_keyed_call_ic_getter(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    ApiTestFuzzer::fuzz();
    if Ptr::to(&mut v8_str(c"x".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(name)))
        .from_just_move()
    {
        Ptr::to(&mut info.get_return_value()).set(KEYED_CALL_IC_FUNCTION_GLOBAL.p());
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_keyed_call_ic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_keyed_call_ic_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Test the case when we stored cacheable lookup into
/// a stub, but the function name changed (to another cacheable function).
pub unsafe fn test_interceptor_keyed_call_ic_key_change1() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"proto = new Object();proto.y = function(x) { return x + 1; };proto.z = function(x) { return x - 1; };o.__proto__ = proto;var result = 0;var method = 'y';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'z'; };  result += o[method](41);}".p());
    check_eq!(42 * 5 + 40 * 5, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_key_change1() {
    REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1
        .p()
        .construct(Some(test_interceptor_keyed_call_ic_key_change1), c"InterceptorKeyedCallICKeyChange1".p());
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_key_change1() {
    REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1.p().construct(
        Some(test_interceptor_keyed_call_ic_key_change1),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorKeyedCallICKeyChange1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1.p());
}

/// Test the case when we stored cacheable lookup into
/// a stub, but the function name changed (and the new function is present
/// both before and after the interceptor in the prototype chain).
pub unsafe fn test_interceptor_keyed_call_ic_key_change2() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_keyed_call_ic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"proto1".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let keyed_call_ic_function =
        Ptr::to(&mut v8_compile_str(c"function f(x) { return x - 1; }; f".p()).run(context.local())).to_local_checked();
    KEYED_CALL_IC_FUNCTION_GLOBAL.p().reset_with_isolate(isolate, keyed_call_ic_function.p());
    compile_run_str(c"o = new Object();proto2 = new Object();o.y = function(x) { return x + 1; };proto2.y = function(x) { return x + 2; };o.__proto__ = proto1;proto1.__proto__ = proto2;var result = 0;var method = 'x';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'y'; };  result += o[method](41);}".p());
    check_eq!(42 * 5 + 40 * 5, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
    KEYED_CALL_IC_FUNCTION_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_key_change2() {
    REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2
        .p()
        .construct(Some(test_interceptor_keyed_call_ic_key_change2), c"InterceptorKeyedCallICKeyChange2".p());
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_key_change2() {
    REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2.p().construct(
        Some(test_interceptor_keyed_call_ic_key_change2),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorKeyedCallICKeyChange2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2.p());
}

/// Same as InterceptorKeyedCallICKeyChange1 only the cacheable function sit
/// on the global object.
pub unsafe fn test_interceptor_keyed_call_ic_key_change_on_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"function inc(x) { return x + 1; };inc(1);function dec(x) { return x - 1; };dec(1);o.__proto__ = this;this.__proto__.x = inc;this.__proto__.y = dec;var result = 0;var method = 'x';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'y'; };  result += o[method](41);}".p());
    check_eq!(42 * 5 + 40 * 5, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_key_change_on_global() {
    REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL.p().construct(
        Some(test_interceptor_keyed_call_ic_key_change_on_global),
        c"InterceptorKeyedCallICKeyChangeOnGlobal".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_key_change_on_global() {
    REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL.p().construct(
        Some(test_interceptor_keyed_call_ic_key_change_on_global),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorKeyedCallICKeyChangeOnGlobal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL.p());
}

/// Test the case when actual function to call sits on global object.
pub unsafe fn test_interceptor_keyed_call_ic_from_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"function len(x) { return x.length; };o.__proto__ = this;var m = 'parseFloat';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) {    m = 'len';    saved_result = result;  };  result = o[m]('239');}".p());
    check_eq!(3, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"3 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
    check_eq!(239, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"saved_result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"239 == context->Global() ->Get(context.local(), v8_str(\"saved_result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_from_global() {
    REGISTER_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL
        .p()
        .construct(Some(test_interceptor_keyed_call_ic_from_global), c"InterceptorKeyedCallICFromGlobal".p());
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_from_global() {
    REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL.p().construct(
        Some(test_interceptor_keyed_call_ic_from_global),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorKeyedCallICFromGlobal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL.p());
}

/// Test the map transition before the interceptor.
pub unsafe fn test_interceptor_keyed_call_ic_map_change_before() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"proto".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var o = new Object();o.__proto__ = proto;o.method = function(x) { return x + 1; };var m = 'method';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) { o.method = function(x) { return x - 1; }; };  result += o[m](41);}".p());
    check_eq!(42 * 5 + 40 * 5, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_map_change_before() {
    REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE.p().construct(
        Some(test_interceptor_keyed_call_ic_map_change_before),
        c"InterceptorKeyedCallICMapChangeBefore".p(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_map_change_before() {
    REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE.p().construct(
        Some(test_interceptor_keyed_call_ic_map_change_before),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorKeyedCallICMapChangeBefore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE.p());
}

/// Test the map transition after the interceptor.
pub unsafe fn test_interceptor_keyed_call_ic_map_change_after() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::new());
    templ_o.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(no_block_getter_x_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"o".p())),
        Local::from_local_object(Ptr::to(&mut templ_o.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var proto = new Object();o.__proto__ = proto;proto.method = function(x) { return x + 1; };var m = 'method';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) { proto.method = function(x) { return x - 1; }; };  result += o[m](41);}".p());
    check_eq!(42 * 5 + 40 * 5, Ptr::to(&mut Ptr::to(&mut context.arrow().global().get(context.local(), Local::from_local(v8_str(c"result".p())))).to_local_checked().int32_value(context.local())).from_just_move(), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_map_change_after() {
    REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER
        .p()
        .construct(Some(test_interceptor_keyed_call_ic_map_change_after), c"InterceptorKeyedCallICMapChangeAfter".p());
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_map_change_after() {
    REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER.p().construct(
        Some(test_interceptor_keyed_call_ic_map_change_after),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorKeyedCallICMapChangeAfter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER.p());
}

pub static INTERCEPTOR_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_ic_ref_error_getter(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    if !*IS_BOOTSTRAPPING.p()
        && Ptr::to(&mut v8_str(c"x".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(name)))
            .from_just_move()
        && {
            let v = *INTERCEPTOR_CALL_COUNT.p();
            *INTERCEPTOR_CALL_COUNT.p().m() = v.wrapping_add(1);
            v
        } < 20
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set(CALL_IC_FUNCTION2_GLOBAL.p());
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_ic_ref_error_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_ic_ref_error_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// This test should hit load and call ICs for the interceptor case.
/// Once in a while, the interceptor will reply that a property was not
/// found in which case we should get a reference error.
pub unsafe fn test_interceptor_ic_reference_errors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_ic_ref_error_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    *IS_BOOTSTRAPPING.p().m() = true;
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    *IS_BOOTSTRAPPING.p().m() = false;
    let call_ic_function2 =
        Ptr::to(&mut v8_compile_str(c"function h(x) { return x; }; h".p()).run(context.local())).to_local_checked();
    CALL_IC_FUNCTION2_GLOBAL.p().reset_with_isolate(isolate, call_ic_function2.p());
    let mut value = compile_run_str(c"function f() {  for (var i = 0; i < 1000; i++) {    try { x; } catch(e) { return true; }  }  return false;};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    *INTERCEPTOR_CALL_COUNT.p().m() = 0;
    value = compile_run_str(c"function g() {  for (var i = 0; i < 1000; i++) {    try { x(42); } catch(e) { return true; }  }  return false;};g();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    CALL_IC_FUNCTION2_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_IC_REFERENCE_ERRORS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_ic_reference_errors() {
    REGISTER_INTERCEPTOR_IC_REFERENCE_ERRORS
        .p()
        .construct(Some(test_interceptor_ic_reference_errors), c"InterceptorICReferenceErrors".p());
}

pub static REGISTER_TEST_INTERCEPTOR_IC_REFERENCE_ERRORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_ic_reference_errors() {
    REGISTER_TEST_INTERCEPTOR_IC_REFERENCE_ERRORS.p().construct(
        Some(test_interceptor_ic_reference_errors),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorICReferenceErrors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_IC_REFERENCE_ERRORS.p());
}

pub static INTERCEPTOR_IC_EXCEPTION_GET_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_ic_exception_getter(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    if *IS_BOOTSTRAPPING.p() {
        return Intercepted::No;
    }
    if Ptr::to(&mut v8_str(c"x".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(name)))
        .from_just_move()
        && {
            *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p().m() = (*INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p()).wrapping_add(1);
            *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p()
        } < 20
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Ptr::to(&mut info.get_return_value()).set(CALL_IC_FUNCTION3_GLOBAL.p());
    }
    if *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p() == 20 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        info.get_isolate().throw_exception(Local::from_local_number(v8_num(42.0)));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_ic_exception_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_ic_exception_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Test interceptor load/call IC where the interceptor throws an
/// exception once in a while.
pub unsafe fn test_interceptor_ic_getter_exceptions() {
    *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p().m() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_ic_exception_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    *IS_BOOTSTRAPPING.p().m() = true;
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    *IS_BOOTSTRAPPING.p().m() = false;
    let call_ic_function3 =
        Ptr::to(&mut v8_compile_str(c"function h(x) { return x; }; h".p()).run(context.local())).to_local_checked();
    CALL_IC_FUNCTION3_GLOBAL.p().reset_with_isolate(isolate, call_ic_function3.p());
    let mut value = compile_run_str(c"function f() {  for (var i = 0; i < 100; i++) {    try { x; } catch(e) { return true; }  }  return false;};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p().m() = 0;
    value = compile_run_str(c"function f() {  for (var i = 0; i < 100; i++) {    try { x(42); } catch(e) { return true; }  }  return false;};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
    CALL_IC_FUNCTION3_GLOBAL.p().reset();
}

pub static REGISTER_INTERCEPTOR_IC_GETTER_EXCEPTIONS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_ic_getter_exceptions() {
    REGISTER_INTERCEPTOR_IC_GETTER_EXCEPTIONS
        .p()
        .construct(Some(test_interceptor_ic_getter_exceptions), c"InterceptorICGetterExceptions".p());
}

pub static REGISTER_TEST_INTERCEPTOR_IC_GETTER_EXCEPTIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_ic_getter_exceptions() {
    REGISTER_TEST_INTERCEPTOR_IC_GETTER_EXCEPTIONS.p().construct(
        Some(test_interceptor_ic_getter_exceptions),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorICGetterExceptions".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_IC_GETTER_EXCEPTIONS.p());
}

pub static INTERCEPTOR_IC_EXCEPTION_SET_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_ic_exception_setter(
    key: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    *INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p().m() = (*INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p()).wrapping_add(1);
    if *INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p() > 20 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        info.get_isolate().throw_exception(Local::from_local_number(v8_num(42.0)));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_ic_exception_setter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    interceptor_ic_exception_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

/// Test interceptor store IC where the interceptor throws an exception
/// once in a while.
pub unsafe fn test_interceptor_ic_setter_exceptions() {
    *INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p().m() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        Some(interceptor_ic_exception_setter_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), templ, Local::new()));
    let value = compile_run_str(c"function f() {  for (var i = 0; i < 100; i++) {    try { x = 42; } catch(e) { return true; }  }  return false;};f();".p());
    check!(value.boolean_value(isolate), c"value->BooleanValue(isolate)");
}

pub static REGISTER_INTERCEPTOR_IC_SETTER_EXCEPTIONS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_ic_setter_exceptions() {
    REGISTER_INTERCEPTOR_IC_SETTER_EXCEPTIONS
        .p()
        .construct(Some(test_interceptor_ic_setter_exceptions), c"InterceptorICSetterExceptions".p());
}

pub static REGISTER_TEST_INTERCEPTOR_IC_SETTER_EXCEPTIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_ic_setter_exceptions() {
    REGISTER_TEST_INTERCEPTOR_IC_SETTER_EXCEPTIONS.p().construct(
        Some(test_interceptor_ic_setter_exceptions),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"InterceptorICSetterExceptions".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_IC_SETTER_EXCEPTIONS.p());
}

/// Test that we ignore null interceptors.
pub unsafe fn test_null_named_interceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    templ.set_isolate(CcTest::isolate(), c"x".p(), Local::from_local_number(v8_num(42.0)), NONE);
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let value = compile_run_str(c"obj.x".p());
    check!(value.is_int32(), c"value->IsInt32()");
    check_eq!(
        42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_NULL_NAMED_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_null_named_interceptor() {
    REGISTER_NULL_NAMED_INTERCEPTOR.p().construct(Some(test_null_named_interceptor), c"NullNamedInterceptor".p());
}

pub static REGISTER_TEST_NULL_NAMED_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_null_named_interceptor() {
    REGISTER_TEST_NULL_NAMED_INTERCEPTOR.p().construct(
        Some(test_null_named_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NullNamedInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NULL_NAMED_INTERCEPTOR.p());
}

/// Test that we ignore null interceptors.
pub unsafe fn test_null_indexed_interceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    templ.set_isolate(CcTest::isolate(), c"42".p(), Local::from_local_number(v8_num(42.0)), NONE);
    let obj = Ptr::to(&mut templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    let value = compile_run_str(c"obj[42]".p());
    check!(value.is_int32(), c"value->IsInt32()");
    check_eq!(
        42,
        Ptr::to(&mut value.int32_value(context.local())).from_just_move(),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_NULL_INDEXED_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_null_indexed_interceptor() {
    REGISTER_NULL_INDEXED_INTERCEPTOR.p().construct(Some(test_null_indexed_interceptor), c"NullIndexedInterceptor".p());
}

pub static REGISTER_TEST_NULL_INDEXED_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_null_indexed_interceptor() {
    REGISTER_TEST_NULL_INDEXED_INTERCEPTOR.p().construct(
        Some(test_null_indexed_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NullIndexedInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NULL_INDEXED_INTERCEPTOR.p());
}

pub unsafe fn test_named_property_handler_getter_attributes() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    templ.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(interceptor_load_xic_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(
        &mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"obj".p())),
            Local::from_local_object(
                Ptr::to(
                    &mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()),
                )
                .to_local_checked(),
            ),
        ),
    )
    .from_just_move();
    expect_true(c"obj.x === 42".p());
    expect_true(c"!obj.propertyIsEnumerable('x')".p());
}

pub static REGISTER_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_property_handler_getter_attributes() {
    REGISTER_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES
        .p()
        .construct(Some(test_named_property_handler_getter_attributes), c"NamedPropertyHandlerGetterAttributes".p());
}

pub static REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_property_handler_getter_attributes() {
    REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES.p().construct(
        Some(test_named_property_handler_getter_attributes),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NamedPropertyHandlerGetterAttributes".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES.p());
}

pub unsafe fn test_regress256330() {
    if !V8_FLAGS.turbofan.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(context.isolate()));
    let templ = FunctionTemplate::make(
        context.isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"Bug".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"\"use strict\"; var o = new Bug;function f(o) { o.x = 10; };%PrepareFunctionForOptimization(f);f(o); f(o); f(o);%OptimizeFunctionOnNextCall(f);f(o);".p());
    let status = v8_run_int32value(v8_compile_str(c"%GetOptimizationStatus(f)".p()));
    let mask = optimization_status::IS_FUNCTION | optimization_status::OPTIMIZED;
    check_eq!(mask, status & mask, c"mask == status & mask");
}

pub static REGISTER_REGRESS256330: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress256330() {
    REGISTER_REGRESS256330.p().construct(Some(test_regress256330), c"Regress256330".p());
}

pub static REGISTER_TEST_REGRESS256330: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress256330() {
    REGISTER_TEST_REGRESS256330.p().construct(
        Some(test_regress256330),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Regress256330".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS256330.p());
}

pub unsafe fn test_optimized_interceptor_setter() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    // Initialize fields to avoid transitions later.
    compile_run_str(c"var obj = new Obj;obj.age = 0;obj.accessor_age = 42;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });%PrepareFunctionForOptimization(setAge);setAge(1);setAge(2);setAge(3);%OptimizeFunctionOnNextCall(setAge);setAge(4);".p());
    // All stores went through the interceptor.
    expect_int32(c"obj.interceptor_age".p(), 4);
    expect_int32(c"obj.accessor_age".p(), 42);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_setter() {
    REGISTER_OPTIMIZED_INTERCEPTOR_SETTER
        .p()
        .construct(Some(test_optimized_interceptor_setter), c"OptimizedInterceptorSetter".p());
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_setter() {
    REGISTER_TEST_OPTIMIZED_INTERCEPTOR_SETTER.p().construct(
        Some(test_optimized_interceptor_setter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"OptimizedInterceptorSetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_SETTER.p());
}

pub unsafe fn test_optimized_interceptor_getter() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    // Initialize fields to avoid transitions later.
    compile_run_str(c"var obj = new Obj;obj.age = 1;obj.accessor_age = 42;function getter() { return this.accessor_age; };function getAge() { return obj.interceptor_age; };Object.defineProperty(obj, 'interceptor_age', { get:getter });%PrepareFunctionForOptimization(getAge);getAge();getAge();getAge();%OptimizeFunctionOnNextCall(getAge);".p());
    // Access through interceptor.
    expect_int32(c"getAge()".p(), 1);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_getter() {
    REGISTER_OPTIMIZED_INTERCEPTOR_GETTER
        .p()
        .construct(Some(test_optimized_interceptor_getter), c"OptimizedInterceptorGetter".p());
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_getter() {
    REGISTER_TEST_OPTIMIZED_INTERCEPTOR_GETTER.p().construct(
        Some(test_optimized_interceptor_getter),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"OptimizedInterceptorGetter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_GETTER.p());
}

pub unsafe fn test_optimized_interceptor_field_read() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var obj = new Obj;obj.__proto__.interceptor_age = 42;obj.age = 100;function getAge() { return obj.interceptor_age; };%PrepareFunctionForOptimization(getAge);".p());
    expect_int32(c"getAge();".p(), 100);
    expect_int32(c"getAge();".p(), 100);
    expect_int32(c"getAge();".p(), 100);
    compile_run_str(c"%OptimizeFunctionOnNextCall(getAge);".p());
    // Access through interceptor.
    expect_int32(c"getAge();".p(), 100);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_READ: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_field_read() {
    REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_READ
        .p()
        .construct(Some(test_optimized_interceptor_field_read), c"OptimizedInterceptorFieldRead".p());
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_READ: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_field_read() {
    REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_READ.p().construct(
        Some(test_optimized_interceptor_field_read),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"OptimizedInterceptorFieldRead".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_READ.p());
}

pub unsafe fn test_optimized_interceptor_field_write() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Obj".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var obj = new Obj;obj.age = 100000;function setAge(i) { obj.age = i };%PrepareFunctionForOptimization(setAge);setAge(100);setAge(101);setAge(102);%OptimizeFunctionOnNextCall(setAge);setAge(103);".p());
    expect_int32(c"obj.age".p(), 100000);
    expect_int32(c"obj.interceptor_age".p(), 103);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_WRITE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_field_write() {
    REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_WRITE
        .p()
        .construct(Some(test_optimized_interceptor_field_write), c"OptimizedInterceptorFieldWrite".p());
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_WRITE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_field_write() {
    REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_WRITE.p().construct(
        Some(test_optimized_interceptor_field_write),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"OptimizedInterceptorFieldWrite".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_WRITE.p());
}

pub unsafe fn test_regress149912() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(context.isolate()));
    let templ = FunctionTemplate::make(
        context.isolate(),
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
    add_interceptor(templ, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"Bug".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"Number.prototype.__proto__ = new Bug; var x = 0; x.foo();".p());
}

pub static REGISTER_REGRESS149912: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress149912() {
    REGISTER_REGRESS149912.p().construct(Some(test_regress149912), c"Regress149912".p());
}

pub static REGISTER_TEST_REGRESS149912: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress149912() {
    REGISTER_TEST_REGRESS149912.p().construct(
        Some(test_regress149912),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Regress149912".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS149912.p());
}

pub unsafe fn test_regress625155() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(context.isolate()));
    let templ = FunctionTemplate::make(
        context.isolate(),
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
    add_interceptor(templ, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"Bug".p())),
        Local::from_local_function(Ptr::to(&mut templ.get_function(context.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(
        c"Number.prototype.__proto__ = new Bug;var x;x = 0xDEAD;x.boom = 0;x = 's';x.boom = 0;x = 1.5;x.boom = 0;".p(),
    );
}

pub static REGISTER_REGRESS625155: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress625155() {
    REGISTER_REGRESS625155.p().construct(Some(test_regress625155), c"Regress625155".p());
}

pub static REGISTER_TEST_REGRESS625155: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress625155() {
    REGISTER_TEST_REGRESS625155.p().construct(
        Some(test_regress625155),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Regress625155".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS625155.p());
}

pub unsafe fn test_regress125988() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let intercept = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(intercept, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"Intercept".p())),
        Local::from_local_function(Ptr::to(&mut intercept.get_function(env.local())).to_local_checked()),
    ))
    .from_just_move();
    compile_run_str(c"var a = new Object();var b = new Intercept();var c = new Object();c.__proto__ = b;b.__proto__ = a;a.x = 23;for (var i = 0; i < 3; i++) c.x;".p());
    expect_boolean(c"c.hasOwnProperty('x')".p(), false);
    expect_int32(c"c.x".p(), 23);
    compile_run_str(c"a.y = 42;for (var i = 0; i < 3; i++) c.x;".p());
    expect_boolean(c"c.hasOwnProperty('x')".p(), false);
    expect_int32(c"c.x".p(), 23);
    expect_boolean(c"c.hasOwnProperty('y')".p(), false);
    expect_int32(c"c.y".p(), 42);
}

pub static REGISTER_REGRESS125988: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress125988() {
    REGISTER_REGRESS125988.p().construct(Some(test_regress125988), c"Regress125988".p());
}

pub static REGISTER_TEST_REGRESS125988: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress125988() {
    REGISTER_TEST_REGRESS125988.p().construct(
        Some(test_regress125988),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Regress125988".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS125988.p());
}

pub unsafe fn indexed_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    let result = Array::make(info.get_isolate(), 1);
    Ptr::to(&mut result.set_u32(
        info.get_isolate().get_current_context(),
        0,
        Local::from_local_integer(Integer::make(info.get_isolate(), 7)),
    ))
    .from_just_move();
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn indexed_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    indexed_property_enumerator(Ptr::new(p0))
}

pub unsafe fn named_property_enumerator(info: Ptr<PropertyCallbackInfo<Array>>) {
    let result = Array::make(info.get_isolate(), 2);
    let context = info.get_isolate().get_current_context();
    Ptr::to(&mut result.set_u32(context, 0, Local::from_local(v8_str(c"x".p())))).from_just_move();
    Ptr::to(&mut result.set_u32(context, 1, Local::from_local_symbol(Symbol::get_iterator(info.get_isolate()))))
        .from_just_move();
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn named_property_enumerator_plain(p0: *const PropertyCallbackInfo<Array>) {
    named_property_enumerator(Ptr::new(p0))
}

pub unsafe fn test_get_own_property_names_with_interceptor() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::make(isolate, Local::new());
    obj_template.set_isolate(isolate, c"7".p(), Local::from_local_integer(Integer::make(isolate, 7)), NONE);
    obj_template.set_isolate(isolate, c"x".p(), Local::from_local_integer(Integer::make(isolate, 42)), NONE);
    obj_template.set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(indexed_property_enumerator_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    obj_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        Some(named_property_enumerator_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let global = context.arrow().global();
    Ptr::to(&mut global.set(
        context.local(),
        Local::from_local(v8_str(c"object".p())),
        Local::from_local_object(Ptr::to(&mut obj_template.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let mut result = compile_run_str(c"Object.getOwnPropertyNames(object)".p());
    check!(result.is_array(), c"result->IsArray()");
    let mut result_array = result.as_array_();
    check_eq!(2, result_array.length(), c"2u == result_array->Length()");
    check!(
        Ptr::to(&mut result_array.get_u32(context.local(), 0)).to_local_checked().is_string(),
        c"result_array->Get(context.local(), 0).ToLocalChecked()->IsString()"
    );
    check!(
        Ptr::to(&mut result_array.get_u32(context.local(), 1)).to_local_checked().is_string(),
        c"result_array->Get(context.local(), 1).ToLocalChecked()->IsString()"
    );
    check!(
        Ptr::to(
            &mut v8_str(c"7".p())
                .equals(context.local(), Ptr::to(&mut result_array.get_u32(context.local(), 0)).to_local_checked())
        )
        .from_just_move(),
        c"v8_str(\"7\") ->Equals(context.local(), result_array->Get(context.local(), 0).ToLocalChecked()) .FromJust()"
    );
    check!(
        Ptr::to(
            &mut v8_str(c"x".p())
                .equals(context.local(), Ptr::to(&mut result_array.get_u32(context.local(), 1)).to_local_checked())
        )
        .from_just_move(),
        c"v8_str(\"x\") ->Equals(context.local(), result_array->Get(context.local(), 1).ToLocalChecked()) .FromJust()"
    );
    result = compile_run_str(c"var ret = []; for (var k in object) ret.push(k); ret".p());
    check!(result.is_array(), c"result->IsArray()");
    result_array = result.as_array_();
    check_eq!(2, result_array.length(), c"2u == result_array->Length()");
    check!(
        Ptr::to(&mut result_array.get_u32(context.local(), 0)).to_local_checked().is_string(),
        c"result_array->Get(context.local(), 0).ToLocalChecked()->IsString()"
    );
    check!(
        Ptr::to(&mut result_array.get_u32(context.local(), 1)).to_local_checked().is_string(),
        c"result_array->Get(context.local(), 1).ToLocalChecked()->IsString()"
    );
    check!(
        Ptr::to(
            &mut v8_str(c"7".p())
                .equals(context.local(), Ptr::to(&mut result_array.get_u32(context.local(), 0)).to_local_checked())
        )
        .from_just_move(),
        c"v8_str(\"7\") ->Equals(context.local(), result_array->Get(context.local(), 0).ToLocalChecked()) .FromJust()"
    );
    check!(
        Ptr::to(
            &mut v8_str(c"x".p())
                .equals(context.local(), Ptr::to(&mut result_array.get_u32(context.local(), 1)).to_local_checked())
        )
        .from_just_move(),
        c"v8_str(\"x\") ->Equals(context.local(), result_array->Get(context.local(), 1).ToLocalChecked()) .FromJust()"
    );
    result = compile_run_str(c"Object.getOwnPropertySymbols(object)".p());
    check!(result.is_array(), c"result->IsArray()");
    result_array = result.as_array_();
    check_eq!(1, result_array.length(), c"1u == result_array->Length()");
    check!(Ptr::to(&mut Ptr::to(&mut result_array.get_u32(context.local(), 0)).to_local_checked().equals(context.local(), Local::from_local_symbol(Symbol::get_iterator(isolate)))).from_just_move(), c"result_array->Get(context.local(), 0) .ToLocalChecked() ->Equals(context.local(), v8::Symbol::GetIterator(isolate)) .FromJust()");
}

pub static REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_get_own_property_names_with_interceptor() {
    REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR
        .p()
        .construct(Some(test_get_own_property_names_with_interceptor), c"GetOwnPropertyNamesWithInterceptor".p());
}

pub static REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_own_property_names_with_interceptor() {
    REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR.p().construct(
        Some(test_get_own_property_names_with_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"GetOwnPropertyNamesWithInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR.p());
}

pub unsafe fn indexed_property_enumerator_exception(info: Ptr<PropertyCallbackInfo<Array>>) {
    info.get_isolate().throw_exception(Local::from_local_number(v8_num(42.0)));
}

pub unsafe fn indexed_property_enumerator_exception_plain(p0: *const PropertyCallbackInfo<Array>) {
    indexed_property_enumerator_exception(Ptr::new(p0))
}

pub unsafe fn test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::make(isolate, Local::new());
    obj_template.set_isolate(isolate, c"7".p(), Local::from_local_integer(Integer::make(isolate, 7)), NONE);
    obj_template.set_isolate(isolate, c"x".p(), Local::from_local_integer(Integer::make(isolate, 42)), NONE);
    // First just try a failing indexed interceptor.
    obj_template.set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(indexed_property_enumerator_exception_plain),
            Local::new(),
            property_handler_flags::NONE,
        ),
    ));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let global = context.arrow().global();
    Ptr::to(&mut global.set(
        context.local(),
        Local::from_local(v8_str(c"object".p())),
        Local::from_local_object(Ptr::to(&mut obj_template.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let mut result = compile_run_str(
        c"var result  = []; try {   for (var k in object) result .push(k);} catch (e) {  result  = e}result ".p(),
    );
    check!(!result.is_array(), c"!result->IsArray()");
    check!(
        Ptr::to(&mut v8_num(42.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(42)->Equals(context.local(), result).FromJust()"
    );
    result =
        compile_run_str(c"var result = [];try {   result = Object.keys(object);} catch (e) {  result = e;}result".p());
    check!(!result.is_array(), c"!result->IsArray()");
    check!(
        Ptr::to(&mut v8_num(42.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(42)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<
    RegisterThreadedTest,
> = rt::Global::zeroed();

pub unsafe fn start_register_get_own_property_names_with_indexed_interceptor_exceptions_regress4026() {
    REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p().construct(
        Some(test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026),
        c"GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026".p(),
    );
}

pub static REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026() {
    REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p().construct(
        Some(test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p());
}

pub unsafe fn named_property_enumerator_exception(info: Ptr<PropertyCallbackInfo<Array>>) {
    info.get_isolate().throw_exception(Local::from_local_number(v8_num(43.0)));
}

pub unsafe fn named_property_enumerator_exception_plain(p0: *const PropertyCallbackInfo<Array>) {
    named_property_enumerator_exception(Ptr::new(p0))
}

pub unsafe fn test_get_own_property_names_with_named_interceptor_exceptions_regress4026() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::make(isolate, Local::new());
    obj_template.set_isolate(isolate, c"7".p(), Local::from_local_integer(Integer::make(isolate, 7)), NONE);
    obj_template.set_isolate(isolate, c"x".p(), Local::from_local_integer(Integer::make(isolate, 42)), NONE);
    // First just try a failing indexed interceptor.
    obj_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        Some(named_property_enumerator_exception_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let global = context.arrow().global();
    Ptr::to(&mut global.set(
        context.local(),
        Local::from_local(v8_str(c"object".p())),
        Local::from_local_object(Ptr::to(&mut obj_template.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    let mut result = compile_run_str(
        c"var result = []; try {   for (var k in object) result.push(k);} catch (e) {  result = e}result".p(),
    );
    check!(!result.is_array(), c"!result->IsArray()");
    check!(
        Ptr::to(&mut v8_num(43.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(43)->Equals(context.local(), result).FromJust()"
    );
    result =
        compile_run_str(c"var result = [];try {   result = Object.keys(object);} catch (e) {  result = e;}result".p());
    check!(!result.is_array(), c"!result->IsArray()");
    check!(
        Ptr::to(&mut v8_num(43.0).equals(context.local(), result)).from_just_move(),
        c"v8_num(43)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<
    RegisterThreadedTest,
> = rt::Global::zeroed();

pub unsafe fn start_register_get_own_property_names_with_named_interceptor_exceptions_regress4026() {
    REGISTER_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p().construct(
        Some(test_get_own_property_names_with_named_interceptor_exceptions_regress4026),
        c"GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026".p(),
    );
}

pub static REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_get_own_property_names_with_named_interceptor_exceptions_regress4026() {
    REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p().construct(
        Some(test_get_own_property_names_with_named_interceptor_exceptions_regress4026),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreprocessExceptionTestConfig {
    pub bits: u8,
}

impl PreprocessExceptionTestConfig {
    #[inline(always)]
    pub unsafe fn query_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_query_should_throw(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn getter_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_getter_should_throw(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn descriptor_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_descriptor_should_throw(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }
}

impl PreprocessExceptionTestConfig {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }
}

pub unsafe fn get_pet_config<T: Copy, const N: u32>(
    info: Ptr<PropertyCallbackInfo<T>>,
) -> Ptr<PreprocessExceptionTestConfig>
where
    PropertyCallbackInfo<T>: GetIsolate,
{
    get_data::<PreprocessExceptionTestConfig, _, N>(info)
}

pub unsafe fn to_string(kind: ExceptionContext) -> Ptr<i8> {
    match kind {
        ExceptionContext::Unknown => c"Unknown".p(),
        ExceptionContext::Constructor => c"Constructor".p(),
        ExceptionContext::Operation => c"Operation".p(),
        ExceptionContext::AttributeGet => c"AttributeGet".p(),
        ExceptionContext::AttributeSet => c"AttributeSet".p(),
        ExceptionContext::IndexedQuery => c"IndexedQuery".p(),
        ExceptionContext::IndexedGetter => c"IndexedGetter".p(),
        ExceptionContext::IndexedDescriptor => c"IndexedDescriptor".p(),
        ExceptionContext::IndexedSetter => c"IndexedSetter".p(),
        ExceptionContext::IndexedDefiner => c"IndexedDefiner".p(),
        ExceptionContext::IndexedDeleter => c"IndexedDeleter".p(),
        ExceptionContext::NamedQuery => c"NamedQuery".p(),
        ExceptionContext::NamedGetter => c"NamedGetter".p(),
        ExceptionContext::NamedDescriptor => c"NamedDescriptor".p(),
        ExceptionContext::NamedSetter => c"NamedSetter".p(),
        ExceptionContext::NamedDefiner => c"NamedDefiner".p(),
        ExceptionContext::NamedDeleter => c"NamedDeleter".p(),
        ExceptionContext::NamedEnumerator => c"NamedEnumerator".p(),
    }
}

pub unsafe fn preprocess_exception_test_callback(info: ExceptionPropagationMessage) {
    let isolate = info.get_isolate();
    let exception = info.get_exception();
    let context = isolate.get_current_context();
    let message_key = v8_str(c"message".p());
    let message_value = Ptr::to(
        &mut Ptr::to(&mut exception.get(context, Local::from_local(message_key))).to_local_checked().to_string(context),
    )
    .to_local_checked();
    rt::object!(interface_name = Utf8Value::construct(isolate, Local::from_local(info.get_interface_name())));
    rt::object!(property_name = Utf8Value::construct(isolate, Local::from_local(info.get_property_name())));
    rt::object!(message = Utf8Value::construct(isolate, Local::from_local(message_value)));
    rt::local!(buf, array<i8, 256>);
    snprintf(
        span::from_array_mut(buf),
        c"%s:%s:%s: %s".p(),
        rt::va!(
            (*interface_name).deref_mut(),
            (*property_name).deref_mut(),
            to_string(info.get_exception_context()),
            (*message).deref_mut()
        ),
    );
    IGNORE_STATIC.p().assign(Ptr::to(&mut exception.create_data_property(
        context,
        Local::from_local(message_key),
        Local::from_local(v8_str(buf.data_mut())),
    )));
}

pub unsafe fn check_message(try_catch: Ptr<TryCatch>, expected_message: Ptr<i8>) {
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    let message_key = v8_str(c"message".p());
    let isolate = Isolate::get_current();
    let context = isolate.get_current_context();
    let result =
        Ptr::to(&mut try_catch.exception().as_().get(context, Local::from_local(message_key))).to_local_checked();
    check!(result.is_string(), c"result->IsString()");
    rt::object!(message = Utf8Value::construct(isolate, Local::from_local(result.as_string())));
    // Compare as std::string in order to see a readable message on failure.
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(&mut rt::scoped(string::with_value((*message).deref_mut(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(expected_message, rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(_cmp, v8_fatal, c"std::string(*message) == std::string(expected_message)");
    try_catch.reset();
}

// Named interceptor callbacks.

pub unsafe fn pet_named_query(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    if get_pet_config::<_, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info).query_should_throw() {
        info.get_isolate().throw_error::<20, 20>(Ptr::new(rt::literal(b"Named query failed.\0")));
    } else {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
    }
    Intercepted::Yes
}

pub unsafe fn pet_named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    pet_named_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn pet_named_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if get_pet_config::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).getter_should_throw() {
        info.get_isolate().throw_error::<21, 21>(Ptr::new(rt::literal(b"Named getter failed.\0")));
    } else {
        Ptr::to(&mut info.get_return_value()).set_i32(153);
    }
    Intercepted::Yes
}

pub unsafe fn pet_named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_named_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn pet_named_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    info.get_isolate().throw_error::<21, 21>(Ptr::new(rt::literal(b"Named setter failed.\0")));
    Intercepted::Yes
}

pub unsafe fn pet_named_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_named_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn pet_named_deleter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    info.get_isolate().throw_error::<22, 22>(Ptr::new(rt::literal(b"Named deleter failed.\0")));
    Intercepted::Yes
}

pub unsafe fn pet_named_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_named_deleter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn pet_named_definer(
    name: Local<Name>,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    info.get_isolate().throw_error::<22, 22>(Ptr::new(rt::literal(b"Named definer failed.\0")));
    Intercepted::Yes
}

pub unsafe fn pet_named_definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    pet_named_definer(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn pet_named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_named_descriptor(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn pet_named_descriptor(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if get_pet_config::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).descriptor_should_throw() {
        info.get_isolate().throw_error::<25, 25>(Ptr::new(rt::literal(b"Named descriptor failed.\0")));
    } else {
        let isolate = info.get_isolate();
        let descriptor = Object::make(isolate);
        let ctx = isolate.get_current_context();
        let true_value = Boolean::make(isolate, true);
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"value".p())),
            Local::from_local_name(property),
        )));
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"writable".p())),
            Local::from_local_boolean(true_value),
        )));
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"enumerable".p())),
            Local::from_local_boolean(true_value),
        )));
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"configurable".p())),
            Local::from_local_boolean(true_value),
        )));
        Ptr::to(&mut info.get_return_value()).set_local(descriptor);
    }
    Intercepted::Yes
}

// Indexed interceptor callbacks.

pub unsafe fn pet_indexed_query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    if get_pet_config::<_, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info).query_should_throw() {
        info.get_isolate().throw_error::<22, 22>(Ptr::new(rt::literal(b"Indexed query failed.\0")));
    } else {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
    }
    Intercepted::Yes
}

pub unsafe fn pet_indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    pet_indexed_query(p0, Ptr::new(p1)) as u32
}

pub unsafe fn pet_indexed_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if get_pet_config::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).getter_should_throw() {
        info.get_isolate().throw_error::<23, 23>(Ptr::new(rt::literal(b"Indexed getter failed.\0")));
    } else {
        Ptr::to(&mut info.get_return_value()).set_i32(153);
    }
    Intercepted::Yes
}

pub unsafe fn pet_indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_indexed_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn pet_indexed_setter(
    index: u32,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    info.get_isolate().throw_error::<23, 23>(Ptr::new(rt::literal(b"Indexed setter failed.\0")));
    Intercepted::Yes
}

pub unsafe fn pet_indexed_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_indexed_setter(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn pet_indexed_deleter(index: u32, info: Ptr<PropertyCallbackInfo<Boolean>>) -> Intercepted {
    info.get_isolate().throw_error::<24, 24>(Ptr::new(rt::literal(b"Indexed deleter failed.\0")));
    Intercepted::Yes
}

pub unsafe fn pet_indexed_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_indexed_deleter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn pet_indexed_definer(
    index: u32,
    desc: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    info.get_isolate().throw_error::<24, 24>(Ptr::new(rt::literal(b"Indexed definer failed.\0")));
    Intercepted::Yes
}

pub unsafe fn pet_indexed_definer_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    pet_indexed_definer(p0, Ptr::new(p1), Ptr::new(p2)) as u32
}

pub unsafe fn pet_indexed_descriptor(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    if get_pet_config::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).descriptor_should_throw() {
        info.get_isolate().throw_error::<27, 27>(Ptr::new(rt::literal(b"Indexed descriptor failed.\0")));
    } else {
        let isolate = info.get_isolate();
        let descriptor = Object::make(isolate);
        let ctx = isolate.get_current_context();
        let true_value = Boolean::make(isolate, true);
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"value".p())),
            Local::from_local_integer(v8_uint(index)),
        )));
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"writable".p())),
            Local::from_local_boolean(true_value),
        )));
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"enumerable".p())),
            Local::from_local_boolean(true_value),
        )));
        IGNORE_STATIC.p().assign(Ptr::to(&mut descriptor.set(
            ctx,
            Local::from_local(v8_str(c"configurable".p())),
            Local::from_local_boolean(true_value),
        )));
        Ptr::to(&mut info.get_return_value()).set_local(descriptor);
    }
    Intercepted::Yes
}

pub unsafe fn pet_indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_indexed_descriptor(p0, Ptr::new(p1)) as u32
}

pub unsafe fn test_preprocess_exception_from_interceptors(
    isolate: Ptr<Isolate>,
    config: Ptr<PreprocessExceptionTestConfig>,
    ctx: Local<Context>,
    obj: Local<Object>,
    is_descriptor_callback_available: bool,
) {
    rt::object!(try_catch = TryCatch::construct(isolate));
    config.set_query_should_throw(true);
    config.set_getter_should_throw(true);
    config.set_descriptor_should_throw(true);
    //
    // Check query callbacks.
    //
    let mut expected = c"MyClass:foo:NamedQuery: Named query failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get_property_attributes(ctx, Local::from_local(v8_str(c"foo".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.has_own_property(ctx, Local::from_local(v8_str(c"foo".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.hasOwn(obj, 'foo');".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedQuery: Indexed query failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get_property_attributes(ctx, Local::from_local_integer(v8_uint(1)))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.has_own_property(ctx, Local::from_local(v8_str(c"1".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.hasOwn(obj, 1);".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedQuery: Indexed query failed.".p();
    IGNORE_STATIC
        .p()
        .assign(Ptr::to(&mut obj.get_property_attributes(ctx, Local::from_local_integer(v8_uint(0xfffffffe)))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.has_own_property(ctx, Local::from_local(v8_str(c"4294967294".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.hasOwn(obj, 0xfffffffe);".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedQuery: Named query failed.".p();
    IGNORE_STATIC
        .p()
        .assign(Ptr::to(&mut obj.get_property_attributes(ctx, Local::from_local_integer(v8_uint(0xffffffff)))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.has_own_property(ctx, Local::from_local(v8_str(c"4294967295".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.hasOwn(obj, 0xffffffff);".p())));
    check_message(try_catch, expected);
    //
    // Check getter callbacks.
    //
    expected = c"MyClass:foo:NamedGetter: Named getter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get(ctx, Local::from_local(v8_str(c"foo".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj.foo".p())));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj['foo']".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedGetter: Indexed getter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get(ctx, Local::from_local_integer(v8_uint(1)))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[1]".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedGetter: Indexed getter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get(ctx, Local::from_local_integer(v8_uint(0xfffffffe)))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[0xfffffffe]".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedGetter: Named getter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get(ctx, Local::from_local_integer(v8_uint(0xffffffff)))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[0xffffffff]".p())));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[4294967295]".p())));
    check_message(try_catch, expected);
    //
    // Check setter callbacks.
    //
    let value = Local::<Value>::from_local(v8_str(c"value".p()));
    expected = c"MyClass:foo:NamedSetter: Named setter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.set(ctx, Local::from_local(v8_str(c"foo".p())), value)));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj.foo = 42;".p())));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj['foo'] = 42;".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedSetter: Indexed setter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.set(ctx, Local::from_local_integer(v8_uint(1)), value)));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[1] = 42;".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedSetter: Indexed setter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.set(ctx, Local::from_local_integer(v8_uint(0xfffffffe)), value)));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[0xfffffffe] = 42;".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedSetter: Named setter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.set(ctx, Local::from_local_integer(v8_uint(0xffffffff)), value)));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"obj[0xffffffff] = 42;".p())));
    check_message(try_catch, expected);
    //
    // Check deleter callbacks.
    //
    expected = c"MyClass:foo:NamedDeleter: Named deleter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.delete(ctx, Local::from_local(v8_str(c"foo".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"delete obj.foo;".p())));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"delete obj['foo'];".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedDeleter: Indexed deleter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.delete(ctx, Local::from_local(v8_str(c"1".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"delete obj[1];".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedDeleter: Indexed deleter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.delete(ctx, Local::from_local(v8_str(c"4294967294".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"delete obj[0xfffffffe];".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedDeleter: Named deleter failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.delete(ctx, Local::from_local(v8_str(c"4294967295".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"delete obj[0xffffffff];".p())));
    check_message(try_catch, expected);
    //
    // Check descriptor callbacks.
    //
    expected = if is_descriptor_callback_available {
        c"MyClass:foo:NamedDescriptor: Named descriptor failed.".p()
    } else {
        c"MyClass:foo:NamedQuery: Named query failed.".p()
    };
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get_own_property_descriptor(ctx, Local::from_local(v8_str(c"foo".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 'foo');".p())));
    check_message(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:1:IndexedDescriptor: Indexed descriptor failed.".p()
    } else {
        c"MyClass:1:IndexedQuery: Indexed query failed.".p()
    };
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get_own_property_descriptor(ctx, Local::from_local(v8_str(c"1".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 1);".p())));
    check_message(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:4294967294:IndexedDescriptor: Indexed descriptor failed.".p()
    } else {
        c"MyClass:4294967294:IndexedQuery: Indexed query failed.".p()
    };
    IGNORE_STATIC
        .p()
        .assign(Ptr::to(&mut obj.get_own_property_descriptor(ctx, Local::from_local(v8_str(c"4294967294".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 0xfffffffe);".p())));
    check_message(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:4294967295:NamedDescriptor: Named descriptor failed.".p()
    } else {
        c"MyClass:4294967295:NamedQuery: Named query failed.".p()
    };
    IGNORE_STATIC
        .p()
        .assign(Ptr::to(&mut obj.get_own_property_descriptor(ctx, Local::from_local(v8_str(c"4294967295".p())))));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 0xffffffff);".p())));
    check_message(try_catch, expected);
    //
    // Check definer callbacks.
    //
    config.set_query_should_throw(false);
    config.set_getter_should_throw(false);
    config.set_descriptor_should_throw(false);
    let value = Local::<Value>::from_local(v8_str(c"value".p()));
    rt::object!(descriptor = PropertyDescriptor::construct_with_value(value));
    expected = c"MyClass:foo:NamedDefiner: Named definer failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_own_property(
        ctx,
        Local::from_local(v8_str(c"foo".p())),
        value,
        NONE,
    )));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_property(ctx, Local::from_local(v8_str(c"foo".p())), descriptor)));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.defineProperty(obj, 'foo', {});".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedDefiner: Indexed definer failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_own_property(
        ctx,
        Local::from_local(v8_str(c"1".p())),
        value,
        NONE,
    )));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_property(ctx, Local::from_local(v8_str(c"1".p())), descriptor)));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.defineProperty(obj, 1, {});".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedDefiner: Indexed definer failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_own_property(
        ctx,
        Local::from_local(v8_str(c"4294967294".p())),
        value,
        NONE,
    )));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_property(
        ctx,
        Local::from_local(v8_str(c"4294967294".p())),
        descriptor,
    )));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.defineProperty(obj, 0xfffffffe, {});".p())));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedDefiner: Named definer failed.".p();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_own_property(
        ctx,
        Local::from_local(v8_str(c"4294967295".p())),
        value,
        NONE,
    )));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.define_property(
        ctx,
        Local::from_local(v8_str(c"4294967295".p())),
        descriptor,
    )));
    check_message(try_catch, expected);
    IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_str(c"Object.defineProperty(obj, 0xffffffff, {});".p())));
    check_message(try_catch, expected);
}

/// Can't use THREADED_TEST because this test requires setting an exception
/// preprocessing callback which might be observable in other tests.
pub unsafe fn test_preprocess_exception_from_interceptors_without_descriptor_callback() {
    V8_FLAGS.experimental_report_exceptions_from_callbacks.set(true);
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctor = FunctionTemplate::make(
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
    ctor.set_class_name(v8_str(c"MyClass".p()));
    let obj_template = ctor.instance_template();
    isolate.set_exception_propagation_callback(Some(preprocess_exception_test_callback));
    let mut config = PreprocessExceptionTestConfig::new();
    obj_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
        Some(pet_named_getter_plain),
        Some(pet_named_setter_plain),
        Some(pet_named_query_plain),
        Some(pet_named_deleter_plain),
        /* enumerator */ None,
        Some(pet_named_definer_plain),
        /* descriptor */ None,
        Local::from_local_external(make_data(isolate, config.p().cast())),
        property_handler_flags::NONE,
    )));
    obj_template.set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(pet_indexed_getter_plain),
            Some(pet_indexed_setter_plain),
            Some(pet_indexed_query_plain),
            Some(pet_indexed_deleter_plain),
            /* enumerator */ None,
            Some(pet_indexed_definer_plain),
            /* descriptor */ None,
            Local::from_local_external(make_data(isolate, config.p().cast())),
            property_handler_flags::NONE,
        ),
    ));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let ctx = env.local();
    let obj = Ptr::to(&mut obj_template.new_instance(ctx)).to_local_checked();
    let global = ctx.global();
    Ptr::to(&mut global.set(ctx, Local::from_local(v8_str(c"obj".p())), Local::from_local_object(obj)))
        .from_just_move();
    let is_descriptor_callback_available = false;
    test_preprocess_exception_from_interceptors(isolate, config.p(), ctx, obj, is_descriptor_callback_available);
}

pub static REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITHOUT_DESCRIPTOR_CALLBACK: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_preprocess_exception_from_interceptors_without_descriptor_callback() {
    REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITHOUT_DESCRIPTOR_CALLBACK.p().construct(
        Some(test_preprocess_exception_from_interceptors_without_descriptor_callback),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PreprocessExceptionFromInterceptorsWithoutDescriptorCallback".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITHOUT_DESCRIPTOR_CALLBACK.p());
}

/// Can't use THREADED_TEST because this test requires setting an exception
/// preprocessing callback which might be observable in other tests.
pub unsafe fn test_preprocess_exception_from_interceptors_with_descriptor_callback() {
    V8_FLAGS.experimental_report_exceptions_from_callbacks.set(true);
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctor = FunctionTemplate::make(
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
    ctor.set_class_name(v8_str(c"MyClass".p()));
    let obj_template = ctor.instance_template();
    isolate.set_exception_propagation_callback(Some(preprocess_exception_test_callback));
    let mut config = PreprocessExceptionTestConfig::new();
    obj_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
        Some(pet_named_getter_plain),
        Some(pet_named_setter_plain),
        Some(pet_named_query_plain),
        Some(pet_named_deleter_plain),
        /* enumerator */ None,
        Some(pet_named_definer_plain),
        Some(pet_named_descriptor_plain),
        Local::from_local_external(make_data(isolate, config.p().cast())),
        property_handler_flags::NONE,
    )));
    obj_template.set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(pet_indexed_getter_plain),
            Some(pet_indexed_setter_plain),
            Some(pet_indexed_query_plain),
            Some(pet_indexed_deleter_plain),
            /* enumerator */ None,
            Some(pet_indexed_definer_plain),
            Some(pet_indexed_descriptor_plain),
            Local::from_local_external(make_data(isolate, config.p().cast())),
            property_handler_flags::NONE,
        ),
    ));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let ctx = env.local();
    let obj = Ptr::to(&mut obj_template.new_instance(ctx)).to_local_checked();
    let global = ctx.global();
    Ptr::to(&mut global.set(ctx, Local::from_local(v8_str(c"obj".p())), Local::from_local_object(obj)))
        .from_just_move();
    let is_descriptor_callback_available = true;
    test_preprocess_exception_from_interceptors(isolate, config.p(), ctx, obj, is_descriptor_callback_available);
}

pub static REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITH_DESCRIPTOR_CALLBACK: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_preprocess_exception_from_interceptors_with_descriptor_callback() {
    REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITH_DESCRIPTOR_CALLBACK.p().construct(
        Some(test_preprocess_exception_from_interceptors_with_descriptor_callback),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PreprocessExceptionFromInterceptorsWithDescriptorCallback".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITH_DESCRIPTOR_CALLBACK.p());
}

pub unsafe fn invoke_arg_and_maybe_throw_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    if info.length() > 0 && info.index(0).is_function() {
        let context = isolate.get_current_context();
        IGNORE_STATIC.p().assign(Ptr::to(&mut info.index(0).as_function().call(
            context,
            Local::from_local_object(context.global()),
            0,
            Ptr::null(),
        )));
    }
    if info.length() > 1 && info.index(1).is_true() {
        isolate.throw_error::<23, 23>(Ptr::new(rt::literal(b"Direct callback error.\0")));
    }
}

pub unsafe fn invoke_arg_and_maybe_throw_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    invoke_arg_and_maybe_throw_callback(Ptr::new(p0))
}

pub unsafe fn unwind_inner_stack_then_throw_getter(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    let ctx = isolate.get_current_context();
    Ptr::to(&mut compile_run_context(ctx, c"try { globalThis.stress_throw(); } catch {}".p())).to_local_checked();
    isolate.throw_error::<21, 21>(Ptr::new(rt::literal(b"After nested unwind.\0")));
    Intercepted::Yes
}

pub unsafe fn unwind_inner_stack_then_throw_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    unwind_inner_stack_then_throw_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn secondary_stack_fast_api_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
    secondary_stack_fast_api_callback(rt::same_bytes(p0), p1, *p2)
}

pub unsafe fn secondary_stack_fast_api_callback(receiver: Local<Object>, mode: i32, options: FastApiCallbackOptions) {
    let isolate = options.isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if mode == 1 || mode == 3 {
        let ctx = isolate.get_current_context();
        let holder_name: Ptr<i8> = if mode == 1 { c"interceptor_obj".p() } else { c"unwind_interceptor_obj".p() };
        let obj = Ptr::to(&mut ctx.global().get(ctx, Local::from_local(v8_str(holder_name)))).to_local_checked().as_();
        IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get(ctx, Local::from_local(v8_str(c"prop".p())))));
    } else if mode == 2 {
        isolate.throw_error::<16, 16>(Ptr::new(rt::literal(b"Fast API error.\0")));
    }
}

pub unsafe fn secondary_stack_slow_api_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = info.get_isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctx = isolate.get_current_context();
    let mode = Ptr::to(&mut info.index(0).int32_value(ctx)).from_just_move();
    check!(mode == 1 || mode == 3, c"mode == 1 || mode == 3");
    let holder_name: Ptr<i8> = if mode == 1 { c"interceptor_obj".p() } else { c"unwind_interceptor_obj".p() };
    let obj = Ptr::to(&mut ctx.global().get(ctx, Local::from_local(v8_str(holder_name)))).to_local_checked().as_();
    IGNORE_STATIC.p().assign(Ptr::to(&mut obj.get(ctx, Local::from_local(v8_str(c"prop".p())))));
}

pub unsafe fn secondary_stack_slow_api_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    secondary_stack_slow_api_callback(Ptr::new(p0))
}

pub unsafe fn run_preprocess_exception_on_wasm_secondary_stack_test(
    isolate: Ptr<Isolate>,
    reserved_pages: Ptr<rt::c_void>,
    reserve_size: usize,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    isolate.set_exception_propagation_callback(Some(preprocess_exception_test_callback));
    let ctor = FunctionTemplate::make(
        isolate,
        Some(invoke_arg_and_maybe_throw_callback_plain),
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
    ctor.set_class_name(v8_str(c"MyClass".p()));
    let mut pet_config = PreprocessExceptionTestConfig::new();
    pet_config.set_getter_should_throw(true);
    let interceptor_ctor = FunctionTemplate::make(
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
    interceptor_ctor.set_class_name(v8_str(c"InterceptorHolder".p()));
    interceptor_ctor.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(pet_named_getter_plain),
        None,
        None,
        None,
        None,
        Local::from_local_external(make_data(isolate, pet_config.p().cast())),
        property_handler_flags::NONE,
    )));
    let unwind_interceptor_ctor = FunctionTemplate::make(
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
    unwind_interceptor_ctor.set_class_name(v8_str(c"UnwindHolder".p()));
    unwind_interceptor_ctor.instance_template().set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(unwind_inner_stack_then_throw_getter_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    )));
    let mut c_func = CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), Object, i32>(
        Some(secondary_stack_fast_api_callback_plain),
        Int64Representation::Number,
    );
    let fast_api_tpl = FunctionTemplate::make(
        isolate,
        Some(secondary_stack_slow_api_callback_plain),
        Local::<Data>::from_local_value(Local::new()),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func.p(),
        0,
        0,
        0,
    );
    let ctx = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(context_scope = ContextScope::construct(ctx));
    let global = ctx.global();
    Ptr::to(&mut global.set(
        ctx,
        Local::from_local(v8_str(c"MyClass".p())),
        Local::from_local_function(Ptr::to(&mut ctor.get_function(ctx)).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut global.set(
        ctx,
        Local::from_local(v8_str(c"interceptor_obj".p())),
        Local::from_local_object(
            Ptr::to(&mut interceptor_ctor.instance_template().new_instance(ctx)).to_local_checked(),
        ),
    ))
    .from_just_move();
    Ptr::to(&mut global.set(
        ctx,
        Local::from_local(v8_str(c"unwind_interceptor_obj".p())),
        Local::from_local_object(
            Ptr::to(&mut unwind_interceptor_ctor.instance_template().new_instance(ctx)).to_local_checked(),
        ),
    ))
    .from_just_move();
    Ptr::to(&mut global.set(
        ctx,
        Local::from_local(v8_str(c"fast_api".p())),
        Local::from_local_function(Ptr::to(&mut fast_api_tpl.get_function(ctx)).to_local_checked()),
    ))
    .from_just_move();
    // 0: (externref) -> ()
    // 1: (externref, i32) -> i32
    // 2: (i32) -> ()
    // 3: (externref, externref) -> i32
    // 4: (i32) -> externref
    // probe(exn, s): charCodeAt(s, 0) + (try_table { throw exn },
    // charCodeAt(s, 0))
    // call_fast(mode): try_table (catch tag 0) { fast_api(mode) }
    Ptr::to(&mut compile_run_context(ctx, c"const vec = (...b) => [b.length, ...b];const str = s => vec(...Array.from(s, c => c.charCodeAt(0)));const bytes = new Uint8Array([  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,  1, ...vec(5,    0x60, 1, 0x6f, 0,    0x60, 2, 0x6f, 0x7f, 1, 0x7f,    0x60, 1, 0x7f, 0,    0x60, 2, 0x6f, 0x6f, 1, 0x7f,    0x60, 1, 0x7f, 1, 0x6f),  2, ...vec(3,    ...str('m'), ...str('tag'), 4, 0, 0,    ...str('wasm:js-string'), ...str('charCodeAt'), 0, 1,    ...str('m'), ...str('fast_api'), 0, 2),  3, ...vec(2, 3, 4),  7, ...vec(2,    ...str('probe'), 0, 2,    ...str('call_fast'), 0, 3),  10, ...vec(2,    ...vec(0,      0x20, 1, 0x41, 0, 0x10, 0,      0x02, 0x40, 0x1f, 0x40, 1, 0x02, 0,        0x20, 0, 0x08, 0,      0x0b, 0x0b,      0x20, 1, 0x41, 0, 0x10, 0,      0x6a, 0x0b),    ...vec(0,      0x02, 0x6f, 0x1f, 0x40, 1, 0x00, 0, 0,        0x20, 0, 0x10, 1,      0x0b, 0xd0, 0x6f, 0x0b, 0x0b))]);const mod = new WebAssembly.Module(bytes, {builtins: ['js-string']});const inst = new WebAssembly.Instance(mod, {  m: {tag: WebAssembly.JSTag, fast_api: globalThis.fast_api}});globalThis.probe_raw = inst.exports.probe;globalThis.promising_probe = WebAssembly.promising(inst.exports.probe);globalThis.promising_call_fast =    WebAssembly.promising(inst.exports.call_fast);".p())).to_local_checked();
    if !V8_FLAGS.liftoff_only.to_value() && !V8_FLAGS.disable_optimizing_compilers.to_value() {
        Ptr::to(&mut compile_run_context(ctx, c"%WasmTierUpFunction(globalThis.probe_raw);".p())).to_local_checked();
    }
    if !reserved_pages.is_null() {
        check!(
            get_platform_page_allocator().free_pages(reserved_pages, reserve_size),
            c"i::GetPlatformPageAllocator()->FreePages(reserved_pages, reserve_size)"
        );
    }
    // 1. Wasm `throw` caught locally on a JSPI secondary stack inside an API
    // callback must NOT trigger ExceptionPropagationCallback (nor run JS getters
    // that transition `s` into a ThinString mid-function).
    Ptr::to(&mut compile_run_context(ctx, c"globalThis.getter_ran = false;const key = {['A'.repeat(32)]: 1};const s = String.fromCharCode(...new Array(32).fill(65));%SimulateNewspaceFull();const exn = {  get message() {    ({})[s];    globalThis.getter_ran = true;    return 'wasm error';  }};globalThis.probe_result = -1;new MyClass(() => {  promising_probe(exn, s).then(v => {    globalThis.probe_result = v;  });}, false);".p())).to_local_checked();
    isolate.perform_microtask_checkpoint();
    check!(
        Ptr::to(&mut compile_run_context(ctx, c"!globalThis.getter_ran".p())).to_local_checked().boolean_value(isolate),
        c"CompileRun(ctx, \"!globalThis.getter_ran\") .ToLocalChecked() ->BooleanValue(isolate)"
    );
    check_eq!(
        130,
        Ptr::to(
            &mut Ptr::to(&mut compile_run_context(ctx, c"globalThis.probe_result".p()))
                .to_local_checked()
                .int32_value(ctx)
        )
        .from_just_move(),
        c"130 == CompileRun(ctx, \"globalThis.probe_result\") .ToLocalChecked() ->Int32Value(ctx) .FromJust()"
    );
    // 2. An exception thrown directly by the API callback on the central stack
    // after the JSPI call returns must still be preprocessed.
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        IGNORE_STATIC.p().assign(Ptr::to(&mut compile_run_context(
            ctx,
            c"new MyClass(() => promising_probe({message: 'inner'}, 'B'.repeat(32)),            true);".p(),
        )));
        check_message(try_catch, c":MyClass:Constructor: Direct callback error.".p());
    }
    // 3. An API interceptor invoked from C++ while the topmost V8 frame is on a
    // JSPI secondary stack must still have its direct exception preprocessed.
    Ptr::to(&mut compile_run_context(ctx, c"globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(1).then(e => {    globalThis.caught_msg = e.message;  });}, false);".p())).to_local_checked();
    isolate.perform_microtask_checkpoint();
    {
        let msg = Ptr::to(&mut compile_run_context(ctx, c"globalThis.caught_msg".p())).to_local_checked();
        rt::object!(utf8 = Utf8Value::construct(isolate, msg));
        let _cmp = cmp_eq_impl_string_2(
            Ptr::to(&mut rt::scoped(string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"InterceptorHolder:prop:NamedGetter: Named getter failed.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"std::string(*utf8) == std::string( \"InterceptorHolder:prop:NamedGetter: Named getter failed.\")"
        );
    }
    // 4. A direct ThrowError inside a Wasm Fast API call (WASM_TO_JS frame on the
    // JSPI secondary stack) must not crash or be misattributed to an outer API
    // callback.
    if V8_FLAGS.turbo_fast_api_calls.to_value() {
        Ptr::to(&mut compile_run_context(ctx, c"globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(2).then(e => {    globalThis.caught_msg = e.message;  });}, false);".p())).to_local_checked();
        isolate.perform_microtask_checkpoint();
        let msg = Ptr::to(&mut compile_run_context(ctx, c"globalThis.caught_msg".p())).to_local_checked();
        rt::object!(utf8 = Utf8Value::construct(isolate, msg));
        let _cmp = cmp_eq_impl_string_2(
            Ptr::to(&mut rt::scoped(string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"Fast API error.".p(), rt::zeroed!(allocator<i8>))).0),
        );
        rt::check!(_cmp, v8_fatal, c"std::string(*utf8) == std::string(\"Fast API error.\")");
    }
    // 5. Unwinding an inner secondary stack across a stack boundary via
    // unwind_and_find_handler() inside an API callback must restore
    // thread_local_top()->central_stack_sp to the outer secondary stack's entry
    // SP, so a subsequent direct throw from that API callback is still
    // preprocessed.
    {
        rt::object!(stress_switch = FlagScope::<bool>::construct(V8_FLAGS.p().stress_wasm_stack_switching.p(), true));
        Ptr::to(&mut compile_run_context(ctx, c"const stress_bytes = new Uint8Array([  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,  1, ...vec(1, 0x60, 0, 0),  3, ...vec(1, 0),  7, ...vec(1, ...str('stress_throw'), 0, 0),  10, ...vec(1, ...vec(0, 0x00, 0x0b))]);globalThis.stress_throw =    new WebAssembly.Instance(new WebAssembly.Module(stress_bytes))        .exports.stress_throw;globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(3).then(e => {    globalThis.caught_msg = e.message;  });}, false);".p())).to_local_checked();
        isolate.perform_microtask_checkpoint();
        let msg = Ptr::to(&mut compile_run_context(ctx, c"globalThis.caught_msg".p())).to_local_checked();
        rt::object!(utf8 = Utf8Value::construct(isolate, msg));
        let _cmp = cmp_eq_impl_string_2(
            Ptr::to(&mut rt::scoped(string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"UnwindHolder:prop:NamedGetter: After nested unwind.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"std::string(*utf8) == std::string(\"UnwindHolder:prop:NamedGetter: After nested unwind.\")"
        );
    }
    isolate.set_exception_propagation_callback(None);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSecondaryStackExceptionThread {
    pub base: SandboxableThread,
    pub reserved_pages: Ptr<rt::c_void>,
    pub reserve_size: usize,
}

rt::derives!(WasmSecondaryStackExceptionThread, base: SandboxableThread);

impl WasmSecondaryStackExceptionThread {
    #[inline]
    pub unsafe fn destroy(&self) { SandboxableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, reserved_pages: Ptr<rt::c_void>, reserve_size: usize) {
        SandboxableThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"WasmSecondaryStackExceptionThread".p(), 16 * 1024 * 1024)),
        );
        self.m().vptr = Ptr::new(rt::table!(WASM_SECONDARY_STACK_EXCEPTION_THREAD_VTABLE));
        self.m().reserved_pages = reserved_pages;
        self.m().reserve_size = reserve_size;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            run_preprocess_exception_on_wasm_secondary_stack_test(isolate, self.reserved_pages, self.reserve_size);
        }
        isolate.dispose();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSecondaryStackExceptionThreadVtable {
    pub destroy: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub delete: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub run: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WasmSecondaryStackExceptionThread),
    pub dispatch: unsafe fn(*mut WasmSecondaryStackExceptionThread),
}

impl rt::Destroy for WasmSecondaryStackExceptionThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSecondaryStackExceptionThread) {
        WasmSecondaryStackExceptionThread::destroy(&*this)
    }
}

pub static WASM_SECONDARY_STACK_EXCEPTION_THREAD_VTABLE: rt::Const<(
    rt::VTable<WasmSecondaryStackExceptionThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSecondaryStackExceptionThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

pub unsafe fn test_preprocess_exception_on_wasm_secondary_stack() {
    if V8_FLAGS.jitless.to_value() || FlagValues::WASM_JITLESS.to_value() {
        return;
    }
    V8_FLAGS.experimental_report_exceptions_from_callbacks.set(true);
    V8_FLAGS.allow_natives_syntax.set(true);
    V8_FLAGS.wasm_unsafe_fast_api_wrapper.set(true);
    // Test on a worker thread after freeing reserved pages above its stack,
    // placing the JSPI secondary stack at a higher address than the central stack
    // (reproducing crbug.com/575939904).
    let allocator = get_platform_page_allocator();
    let page_size = allocator.allocate_page_size();
    let reserve_size = (16i32 * 1024 * 1024) as usize;
    let reserved_pages =
        allocator.allocate_pages(Ptr::null(), reserve_size, page_size, PageAllocatorPermission::NoAccess);
    rt::object!(thread = WasmSecondaryStackExceptionThread::construct(reserved_pages, reserve_size));
    check!(thread.start(), c"thread.Start()");
    thread.join();
    // Also test with the JSPI secondary stack mapped below the main thread's
    // central stack.
    run_preprocess_exception_on_wasm_secondary_stack_test(CcTest::isolate(), Ptr::null(), 0);
}

pub static REGISTER_TEST_PREPROCESS_EXCEPTION_ON_WASM_SECONDARY_STACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_preprocess_exception_on_wasm_secondary_stack() {
    REGISTER_TEST_PREPROCESS_EXCEPTION_ON_WASM_SECONDARY_STACK.p().construct(
        Some(test_preprocess_exception_on_wasm_secondary_stack),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"PreprocessExceptionOnWasmSecondaryStack".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PREPROCESS_EXCEPTION_ON_WASM_SECONDARY_STACK.p());
}

pub unsafe fn build_wrapped_object(isolate: Ptr<Isolate>, data: Ptr<ShouldInterceptData>) -> Local<Object> {
    let templ = ObjectTemplate::make(isolate, Local::new());
    templ.set_internal_field_count(1);
    let instance = Ptr::to(&mut templ.new_instance(isolate.get_current_context())).to_local_checked();
    instance.set_aligned_pointer_in_internal_field(0, data.cast(), API_INTERCEPTOR_TAG);
    instance
}

pub unsafe fn get_wrapped_object(data: Local<Data>) -> Ptr<ShouldInterceptData> {
    data.as_value().as_().get_aligned_pointer_from_internal_field(0, API_INTERCEPTOR_TAG).cast()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShouldInterceptData {
    pub value: i32,
    pub should_intercept: bool,
}

pub unsafe fn should_named_getter_interceptor(
    name: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            should_named_getter_interceptor_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    let data = get_wrapped_object(info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>());
    if !data.should_intercept {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(data.value as f64));
    Intercepted::Yes
}

pub unsafe fn should_named_getter_interceptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    should_named_getter_interceptor(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn should_indexed_getter_interceptor(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            should_indexed_getter_interceptor_plain as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    let data = get_wrapped_object(info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>());
    if !data.should_intercept {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(data.value as f64));
    Intercepted::Yes
}

pub unsafe fn should_indexed_getter_interceptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    should_indexed_getter_interceptor(p0, Ptr::new(p1)) as u32
}

pub unsafe fn should_named_setter_interceptor(
    name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    check_return_value(
        info,
        rt::fn_address(
            should_named_setter_interceptor_plain
                as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    let data = get_wrapped_object(info.data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>());
    if !data.should_intercept {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    let context = info.get_isolate().get_current_context();
    if value.is_int32() {
        use_!(Use::new(Ptr::to(&mut value.int32_value(context).to(data.value.p()))));
    }
    Intercepted::Yes
}

pub unsafe fn should_named_setter_interceptor_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    should_named_setter_interceptor(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_non_masking_interceptor_own_property(with_setter: bool) {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    if with_setter {
        conf.setter = Some(should_named_setter_interceptor_plain);
    }
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, intercept_data.p()));
    interceptor_templ.set_handler(conf.p());
    let interceptor = Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(interceptor),
    ))
    .from_just_move();
    let i_interceptor = Utils::open_handle_object(interceptor.deref());
    compile_run_str(c"function get() { return obj.whatever; } function set(v) { obj.whatever = v; } function trainICs() {   for (var i = 0; i < 20; i++) {    var v = get();    set(v);  }}trainICs();".p());
    check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
    expect_int32(c"obj.whatever".p(), 239);
    expect_int32(c"get()".p(), 239);
    compile_run_str(c"obj.whatever = 4;".p());
    if with_setter {
        check_eq!(
            i_interceptor.map().number_of_own_descriptors(),
            0,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 0"
        );
        check_eq!(intercept_data.value, 4, c"intercept_data.value == 4");
        expect_int32(c"obj.whatever".p(), 4);
        // Store through IC should also trigger setter callback.
        compile_run_str(c"set(44);".p());
        check_eq!(intercept_data.value, 44, c"intercept_data.value == 44");
        expect_int32(c"obj.whatever".p(), 44);
    } else {
        // No interceptor setter -> store adds property to the receiver.
        check_eq!(
            i_interceptor.map().number_of_own_descriptors(),
            1,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 1"
        );
        check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
        // obj.whatever exists, thus it is not affected by the non-masking
        // interceptor.
        expect_int32(c"obj.whatever".p(), 4);
        // Stores through ICs should also store to the object.
        compile_run_str(c"trainICs(); set(55);".p());
        check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
        expect_int32(c"obj.whatever".p(), 55);
    }
    intercept_data.value = 1239;
    compile_run_str(c"delete obj.whatever;".p());
    expect_int32(c"obj.whatever".p(), 1239);
    expect_int32(c"get()".p(), 1239);
    if with_setter {
        // If the store is not intercepted then the property should be added to
        // receiver.
        intercept_data.should_intercept = false;
        check_eq!(
            i_interceptor.map().number_of_own_descriptors(),
            0,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 0"
        );
        // compile_run("obj.whatever = 257;");
        compile_run_str(c"set(257);".p());
        check_eq!(
            i_interceptor.map().number_of_own_descriptors(),
            1,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 1"
        );
        intercept_data.should_intercept = true;
        expect_int32(c"obj.whatever".p(), 257);
        check_eq!(intercept_data.value, 1239, c"intercept_data.value == 1239");
    }
}

pub unsafe fn test_non_masking_interceptor_with_setter_own_property() {
    test_non_masking_interceptor_own_property(true);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_with_setter_own_property() {
    REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_with_setter_own_property),
        c"NonMaskingInterceptorWithSetterOwnProperty".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_with_setter_own_property() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_with_setter_own_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorWithSetterOwnProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY.p());
}

pub unsafe fn test_non_masking_interceptor_without_setter_own_property() {
    test_non_masking_interceptor_own_property(false);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_without_setter_own_property() {
    REGISTER_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_without_setter_own_property),
        c"NonMaskingInterceptorWithoutSetterOwnProperty".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_without_setter_own_property() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_without_setter_own_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorWithoutSetterOwnProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY.p());
}

pub unsafe fn test_non_masking_interceptor_prototype_property(with_setter: bool) {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    if with_setter {
        conf.setter = Some(should_named_setter_interceptor_plain);
    }
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, intercept_data.p()));
    interceptor_templ.set_handler(conf.p());
    let interceptor = Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(interceptor),
    ))
    .from_just_move();
    // [[Get]]
    expect_int32(c"obj.whatever".p(), 239);
    compile_run_str(c"obj.__proto__ = {'whatever': 4};".p());
    expect_int32(c"obj.whatever".p(), 4);
    compile_run_str(c"delete obj.__proto__.whatever;".p());
    expect_int32(c"obj.whatever".p(), 239);
    // [[Set]]
    compile_run_str(c"obj.__proto__ = {'whatever': 77};".p());
    compile_run_str(c"obj.whatever = 5;".p());
    check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
    compile_run_str(c"delete obj.__proto__.whatever;".p());
    compile_run_str(c"obj.whatever = 7;".p());
    expect_int32(c"obj.whatever".p(), 7);
    // Regardless of the setter existence, the property was already added to
    // the receiver.
    check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
    if with_setter {
        // Delete property on receiver to make stores trigger the setter again.
        compile_run_str(c"delete obj.whatever;".p());
        compile_run_str(c"obj.whatever = 157;".p());
        check_eq!(intercept_data.value, 157, c"intercept_data.value == 157");
        expect_int32(c"obj.whatever".p(), 157);
        intercept_data.should_intercept = false;
        compile_run_str(c"obj.whatever = 257;".p());
    }
}

pub unsafe fn test_non_masking_interceptor_with_setter_prototype_property() {
    test_non_masking_interceptor_prototype_property(true);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_with_setter_prototype_property() {
    REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_with_setter_prototype_property),
        c"NonMaskingInterceptorWithSetterPrototypeProperty".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_with_setter_prototype_property() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_with_setter_prototype_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorWithSetterPrototypeProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY.p());
}

pub unsafe fn test_non_masking_interceptor_without_setter_prototype_property() {
    test_non_masking_interceptor_prototype_property(false);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_without_setter_prototype_property() {
    REGISTER_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_without_setter_prototype_property),
        c"NonMaskingInterceptorWithoutSetterPrototypeProperty".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_without_setter_prototype_property() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY.p().construct(
        Some(test_non_masking_interceptor_without_setter_prototype_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorWithoutSetterPrototypeProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY.p());
}

pub unsafe fn test_non_masking_interceptor_prototype_property_ic() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, intercept_data.p()));
    interceptor_templ.set_handler(conf.p());
    let interceptor = Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(interceptor),
    ))
    .from_just_move();
    compile_run_str(c"outer = {};outer.__proto__ = obj;function f(obj) {  var x;  for (var i = 0; i < 4; i++) {    x = obj.whatever;  }  return x;}".p());
    // Receiver == holder.
    compile_run_str(c"obj.__proto__ = null;".p());
    expect_int32(c"f(obj)".p(), 239);
    expect_int32(c"f(outer)".p(), 239);
    // Receiver != holder.
    compile_run_str(c"Object.setPrototypeOf(obj, {});".p());
    expect_int32(c"f(obj)".p(), 239);
    expect_int32(c"f(outer)".p(), 239);
    // Masked value on prototype.
    compile_run_str(c"obj.__proto__.whatever = 4;".p());
    compile_run_str(c"obj.__proto__.__proto__ = { 'whatever' : 5 };".p());
    expect_int32(c"f(obj)".p(), 4);
    expect_int32(c"f(outer)".p(), 4);
    // Masked value on prototype prototype.
    compile_run_str(c"delete obj.__proto__.whatever;".p());
    expect_int32(c"f(obj)".p(), 5);
    expect_int32(c"f(outer)".p(), 5);
    // Reset.
    compile_run_str(c"delete obj.__proto__.__proto__.whatever;".p());
    expect_int32(c"f(obj)".p(), 239);
    expect_int32(c"f(outer)".p(), 239);
    // Masked value on self.
    compile_run_str(c"obj.whatever = 4;".p());
    expect_int32(c"f(obj)".p(), 4);
    expect_int32(c"f(outer)".p(), 4);
    // Reset.
    compile_run_str(c"delete obj.whatever;".p());
    expect_int32(c"f(obj)".p(), 239);
    expect_int32(c"f(outer)".p(), 239);
    compile_run_str(c"outer.whatever = 4;".p());
    expect_int32(c"f(obj)".p(), 239);
    expect_int32(c"f(outer)".p(), 4);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_prototype_property_ic() {
    REGISTER_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC.p().construct(
        Some(test_non_masking_interceptor_prototype_property_ic),
        c"NonMaskingInterceptorPrototypePropertyIC".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_prototype_property_ic() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC.p().construct(
        Some(test_non_masking_interceptor_prototype_property_ic),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorPrototypePropertyIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC.p());
}

pub unsafe fn test_non_masking_interceptor_own_property_transition() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, intercept_data.p()));
    interceptor_templ.set_handler(conf.p());
    let interceptor = Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(interceptor),
    ))
    .from_just_move();
    // Need prototype property to force lookup failure during transition below.
    compile_run_str(c"Object.getPrototypeOf(obj).prop = 42;".p());
    compile_run_str(c"\n    Object.defineProperty(obj, \"prop\", {\n      get: function () {\n        return 139;\n      }\n    });\n  ".p());
    expect_int32(c"obj.prop".p(), 139);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_own_property_transition() {
    REGISTER_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION.p().construct(
        Some(test_non_masking_interceptor_own_property_transition),
        c"NonMaskingInterceptorOwnPropertyTransition".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_own_property_transition() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION.p().construct(
        Some(test_non_masking_interceptor_own_property_transition),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorOwnPropertyTransition".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION.p());
}

pub unsafe fn test_non_masking_indexed_interceptor_own_property() {
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = context.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut obj_data = rt::room!(ShouldInterceptData);
    obj_data.value = 239;
    obj_data.should_intercept = true;
    let mut proto_data = rt::room!(ShouldInterceptData);
    proto_data.value = 153;
    // The prototype's interceptor doesn't claim the property, so a regular get
    // still falls through to the receiver's non-masking interceptor. Its mere
    // presence is what must make the own-property lookup stop, though.
    proto_data.should_intercept = false;
    // Prototype object with a (masking) indexed interceptor.
    let proto_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(should_indexed_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, proto_data.p()));
    proto_templ.set_handler_indexed_property_handler_configuration(conf.p());
    let proto = Ptr::to(&mut proto_templ.new_instance(context.local())).to_local_checked();
    // Receiver object with a non-masking indexed interceptor.
    let obj_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(should_indexed_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, obj_data.p()));
    obj_templ.set_handler_indexed_property_handler_configuration(conf.p());
    let obj = Ptr::to(&mut obj_templ.new_instance(context.local())).to_local_checked();
    Ptr::to(&mut obj.set_prototype(context.local(), Local::from_local_object(proto))).from_just_move();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    // A second indexed interceptor on the prototype chain is *not* invisible (in
    // contrast to named interceptors). An own-property lookup that skips the
    // receiver's non-masking interceptor must not report the index as an own
    // property of the receiver.
    check!(!v8_run_bool(c"obj.hasOwnProperty(0);".p()), c"!v8_run_bool(\"obj.hasOwnProperty(0);\")");
    // The non-masking interceptor still serves the value via a regular lookup.
    expect_int32(c"obj[0]".p(), 239);
}

pub static REGISTER_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_indexed_interceptor_own_property() {
    REGISTER_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY.p().construct(
        Some(test_non_masking_indexed_interceptor_own_property),
        c"NonMaskingIndexedInterceptorOwnProperty".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_indexed_interceptor_own_property() {
    REGISTER_TEST_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY.p().construct(
        Some(test_non_masking_indexed_interceptor_own_property),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingIndexedInterceptorOwnProperty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY.p());
}

pub unsafe fn concat_named_property_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    // Return the property name concatenated with itself.
    Ptr::to(&mut info.get_return_value()).set_local(String::concat(
        info.get_isolate(),
        name.as_string(),
        name.as_string(),
    ));
    Intercepted::Yes
}

pub unsafe fn concat_named_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    concat_named_property_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn concat_indexed_property_getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    // Return the double value of the index.
    Ptr::to(&mut info.get_return_value()).set_local(v8_num(index.wrapping_add(index) as f64));
    Intercepted::Yes
}

pub unsafe fn concat_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    concat_indexed_property_getter(p0, Ptr::new(p1)) as u32
}

pub unsafe fn enum_callback_with_names(info: Ptr<PropertyCallbackInfo<Array>>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(info.get_isolate(), 4);
    let context = info.get_isolate().get_current_context();
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 0)),
            Local::from_local(v8_str(c"foo".p()))
        ))
        .from_just_move(),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"foo\")) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 1)),
            Local::from_local(v8_str(c"bar".p()))
        ))
        .from_just_move(),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"bar\")) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 2)),
            Local::from_local(v8_str(c"baz".p()))
        ))
        .from_just_move(),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_str(\"baz\")) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 3)),
            Local::from_local(v8_str(c"10".p()))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 3), v8_str(\"10\")) .FromJust()"
    );
    //  Create a holey array.
    check!(
        Ptr::to(&mut result.delete(context, Local::from_local_integer(Integer::make(info.get_isolate(), 1))))
            .from_just_move(),
        c"result->Delete(context, v8::Integer::New(info.GetIsolate(), 1)) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn enum_callback_with_names_plain(p0: *const PropertyCallbackInfo<Array>) {
    enum_callback_with_names(Ptr::new(p0))
}

pub unsafe fn enum_callback_with_indices(info: Ptr<PropertyCallbackInfo<Array>>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(info.get_isolate(), 4);
    let context = info.get_isolate().get_current_context();
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 0)),
            Local::from_local_number(v8_num(1e01))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_num(10)) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 1)),
            Local::from_local_number(v8_num(11.0))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_num(11)) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 2)),
            Local::from_local_number(v8_num(12.0))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_num(12)) .FromJust()"
    );
    check!(
        Ptr::to(&mut result.set(
            context,
            Local::from_local_integer(Integer::make(info.get_isolate(), 3)),
            Local::from_local_number(v8_num(14.0))
        ))
        .from_just_move(),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 3), v8_num(14)) .FromJust()"
    );
    //  Create a holey array.
    check!(
        Ptr::to(&mut result.delete(context, Local::from_local_integer(Integer::make(info.get_isolate(), 1))))
            .from_just_move(),
        c"result->Delete(context, v8::Integer::New(info.GetIsolate(), 1)) .FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn enum_callback_with_indices_plain(p0: *const PropertyCallbackInfo<Array>) {
    enum_callback_with_indices(Ptr::new(p0))
}

pub unsafe fn restrictive_named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    restrictive_named_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn restrictive_named_query(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    // Only "foo" is enumerable.
    if Ptr::to(
        &mut v8_str(c"foo".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(property)),
    )
    .from_just_move()
    {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
        return Intercepted::Yes;
    }
    Ptr::to(&mut info.get_return_value()).set_i32(DONT_ENUM as i32);
    Intercepted::Yes
}

pub unsafe fn restrictive_indexed_query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    // Only index 2 and 12 are enumerable.
    if index == 2 || index == 12 {
        Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
        return Intercepted::Yes;
    }
    Ptr::to(&mut info.get_return_value()).set_i32(DONT_ENUM as i32);
    Intercepted::Yes
}

pub unsafe fn restrictive_indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    restrictive_indexed_query(p0, Ptr::new(p1)) as u32
}

/// Regression test for V8 bug 6627.
/// Object.keys() must return enumerable keys only.
pub unsafe fn test_enumerators_and_unenumerable_named_properties() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(concat_named_property_getter_plain),
        None,
        Some(restrictive_named_query_plain),
        None,
        Some(enum_callback_with_names_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    expect_int32(c"Object.getOwnPropertyNames(obj).length".p(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".p(), c"foo".p());
    expect_string(c"Object.getOwnPropertyNames(obj)[1]".p(), c"baz".p());
    expect_string(c"Object.getOwnPropertyNames(obj)[2]".p(), c"10".p());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".p());
    expect_false(c"Object.getOwnPropertyDescriptor(obj, 'baz').enumerable".p());
    expect_int32(c"Object.entries(obj).length".p(), 1);
    expect_string(c"Object.entries(obj)[0][0]".p(), c"foo".p());
    expect_string(c"Object.entries(obj)[0][1]".p(), c"foofoo".p());
    expect_int32(c"Object.keys(obj).length".p(), 1);
    expect_string(c"Object.keys(obj)[0]".p(), c"foo".p());
    expect_int32(c"Object.values(obj).length".p(), 1);
    expect_string(c"Object.values(obj)[0]".p(), c"foofoo".p());
}

pub static REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_unenumerable_named_properties() {
    REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES.p().construct(
        Some(test_enumerators_and_unenumerable_named_properties),
        c"EnumeratorsAndUnenumerableNamedProperties".p(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_unenumerable_named_properties() {
    REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES.p().construct(
        Some(test_enumerators_and_unenumerable_named_properties),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EnumeratorsAndUnenumerableNamedProperties".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES.p());
}

pub unsafe fn query_interceptor_for_foo_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_interceptor_for_foo(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn query_interceptor_for_foo(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    // Don't intercept anything except "foo."
    if !Ptr::to(
        &mut v8_str(c"foo".p()).equals(info.get_isolate().get_current_context(), Local::from_local_name(property)),
    )
    .from_just_move()
    {
        return Intercepted::No;
    }
    // "foo" is enumerable.
    Ptr::to(&mut info.get_return_value()).set_i32(NONE as i32);
    Intercepted::Yes
}

/// Test that calls to the query interceptor are independent of each
/// other.
pub unsafe fn test_enumerators_and_unenumerable_named_properties_without_set() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(concat_named_property_getter_plain),
        None,
        Some(query_interceptor_for_foo_plain),
        None,
        Some(enum_callback_with_names_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    expect_int32(c"Object.getOwnPropertyNames(obj).length".p(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".p(), c"foo".p());
    expect_string(c"Object.getOwnPropertyNames(obj)[1]".p(), c"baz".p());
    expect_string(c"Object.getOwnPropertyNames(obj)[2]".p(), c"10".p());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".p());
    expect_int32(c"Object.keys(obj).length".p(), 1);
}

pub static REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_unenumerable_named_properties_without_set() {
    REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET.p().construct(
        Some(test_enumerators_and_unenumerable_named_properties_without_set),
        c"EnumeratorsAndUnenumerableNamedPropertiesWithoutSet".p(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_unenumerable_named_properties_without_set() {
    REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET.p().construct(
        Some(test_enumerators_and_unenumerable_named_properties_without_set),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EnumeratorsAndUnenumerableNamedPropertiesWithoutSet".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET.p());
}

pub unsafe fn test_enumerators_and_unenumerable_indexed_properties() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler_indexed_property_handler_configuration(Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
        Some(concat_indexed_property_getter_plain),
        None,
        Some(restrictive_indexed_query_plain),
        None,
        Some(enum_callback_with_indices_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    expect_int32(c"Object.getOwnPropertyNames(obj).length".p(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".p(), c"10".p());
    expect_string(c"Object.getOwnPropertyNames(obj)[1]".p(), c"12".p());
    expect_string(c"Object.getOwnPropertyNames(obj)[2]".p(), c"14".p());
    expect_false(c"Object.getOwnPropertyDescriptor(obj, '10').enumerable".p());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, '12').enumerable".p());
    expect_int32(c"Object.entries(obj).length".p(), 1);
    expect_string(c"Object.entries(obj)[0][0]".p(), c"12".p());
    expect_int32(c"Object.entries(obj)[0][1]".p(), 24);
    expect_int32(c"Object.keys(obj).length".p(), 1);
    expect_string(c"Object.keys(obj)[0]".p(), c"12".p());
    expect_int32(c"Object.values(obj).length".p(), 1);
    expect_int32(c"Object.values(obj)[0]".p(), 24);
}

pub static REGISTER_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_unenumerable_indexed_properties() {
    REGISTER_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES.p().construct(
        Some(test_enumerators_and_unenumerable_indexed_properties),
        c"EnumeratorsAndUnenumerableIndexedProperties".p(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_unenumerable_indexed_properties() {
    REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES.p().construct(
        Some(test_enumerators_and_unenumerable_indexed_properties),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EnumeratorsAndUnenumerableIndexedProperties".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES.p());
}

pub unsafe fn test_enumerators_and_for_in() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::new());
    obj.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        Some(concat_named_property_getter_plain),
        None,
        Some(restrictive_named_query_plain),
        None,
        Some(named_enum_plain),
        Local::new(),
        property_handler_flags::NONE,
    )));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(Ptr::to(&mut obj.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    expect_int32(c"Object.getOwnPropertyNames(obj).length".p(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".p(), c"foo".p());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".p());
    compile_run_str(c"let concat = '';for(var prop in obj) {  concat += `key:${prop}:value:${obj[prop]}`;}".p());
    // Check that for...in only iterates over enumerable properties.
    expect_string(c"concat".p(), c"key:foo:value:foofoo".p());
}

pub static REGISTER_ENUMERATORS_AND_FOR_IN: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_for_in() {
    REGISTER_ENUMERATORS_AND_FOR_IN.p().construct(Some(test_enumerators_and_for_in), c"EnumeratorsAndForIn".p());
}

pub static REGISTER_TEST_ENUMERATORS_AND_FOR_IN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_for_in() {
    REGISTER_TEST_ENUMERATORS_AND_FOR_IN.p().construct(
        Some(test_enumerators_and_for_in),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"EnumeratorsAndForIn".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_FOR_IN.p());
}

pub unsafe fn database_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let context = info.get_isolate().get_current_context();
    let maybe_db = info.holder().get_real_named_property(context, Local::from_local(v8_str(c"db".p())));
    if maybe_db.is_empty() {
        return Intercepted::No;
    }
    let db = maybe_db.to_local_checked().as_();
    if !Ptr::to(&mut db.has(context, Local::from_local_name(name))).from_just_move() {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    Ptr::to(&mut info.get_return_value())
        .set_local(Ptr::to(&mut db.get(context, Local::from_local_name(name))).to_local_checked());
    Intercepted::Yes
}

pub unsafe fn database_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    database_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn database_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let context = info.get_isolate().get_current_context();
    if Ptr::to(&mut name.equals(context, Local::from_local(v8_str(c"db".p())))).from_just_move() {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    let db = Ptr::to(&mut info.holder().get_real_named_property(context, Local::from_local(v8_str(c"db".p()))))
        .to_local_checked()
        .as_();
    Ptr::to(&mut db.set(context, Local::from_local_name(name), value)).from_just_move();
    Intercepted::Yes
}

pub unsafe fn database_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    database_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_non_masking_interceptor_global_eval_regression() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let interceptor_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(database_getter_plain),
        Some(database_setter_plain),
        None,
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    interceptor_templ.set_handler(conf.p());
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"intercepted_1".p())),
        Local::from_local_object(Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"intercepted_2".p())),
        Local::from_local_object(Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    // Init dbs.
    compile_run_str(c"intercepted_1.db = {};intercepted_2.db = {};".p());
    expect_int32(c"var obj = intercepted_1;obj.x = 4;eval('obj.x');eval('obj.x');eval('obj.x');obj = intercepted_2;obj.x = 9;eval('obj.x');".p(), 9);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_global_eval_regression() {
    REGISTER_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION.p().construct(
        Some(test_non_masking_interceptor_global_eval_regression),
        c"NonMaskingInterceptorGlobalEvalRegression".p(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_global_eval_regression() {
    REGISTER_TEST_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION.p().construct(
        Some(test_non_masking_interceptor_global_eval_regression),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"NonMaskingInterceptorGlobalEvalRegression".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLike {
    pub data: vector<i32, allocator<i32>>,
    pub index_of_count: u32,
}

impl ArrayLike {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: vector::new(), index_of_count: 0 } }

    #[inline]
    pub unsafe fn destroy(&self) { self.data.destroy(); }

    #[inline]
    pub unsafe fn getter(index: u32, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        let data = get_data::<Self, _, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info).data.p();
        if (index as usize) < data.size() {
            Ptr::to(&mut info.get_return_value()).set_i32(*data.index_mut(index as usize));
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::getter(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn query(index: u32, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
        let data = get_data::<Self, _, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info).data.p();
        if (index as usize) < data.size() {
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::query(p0, Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn index_of(
        value: Local<Value>,
        mut start_index: u32,
        mut end_index: u32,
        in_out_length: Ptr<u32>,
        info: Ptr<PropertyCallbackInfo<()>>,
    ) -> u32 {
        let self_ = get_data::<Self, _, { PropertyCallbackInfo::<()>::CALLBACK_INFO_INDEX }>(info);
        self_.m().index_of_count = self_.index_of_count.wrapping_add(1);
        let context = info.get_isolate().get_current_context();
        let data = self_.data.p();
        let length = data.size() as u32;
        *in_out_length.m() = length;
        // This array contains only int32_t values.
        if !value.is_int32() {
            return MAX_UINT32;
        }
        let needle = Ptr::to(&mut value.to_int32(context)).to_local_checked().value();
        // Cap the indices, in case the builtin used arbitrary "length" value.
        start_index = start_index.min(length);
        end_index = end_index.min(length);
        let begin = data.begin_mut().add(start_index as isize);
        let end = data.begin_mut().add(end_index as isize);
        let iter = find_ptr_wrap_iter_4(begin, end, needle);
        if eq_wrap_iter(iter, data.end_mut()) {
            return MAX_UINT32;
        }
        distance(data.begin_mut(), iter) as u32
    }

    pub unsafe fn index_of_plain(
        p0: usize,
        p1: u32,
        p2: u32,
        p3: *mut u32,
        p4: *const PropertyCallbackInfo<()>,
    ) -> u32 {
        Self::index_of(rt::same_bytes(p0), p1, p2, Ptr::new(p3), Ptr::new(p4))
    }

    #[inline]
    pub unsafe fn length_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let self_ = get_data::<Self, _, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
        Ptr::to(&mut info.get_return_value()).set_u32(self_.data.size() as u32);
    }

    pub unsafe fn length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }
}

impl rt::Destroy for ArrayLike {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayLike) { ArrayLike::destroy(&*this) }
}

pub unsafe fn test_array_like_interceptor() {
    let isolate = CcTest::isolate();
    V8_FLAGS.fast_api_indexof.set(true);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let n: usize = 512;
    rt::scoped!(ArrayLike, array_like = ArrayLike::new());
    array_like.data.reserve(n);
    for i in 0..n {
        array_like.data.push_back_move((i + 15) as i32);
    }
    let interceptor_templ = ObjectTemplate::make(isolate, Local::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(ArrayLike::getter_plain),
        None,
        Some(ArrayLike::query_plain),
        None,
        None,
        Local::new(),
        property_handler_flags::NONE,
    );
    conf.index_of = Some(ArrayLike::index_of_plain);
    conf.data = Local::<Data>::from_local_external(make_data(isolate, array_like.p().cast()));
    interceptor_templ.set_handler_indexed_property_handler_configuration(conf.p());
    interceptor_templ.set_native_data_property(
        Local::from_local(v8_str(c"length".p())),
        Some(ArrayLike::length_getter_plain),
        None,
        conf.data,
        READ_ONLY,
        SideEffectType::HasNoSideEffect,
        SideEffectType::HasSideEffect,
    );
    Ptr::to(&mut context.arrow().global().set(
        context.local(),
        Local::from_local(v8_str(c"interceptor".p())),
        Local::from_local_object(Ptr::to(&mut interceptor_templ.new_instance(context.local())).to_local_checked()),
    ))
    .from_just_move();
    expect_int32(c"interceptor.length".p(), n as i32);
    expect_int32(c"interceptor[153-15]".p(), 153);
    expect_int32(c"Array.prototype.indexOf.call(interceptor, 153);".p(), 153 - 15);
    check_eq_3!(array_like.index_of_count, 1, c"array_like.index_of_count_ == 1");
}

pub static REGISTER_ARRAY_LIKE_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_array_like_interceptor() {
    REGISTER_ARRAY_LIKE_INTERCEPTOR.p().construct(Some(test_array_like_interceptor), c"ArrayLikeInterceptor".p());
}

pub static REGISTER_TEST_ARRAY_LIKE_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_like_interceptor() {
    REGISTER_TEST_ARRAY_LIKE_INTERCEPTOR.p().construct(
        Some(test_array_like_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"ArrayLikeInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_LIKE_INTERCEPTOR.p());
}

pub const CALLS_TAG: u16 = 15;

pub unsafe fn regress42204611_getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let calls = info
        .data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>()
        .as_external()
        .value(CALLS_TAG)
        .cast::<vector<string, allocator<string>>>();
    calls.push_back(Ptr::to(&mut rt::scoped(string::with_value(c"getter".p(), rt::zeroed!(allocator<i8>))).0));
    Intercepted::No
}

pub unsafe fn regress42204611_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    regress42204611_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn regress42204611_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let calls = info
        .data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>()
        .as_external()
        .value(CALLS_TAG)
        .cast::<vector<string, allocator<string>>>();
    calls.push_back(Ptr::to(&mut rt::scoped(string::with_value(c"setter".p(), rt::zeroed!(allocator<i8>))).0));
    Intercepted::No
}

pub unsafe fn regress42204611_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    regress42204611_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn regress42204611_definer(
    name: Local<Name>,
    descriptor: Ptr<PropertyDescriptor>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    let calls = info
        .data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>()
        .as_external()
        .value(CALLS_TAG)
        .cast::<vector<string, allocator<string>>>();
    calls.push_back(Ptr::to(&mut rt::scoped(string::with_value(c"definer".p(), rt::zeroed!(allocator<i8>))).0));
    Intercepted::No
}

pub unsafe fn regress42204611_definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    regress42204611_definer(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)) as u32
}

/// Regression test for crbug.com/42204611
pub unsafe fn test_regress42204611() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(vector<string, allocator<string>>, calls = vector::<string, allocator<string>>::new());
    let calls_ext = External::make(CcTest::isolate(), calls.p().cast(), CALLS_TAG);
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::with_definer(
        Some(regress42204611_getter_plain),
        Some(regress42204611_setter_plain),
        None,
        None,
        None,
        Some(regress42204611_definer_plain),
        Local::from_local_external(calls_ext),
        property_handler_flags::NON_MASKING | property_handler_flags::HAS_NO_SIDE_EFFECT,
    )));
    let ctx = Context::make(
        CcTest::isolate(),
        Ptr::null(),
        MaybeLocal::from_local(object_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    {
        rt::object!(scope = ContextScope::construct(ctx));
        compile_run_str(c"Object.defineProperty(globalThis, 'key', {  value: 9, enumerable: true, configurable: true, writable: true})".p());
    }
    // We should intercept:
    //   1. The getter when getting the current property attributes,
    //   2. The definer when trying to intercept the define itself,
    //   3. The setter when applying the property descriptor.
    let _cmp = cmp_eq_impl_string(
        calls.p(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"getter".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"definer".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"setter".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"calls == std::vector<std::string>({\"getter\", \"definer\", \"setter\"})");
}

pub static REGISTER_REGRESS42204611: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress42204611() {
    REGISTER_REGRESS42204611.p().construct(Some(test_regress42204611), c"Regress42204611".p());
}

pub static REGISTER_TEST_REGRESS42204611: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress42204611() {
    REGISTER_TEST_REGRESS42204611.p().construct(
        Some(test_regress42204611),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"Regress42204611".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS42204611.p());
}

pub unsafe fn throwing_query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    throwing_query_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn throwing_query_callback(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let throw_on_query = *get_data::<bool, _, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    if !throw_on_query {
        return Intercepted::No;
    }
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    if Ptr::to(&mut v8_str(c"foo".p()).equals(context, Local::from_local_name(property))).from_just_move() {
        isolate.throw_exception(Local::from_local(v8_str(c"interceptor exception".p())));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn test_has_own_property_with_interceptor_throw() {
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
    let instance_templ = fun_templ.instance_template();
    let mut throw_on_query = false;
    let data = make_data(isolate, throw_on_query.p().cast());
    instance_templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        Some(throwing_query_callback_plain),
        None,
        None,
        Local::from_local_external(data),
        property_handler_flags::NONE,
    )));
    let function = Ptr::to(&mut fun_templ.get_function(env.local())).to_local_checked();
    let obj = Ptr::to(&mut function.new_instance(env.local())).to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    // Turn off throw while installing property behind masking interceptor.
    throw_on_query = false;
    check!(
        Ptr::to(&mut obj.set(
            env.local(),
            Local::from_local(v8_str(c"foo".p())),
            Local::from_local_number(v8_num(42.0))
        ))
        .from_just_move(),
        c"obj->Set(env.local(), v8_str(\"foo\"), v8_num(42)).FromJust()"
    );
    throw_on_query = true;
    // Check hasOwnProperty via api.
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = obj.has_own_property(env.local(), Local::from_local(v8_str(c"foo".p())));
        check!(result.is_nothing(), c"result.IsNothing()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(
            try_catch.exception().strict_equals(Local::from_local(v8_str(c"interceptor exception".p()))),
            c"try_catch.Exception()->StrictEquals(v8_str(\"interceptor exception\"))"
        );
    }
    // Check hasOwnProperty via js.
    rt::object!(try_catch = TryCatch::construct(isolate));
    let result = compile_run_str(
        c"\n      var r;\n      try { r = obj.hasOwnProperty('foo'); } catch(e) { r = e; }\n      r;\n    ".p(),
    );
    check!(
        result.strict_equals(Local::from_local(v8_str(c"interceptor exception".p()))),
        c"result->StrictEquals(v8_str(\"interceptor exception\"))"
    );
}

pub static REGISTER_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_has_own_property_with_interceptor_throw() {
    REGISTER_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW
        .p()
        .construct(Some(test_has_own_property_with_interceptor_throw), c"HasOwnPropertyWithInterceptorThrow".p());
}

pub static REGISTER_TEST_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_has_own_property_with_interceptor_throw() {
    REGISTER_TEST_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW.p().construct(
        Some(test_has_own_property_with_interceptor_throw),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"HasOwnPropertyWithInterceptorThrow".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW.p());
}

pub unsafe fn reenter_on_lexical_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    reenter_on_lexical_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Query interceptor that, on the outer script's first lexical name, re-enters
/// V8 to compile an inner script declaring c_0..c_9. That inner script grows the
/// (full) ScriptContextTable into a fresh, larger table.
pub unsafe fn reenter_on_lexical_query(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
    let isolate = info.get_isolate();
    rt::object!(name = Utf8Value::construct(isolate, Local::from_local_name(property)));
    if (*name).deref_mut().is_null() || strncmp((*name).deref_mut().raw(), c"v_".as_ptr(), 2) != 0 {
        return Intercepted::No;
    }
    rt::scoped!(string, inner = string::new());
    for i in 0..9i32 {
        rt::temp!(t, string);
        crate::third_party::libc__::src::src::string::to_string(t.p().raw(), i);
        rt::object!(string, t_2 = add_str(c"let c_".p(), t.live()));
        rt::object!(string, t_3 = add_string(t_2, c" = 0;\n".p()));
        inner.add_assign(t_3);
    }
    inner.add_assign_2(c"let c_9 = 1234;\n".p());
    compile_run_str(inner.c_str());
    Intercepted::No
}

/// Adds script contexts until the native context's ScriptContextTable is full,
/// so that the next new_script_context grows (and reallocates) it.
pub unsafe fn fill_script_context_table_to_capacity(context: Local<Context>) {
    let mut i: i32 = 0;
    loop {
        let i_context = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(context.deref()),
        );
        let table = i_context.native_context().script_context_table();
        let length = *Ptr::to(&mut table.length(ACQUIRE_LOAD)).value_move() as i32;
        let capacity = *Ptr::to(&mut table.capacity()).value_move() as i32;
        if length > 0 && length == capacity {
            break;
        }
        {
            rt::temp!(t, string);
            crate::third_party::libc__::src::src::string::to_string(t.p().raw(), i);
            rt::object!(string, t_2 = add_str(c"let d_".p(), t.live()));
            rt::object!(string, t_3 = add_string(t_2, c" = 0;".p()));
            compile_run_str(t_3.c_str());
        }
        i = i.wrapping_add(1);
    }
}

/// Regression test for a re-entrancy bug in new_script_context: a global-object
/// property interceptor invoked from the name-clash check can grow and replace
/// the ScriptContextTable. Extending the stale table captured before the loop
/// resurrected the pre-interceptor table, dropping the re-entrant additions, so
/// two contexts ended up at the same index and cached global ICs read/wrote out
/// of bounds.
pub unsafe fn test_script_context_table_reentrancy() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::make(isolate, Local::new());
    global_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        Some(reenter_on_lexical_query_plain),
        None,
        None,
        Local::<Data>::from_local_value(Local::new()),
        property_handler_flags::HAS_DONT_DELETE_PROPERTY,
    )));
    let context = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::from_local(global_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    fill_script_context_table_to_capacity(context);
    // Compiling the outer script grabs a handle to the now-full table and, via
    // the clash check for `v_0`, re-enters V8 through the interceptor, which
    // declares an inner script (c_0..c_9) that grows and replaces the table.
    compile_run_str(c"let v_0 = 0;".p());
    // Both the inner script's lexicals and the outer script's must survive: with
    // the stale-handle bug the outer Add dropped the inner script's context, so
    // c_9 was lost entirely.
    check_eq!(1234, v8_run_int32(c"c_9".p()), c"1234 == v8_run_int32(\"c_9\")");
    check_eq!(0, v8_run_int32(c"v_0".p()), c"0 == v8_run_int32(\"v_0\")");
}

pub static REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANCY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_script_context_table_reentrancy() {
    REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANCY.p().construct(
        Some(test_script_context_table_reentrancy),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"ScriptContextTableReentrancy".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANCY.p());
}

pub unsafe fn reenter_and_declare_earlier_name_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    reenter_and_declare_earlier_name(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

/// Query interceptor that, the first time it sees the outer script's second
/// lexical name `b`, re-enters V8 to declare `a` -- a name the outer clash
/// check has already passed by then.
pub unsafe fn reenter_and_declare_earlier_name(
    property: Local<Name>,
    info: Ptr<PropertyCallbackInfo<Integer>>,
) -> Intercepted {
    let isolate = info.get_isolate();
    rt::object!(name = Utf8Value::construct(isolate, Local::from_local_name(property)));
    if (*name).deref_mut().is_null() || strcmp((*name).deref_mut().raw(), c"b".as_ptr()) != 0 {
        return Intercepted::No;
    }
    let declared_a = get_data::<bool, _, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    if !*declared_a {
        *declared_a.m() = true;
        compile_run_str(c"let a = 1;".p());
    }
    Intercepted::No
}

/// Regression test: the name-clash check in new_script_context runs before each
/// name's interceptor, so a re-entrant declaration colliding with an
/// already-checked name used to slip past clash detection and end up as a
/// silent duplicate binding added by ScriptContextTable::Add. Compiling
/// `let a; let b;` re-enters on `b` to declare `a`, which must turn the outer
/// `a` into a redeclaration syntax_error rather than a second binding.
pub unsafe fn test_script_context_table_reentrant_clash() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut declared_a = false;
    let global_template = ObjectTemplate::make(isolate, Local::new());
    global_template.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
        None,
        None,
        Some(reenter_and_declare_earlier_name_plain),
        None,
        None,
        Local::from_local_external(make_data(isolate, declared_a.p().cast())),
        property_handler_flags::HAS_DONT_DELETE_PROPERTY,
    )));
    let context = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::from_local(global_template),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    rt::object!(try_catch = TryCatch::construct(isolate));
    compile_run_str(c"let a; let b;".p());
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    check!(try_catch.exception().is_native_error(), c"try_catch.Exception()->IsNativeError()");
    rt::object!(message = Utf8Value::construct(isolate, Local::from_local(try_catch.message().get())));
    check_not_null!(
        strstr((*message).deref_mut(), c"has already been declared".p()),
        c"(strstr(*message, \"has already been declared\")) != nullptr"
    );
    // The re-entrant declaration committed before the outer script was rejected.
    check_eq!(1, v8_run_int32(c"a".p()), c"1 == v8_run_int32(\"a\")");
}

pub static REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANT_CLASH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_script_context_table_reentrant_clash() {
    REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANT_CLASH.p().construct(
        Some(test_script_context_table_reentrant_clash),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"ScriptContextTableReentrantClash".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANT_CLASH.p());
}

pub const DENSE_INTERCEPTOR_LENGTH: u32 = 2;

pub unsafe fn dense_setter_monomorphic_bypass(
    index: u32,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    if index >= DENSE_INTERCEPTOR_LENGTH {
        return Intercepted::No;
    }
    let setter_count = get_data::<i32, _, { PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(info);
    *setter_count.m() = (*setter_count).wrapping_add(1);
    Intercepted::Yes
}

pub unsafe fn dense_setter_monomorphic_bypass_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    dense_setter_monomorphic_bypass(p0, rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe fn test_regress_keyed_store_ic_monomorphic_bypass_interceptor() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let mut setter_count: i32 = 0;
    let templ = FunctionTemplate::make(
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
    templ.instance_template().set_handler_indexed_property_handler_configuration(Ptr::to(
        &mut IndexedPropertyHandlerConfiguration::new(
            None,
            Some(dense_setter_monomorphic_bypass_plain),
            None,
            None,
            None,
            Local::from_local_external(make_data(isolate, setter_count.p().cast())),
            property_handler_flags::NONE,
        ),
    ));
    let obj = Ptr::to(&mut Ptr::to(&mut templ.get_function(env.local())).to_local_checked().new_instance(env.local()))
        .to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"obj".p())),
        Local::from_local_object(obj),
    ))
    .from_just_move();
    // Index 2 is outside [0, length), so it is not intercepted and goes to
    // the fast elements backing store (allocating capacity > 2) while making
    // the IC monomorphic with StoreFastElementIC_InBounds.
    // Indices 0 and 1 are in [0, length) and must call the interceptor.
    compile_run_str(c"function f(o, i, v) { o[i] = v; }\n%PrepareFunctionForOptimization(f);\nf(obj, 2, 1);\nf(obj, 0, 2);\nf(obj, 1, 3);\n".p());
    check_eq!(2, setter_count, c"2 == setter_count");
    check_eq!(1, v8_run_int32(c"obj[2]".p()), c"1 == v8_run_int32(\"obj[2]\")");
    check!(compile_run_str(c"obj[0]".p()).is_undefined(), c"CompileRun(\"obj[0]\")->IsUndefined()");
    check!(compile_run_str(c"obj[1]".p()).is_undefined(), c"CompileRun(\"obj[1]\")->IsUndefined()");
}

pub static REGISTER_TEST_REGRESS_KEYED_STORE_IC_MONOMORPHIC_BYPASS_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_regress_keyed_store_ic_monomorphic_bypass_interceptor() {
    REGISTER_TEST_REGRESS_KEYED_STORE_IC_MONOMORPHIC_BYPASS_INTERCEPTOR.p().construct(
        Some(test_regress_keyed_store_ic_monomorphic_bypass_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".p(),
        c"RegressKeyedStoreICMonomorphicBypassInterceptor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS_KEYED_STORE_IC_MONOMORPHIC_BYPASS_INTERCEPTOR.p());
}
